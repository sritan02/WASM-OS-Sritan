use crate::wasm::{WasmModule, WasmExecutor, Value, ExecutionMetrics};
use crate::sandbox::{Sandbox, SandboxConfig};
use anyhow::Result;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize)]
pub struct TaskInfo {
    pub id: String,
    pub name: String,
    pub status: TaskStatus,
    #[serde(skip)]
    pub created_at: Instant,
    #[serde(skip)]
    pub last_run: Option<Instant>,
    pub metrics: TaskMetrics,
    pub execution_history: Vec<ExecutionRecord>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExecutionRecord {
    pub timestamp: String,
    pub duration_us: u64,
    pub instructions: u64,
    pub syscalls: u64,
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum TaskStatus {
    Ready,
    Running,
    Paused,
    Completed,
    Failed(String),
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct TaskMetrics {
    pub total_instructions: u64,
    pub total_syscalls: u64,
    pub total_runtime_ms: u64,
    pub runs: u64,
}

pub struct Task {
    pub info: TaskInfo,
    pub executor: WasmExecutor,
    pub time_slice_ms: u64,
}

pub struct Scheduler {
    tasks: HashMap<String, Task>,
    current_task: Option<String>,
    time_slice_ms: u64,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            tasks: HashMap::new(),
            current_task: None,
            time_slice_ms: 100, // 100ms time slices
        }
    }

    pub fn load_task(&mut self, id: String, name: String, module: WasmModule, config: SandboxConfig) -> Result<()> {
        let sandbox = Sandbox::new(config);
        let executor = WasmExecutor::new(module, sandbox)?;
        
        let task = Task {
            info: TaskInfo {
                id: id.clone(),
                name,
                status: TaskStatus::Ready,
                created_at: Instant::now(),
                last_run: None,
                metrics: TaskMetrics::default(),
                execution_history: Vec::new(),
            },
            executor,
            time_slice_ms: self.time_slice_ms,
        };
        
        self.tasks.insert(id, task);
        Ok(())
    }

    pub fn start_task(&mut self, id: &str) -> Result<()> {
        if let Some(task) = self.tasks.get_mut(id) {
            task.info.status = TaskStatus::Ready;
            Ok(())
        } else {
            Err(anyhow::anyhow!("Task not found: {}", id))
        }
    }

    pub fn pause_task(&mut self, id: &str) -> Result<()> {
        if let Some(task) = self.tasks.get_mut(id) {
            task.info.status = TaskStatus::Paused;
            Ok(())
        } else {
            Err(anyhow::anyhow!("Task not found: {}", id))
        }
    }

    pub fn stop_task(&mut self, id: &str) -> Result<()> {
        if let Some(task) = self.tasks.get_mut(id) {
            task.info.status = TaskStatus::Completed;
            Ok(())
        } else {
            Err(anyhow::anyhow!("Task not found: {}", id))
        }
    }

    pub fn remove_task(&mut self, id: &str) -> Result<()> {
        if self.tasks.remove(id).is_some() {
            if self.current_task.as_ref() == Some(&id.to_string()) {
                self.current_task = None;
            }
            Ok(())
        } else {
            Err(anyhow::anyhow!("Task not found: {}", id))
        }
    }

    pub fn run_scheduler_cycle(&mut self) -> Result<()> {
        // Simple round-robin scheduling
        let ready_tasks: Vec<String> = self.tasks
            .iter()
            .filter(|(_, task)| matches!(task.info.status, TaskStatus::Ready))
            .map(|(id, _)| id.clone())
            .collect();

        if ready_tasks.is_empty() {
            return Ok(());
        }

        // Find next task to run
        let next_task = if let Some(current) = &self.current_task {
            let current_idx = ready_tasks.iter().position(|id| id == current);
            match current_idx {
                Some(idx) => ready_tasks.get((idx + 1) % ready_tasks.len()).unwrap().clone(),
                None => ready_tasks[0].clone(),
            }
        } else {
            ready_tasks[0].clone()
        };

        self.current_task = Some(next_task.clone());
        self.execute_task_slice(&next_task)?;
        
        Ok(())
    }

    fn execute_task_slice(&mut self, task_id: &str) -> Result<()> {
        if let Some(task) = self.tasks.get_mut(task_id) {
            task.info.status = TaskStatus::Running;
            task.info.last_run = Some(Instant::now());
            
            let start_time = Instant::now();
            
            // Try to call main function or start function
            let result: Result<(), anyhow::Error> = if let Ok(_) = task.executor.call_function("main", vec![]) {
                Ok(())
            } else if let Ok(_) = task.executor.call_function("_start", vec![]) {
                Ok(())
            } else {
                // Just run for the time slice without specific function
                std::thread::sleep(Duration::from_millis(task.time_slice_ms));
                Ok(())
            };

            let elapsed = start_time.elapsed();
            let metrics = task.executor.get_metrics();
            
            // Update task metrics
            task.info.metrics.total_instructions += metrics.instructions_executed;
            task.info.metrics.total_syscalls += metrics.syscall_count;
            task.info.metrics.total_runtime_ms += elapsed.as_millis() as u64;
            task.info.metrics.runs += 1;

            // Record execution
            let record = ExecutionRecord {
                timestamp: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                duration_us: elapsed.as_micros() as u64,
                instructions: metrics.instructions_executed,
                syscalls: metrics.syscall_count,
                success: result.is_ok(),
                error: result.as_ref().err().map(|e| e.to_string()),
            };
            task.info.execution_history.push(record);
            
            // Keep only last 50 executions
            if task.info.execution_history.len() > 50 {
                task.info.execution_history.remove(0);
            }

            match result {
                Ok(_) => {
                    task.info.status = TaskStatus::Completed;
                }
                Err(e) => {
                    task.info.status = TaskStatus::Failed(e.to_string());
                }
            }
        }
        
        Ok(())
    }

    pub fn get_task_info(&self, id: &str) -> Option<&TaskInfo> {
        self.tasks.get(id).map(|task| &task.info)
    }

    pub fn list_tasks(&self) -> Vec<&TaskInfo> {
        self.tasks.values().map(|task| &task.info).collect()
    }

    pub fn get_system_stats(&self) -> SystemStats {
        let total_tasks = self.tasks.len();
        let running_tasks = self.tasks.values()
            .filter(|task| matches!(task.info.status, TaskStatus::Running))
            .count();
        let failed_tasks = self.tasks.values()
            .filter(|task| matches!(task.info.status, TaskStatus::Failed(_)))
            .count();
        
        let total_instructions: u64 = self.tasks.values()
            .map(|task| task.info.metrics.total_instructions)
            .sum();
        
        let total_syscalls: u64 = self.tasks.values()
            .map(|task| task.info.metrics.total_syscalls)
            .sum();

        SystemStats {
            total_tasks,
            running_tasks,
            failed_tasks,
            total_instructions,
            total_syscalls,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SystemStats {
    pub total_tasks: usize,
    pub running_tasks: usize,
    pub failed_tasks: usize,
    pub total_instructions: u64,
    pub total_syscalls: u64,
}