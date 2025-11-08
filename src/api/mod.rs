use crate::scheduler::{Scheduler, TaskInfo, SystemStats};
use crate::wasm::{WasmParser, WasmModule};
use crate::sandbox::SandboxConfig;
use warp::{Filter, Reply};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::convert::Infallible;

#[derive(Deserialize)]
pub struct LoadTaskRequest {
    pub name: String,
    pub wasm_data: Vec<u8>,
    pub config: Option<SandboxConfig>,
}

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
    
    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
        }
    }
}

pub struct ApiServer {
    scheduler: Arc<Mutex<Scheduler>>,
}

impl ApiServer {
    pub fn new(scheduler: Arc<Mutex<Scheduler>>) -> Self {
        Self { scheduler }
    }

    pub async fn start(&self, port: u16) {
        let scheduler = self.scheduler.clone();
        
        // Load task endpoint
        let load_task = warp::path("tasks")
            .and(warp::post())
            .and(warp::body::json())
            .and(with_scheduler(scheduler.clone()))
            .and_then(handle_load_task);

        // Start task endpoint
        let start_task = warp::path!("tasks" / String / "start")
            .and(warp::post())
            .and(with_scheduler(scheduler.clone()))
            .and_then(handle_start_task);

        // Pause task endpoint
        let pause_task = warp::path!("tasks" / String / "pause")
            .and(warp::post())
            .and(with_scheduler(scheduler.clone()))
            .and_then(handle_pause_task);

        // Stop task endpoint
        let stop_task = warp::path!("tasks" / String / "stop")
            .and(warp::post())
            .and(with_scheduler(scheduler.clone()))
            .and_then(handle_stop_task);

        // Remove task endpoint
        let remove_task = warp::path!("tasks" / String)
            .and(warp::delete())
            .and(with_scheduler(scheduler.clone()))
            .and_then(handle_remove_task);

        // Get task info endpoint
        let get_task = warp::path!("tasks" / String)
            .and(warp::get())
            .and(with_scheduler(scheduler.clone()))
            .and_then(handle_get_task);

        // List tasks endpoint
        let list_tasks = warp::path("tasks")
            .and(warp::get())
            .and(with_scheduler(scheduler.clone()))
            .and_then(handle_list_tasks);

        // System stats endpoint
        let system_stats = warp::path("stats")
            .and(warp::get())
            .and(with_scheduler(scheduler.clone()))
            .and_then(handle_system_stats);

        // Serve static files from web directory
        let web_files = warp::fs::dir("web");
        
        let routes = load_task
            .or(start_task)
            .or(pause_task)
            .or(stop_task)
            .or(remove_task)
            .or(get_task)
            .or(list_tasks)
            .or(system_stats)
            .or(web_files)
            .with(warp::cors()
                .allow_any_origin()
                .allow_methods(vec!["GET", "POST", "DELETE"])
                .allow_headers(vec!["Content-Type"]));

        println!("Starting API server on port {}", port);
        println!("Web UI available at http://localhost:{}/", port);
        warp::serve(routes).run(([127, 0, 0, 1], port)).await;
    }
}

fn with_scheduler(
    scheduler: Arc<Mutex<Scheduler>>,
) -> impl Filter<Extract = (Arc<Mutex<Scheduler>>,), Error = Infallible> + Clone {
    warp::any().map(move || scheduler.clone())
}

async fn handle_load_task(
    request: LoadTaskRequest,
    scheduler: Arc<Mutex<Scheduler>>,
) -> Result<impl Reply, Infallible> {
    let result = tokio::task::spawn_blocking(move || {
        let mut parser = WasmParser::new(&request.wasm_data);
        let module = parser.parse()?;
        
        let task_id = uuid::Uuid::new_v4().to_string();
        let config = request.config.unwrap_or_default();
        
        let mut scheduler = scheduler.lock().unwrap();
        scheduler.load_task(task_id.clone(), request.name, module, config)?;
        
        Ok::<String, anyhow::Error>(task_id)
    }).await;

    match result {
        Ok(Ok(task_id)) => {
            let response = ApiResponse::success(task_id);
            Ok(warp::reply::json(&response))
        }
        Ok(Err(e)) => {
            let response: ApiResponse<()> = ApiResponse::error(e.to_string());
            Ok(warp::reply::json(&response))
        }
        Err(e) => {
            let response: ApiResponse<()> = ApiResponse::error(e.to_string());
            Ok(warp::reply::json(&response))
        }
    }
}

