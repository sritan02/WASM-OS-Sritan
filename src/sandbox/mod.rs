use crate::wasm::{Value, ExecutionMetrics};
use anyhow::{Result, bail};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxConfig {
    pub max_instructions: u64,
    pub max_memory_pages: u32,
    pub max_syscalls: u64,
    pub max_execution_time_ms: u64,
    pub allowed_syscalls: Vec<String>,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            max_instructions: 1_000_000,
            max_memory_pages: 16, // 1MB
            max_syscalls: 1000,
            max_execution_time_ms: 5000,
            allowed_syscalls: vec![
                "read_sensor".to_string(),
                "log".to_string(),
                "send_alert".to_string(),
            ],
        }
    }
}

pub struct Sandbox {
    config: SandboxConfig,
    start_time: Instant,
    sensor_data: HashMap<String, i32>,
}

impl Sandbox {
    pub fn new(config: SandboxConfig) -> Self {
        let mut sensor_data = HashMap::new();
        sensor_data.insert("temperature".to_string(), 25);
        sensor_data.insert("humidity".to_string(), 60);
        sensor_data.insert("pressure".to_string(), 1013);
        
        Self {
            config,
            start_time: Instant::now(),
            sensor_data,
        }
    }

    pub fn check_limits(&self, metrics: &ExecutionMetrics) -> Result<()> {
        if metrics.instructions_executed > self.config.max_instructions {
            bail!("Instruction limit exceeded");
        }
        
        if metrics.syscall_count > self.config.max_syscalls {
            bail!("Syscall limit exceeded");
        }
        
        let elapsed = self.start_time.elapsed().as_millis() as u64;
        if elapsed > self.config.max_execution_time_ms {
            bail!("Execution time limit exceeded");
        }
        
        Ok(())
    }

    pub fn handle_syscall(&mut self, name: &str, stack: &mut Vec<Value>) -> Result<()> {
        let parts: Vec<&str> = name.split("::").collect();
        let syscall_name = parts.get(1).unwrap_or(&name);
        
        if !self.config.allowed_syscalls.contains(&syscall_name.to_string()) {
            bail!("Syscall not allowed: {}", syscall_name);
        }

        match *syscall_name {
            "read_sensor" => {
                // Pop sensor name (as string pointer and length)
                let len = match stack.pop() {
                    Some(Value::I32(l)) => l as usize,
                    _ => bail!("Expected i32 length for sensor name"),
                };
                let ptr = match stack.pop() {
                    Some(Value::I32(p)) => p,
                    _ => bail!("Expected i32 pointer for sensor name"),
                };
                
                // For simplicity, map common sensor IDs
                let sensor_name = match ptr {
                    0 => "temperature",
                    1 => "humidity", 
                    2 => "pressure",
                    _ => "unknown",
                };
                
                let value = self.sensor_data.get(sensor_name).copied().unwrap_or(0);
                stack.push(Value::I32(value));
            }
            
            "log" => {
                // Pop message pointer and length
                let len = match stack.pop() {
                    Some(Value::I32(l)) => l,
                    _ => bail!("Expected i32 length for log message"),
                };
                let ptr = match stack.pop() {
                    Some(Value::I32(p)) => p,
                    _ => bail!("Expected i32 pointer for log message"),
                };
                
                println!("[WASM LOG] Message at ptr={}, len={}", ptr, len);
            }
            
            "send_alert" => {
                // Pop alert level and message
                let level = match stack.pop() {
                    Some(Value::I32(l)) => l,
                    _ => bail!("Expected i32 alert level"),
                };
                let msg_len = match stack.pop() {
                    Some(Value::I32(l)) => l,
                    _ => bail!("Expected i32 message length"),
                };
                let msg_ptr = match stack.pop() {
                    Some(Value::I32(p)) => p,
                    _ => bail!("Expected i32 message pointer"),
                };
                
                println!("[WASM ALERT] Level={}, Message at ptr={}, len={}", level, msg_ptr, msg_len);
            }
            
            _ => bail!("Unknown syscall: {}", syscall_name),
        }
        
        Ok(())
    }
}