async fn handle_start_task(
    task_id: String,
    scheduler: Arc<Mutex<Scheduler>>,
) -> Result<impl Reply, Infallible> {
    let result = {
        let mut scheduler = scheduler.lock().unwrap();
        scheduler.start_task(&task_id)
    };

    match result {
        Ok(_) => {
            let response = ApiResponse::success("Task started");
            Ok(warp::reply::json(&response))
        }
        Err(e) => {
            let response: ApiResponse<()> = ApiResponse::error(e.to_string());
            Ok(warp::reply::json(&response))
        }
    }
}

async fn handle_pause_task(
    task_id: String,
    scheduler: Arc<Mutex<Scheduler>>,
) -> Result<impl Reply, Infallible> {
    let result = {
        let mut scheduler = scheduler.lock().unwrap();
        scheduler.pause_task(&task_id)
    };

    match result {
        Ok(_) => {
            let response = ApiResponse::success("Task paused");
            Ok(warp::reply::json(&response))
        }
        Err(e) => {
            let response: ApiResponse<()> = ApiResponse::error(e.to_string());
            Ok(warp::reply::json(&response))
        }
    }
}

async fn handle_stop_task(
    task_id: String,
    scheduler: Arc<Mutex<Scheduler>>,
) -> Result<impl Reply, Infallible> {
    let result = {
        let mut scheduler = scheduler.lock().unwrap();
        scheduler.stop_task(&task_id)
    };

    match result {
        Ok(_) => {
            let response = ApiResponse::success("Task stopped");
            Ok(warp::reply::json(&response))
        }
        Err(e) => {
            let response: ApiResponse<()> = ApiResponse::error(e.to_string());
            Ok(warp::reply::json(&response))
        }
    }
}

async fn handle_remove_task(
    task_id: String,
    scheduler: Arc<Mutex<Scheduler>>,
) -> Result<impl Reply, Infallible> {
    let result = {
        let mut scheduler = scheduler.lock().unwrap();
        scheduler.remove_task(&task_id)
    };

    match result {
        Ok(_) => {
            let response = ApiResponse::success("Task removed");
            Ok(warp::reply::json(&response))
        }
        Err(e) => {
            let response: ApiResponse<()> = ApiResponse::error(e.to_string());
            Ok(warp::reply::json(&response))
        }
    }
}

async fn handle_get_task(
    task_id: String,
    scheduler: Arc<Mutex<Scheduler>>,
) -> Result<impl Reply, Infallible> {
    let result = {
        let scheduler = scheduler.lock().unwrap();
        scheduler.get_task_info(&task_id).cloned()
    };

    match result {
        Some(task_info) => {
            let response = ApiResponse::success(task_info);
            Ok(warp::reply::json(&response))
        }
        None => {
            let response: ApiResponse<()> = ApiResponse::error("Task not found".to_string());
            Ok(warp::reply::json(&response))
        }
    }
}

async fn handle_list_tasks(
    scheduler: Arc<Mutex<Scheduler>>,
) -> Result<impl Reply, Infallible> {
    let tasks = {
        let scheduler = scheduler.lock().unwrap();
        scheduler.list_tasks().into_iter().cloned().collect::<Vec<_>>()
    };

    let response = ApiResponse::success(tasks);
    Ok(warp::reply::json(&response))
}

async fn handle_system_stats(
    scheduler: Arc<Mutex<Scheduler>>,
) -> Result<impl Reply, Infallible> {
    let stats = {
        let scheduler = scheduler.lock().unwrap();
        scheduler.get_system_stats()
    };

    let response = ApiResponse::success(stats);
    Ok(warp::reply::json(&response))
}