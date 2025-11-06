mod wasm;
mod sandbox;
mod scheduler;
mod api;

use clap::{Parser, Subcommand};
use std::sync::{Arc, Mutex};
use std::fs;
use anyhow::Result;

use wasm::{WasmParser};
use sandbox::SandboxConfig;
use scheduler::Scheduler;
use api::ApiServer;

#[derive(Parser)]
#[command(name = "wasm-os")]
#[command(about = "A sandboxed WebAssembly runtime")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the HTTP API server
    Server {
        #[arg(short, long, default_value = "8080")]
        port: u16,
    },
    /// Load and run a WASM module directly
    Run {
        /// Path to the WASM file
        file: String,
        /// Function to call (default: main)
        #[arg(short, long, default_value = "main")]
        function: String,
        /// Maximum instructions
        #[arg(long, default_value = "1000000")]
        max_instructions: u64,
        /// Maximum execution time in milliseconds
        #[arg(long, default_value = "5000")]
        max_time_ms: u64,
    },
    /// Inspect a WASM module
    Inspect {
        /// Path to the WASM file
        file: String,
    },
    /// Run the scheduler in interactive mode
    Schedule,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Server { port } => {
            let scheduler = Arc::new(Mutex::new(Scheduler::new()));
            let api_server = ApiServer::new(scheduler.clone());
            
            // Start scheduler in background
            let scheduler_clone = scheduler.clone();
            tokio::spawn(async move {
                loop {
                    {
                        let mut scheduler = scheduler_clone.lock().unwrap();
                        if let Err(e) = scheduler.run_scheduler_cycle() {
                            eprintln!("Scheduler error: {}", e);
                        }
                    }
                    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                }
            });
            
            api_server.start(port).await;
        }
        
        Commands::Run { file, function, max_instructions, max_time_ms } => {
            let wasm_data = fs::read(&file)?;
            let mut parser = WasmParser::new(&wasm_data);
            let module = parser.parse()?;
            
            let config = SandboxConfig {
                max_instructions,
                max_execution_time_ms: max_time_ms,
                ..Default::default()
            };
            
            let sandbox = sandbox::Sandbox::new(config);
            let mut executor = wasm::WasmExecutor::new(module, sandbox)?;
            
            println!("Executing function: {}", function);
            let start = std::time::Instant::now();
            
            match executor.call_function(&function, vec![]) {
                Ok(results) => {
                    let elapsed = start.elapsed();
                    println!("Execution completed in {:?}", elapsed);
                    println!("Results: {:?}", results);
                    
                    let metrics = executor.get_metrics();
                    println!("Metrics:");
                    println!("  Instructions: {}", metrics.instructions_executed);
                    println!("  Syscalls: {}", metrics.syscall_count);
                    println!("  Memory usage: {} bytes", metrics.memory_usage);
                }
                Err(e) => {
                    eprintln!("Execution failed: {}", e);
                }
            }
        }
        
        Commands::Inspect { file } => {
            let wasm_data = fs::read(&file)?;
            let mut parser = WasmParser::new(&wasm_data);
            let module = parser.parse()?;
            
            println!("WASM Module Inspection:");
            println!("  Types: {}", module.types.len());
            println!("  Functions: {}", module.functions.len());
            println!("  Memory: {:?}", module.memory);
            println!("  Exports: {:?}", module.exports.keys().collect::<Vec<_>>());
            println!("  Imports: {:?}", module.imports.keys().collect::<Vec<_>>());
            
            // Security analysis
            println!("\nSecurity Analysis:");
            let mut risks = Vec::new();
            
            if module.imports.len() > 10 {
                risks.push("High number of imports");
            }
            
            for import_name in module.imports.keys() {
                if import_name.contains("env") {
                    risks.push("Environment access detected");
                }
                if import_name.contains("fs") || import_name.contains("file") {
                    risks.push("File system access detected");
                }
                if import_name.contains("net") || import_name.contains("socket") {
                    risks.push("Network access detected");
                }
            }
            
            if risks.is_empty() {
                println!("  No obvious security risks detected");
            } else {
                println!("  Potential risks:");
                for risk in risks {
                    println!("    - {}", risk);
                }
            }
        }
        
        Commands::Schedule => {
            let mut scheduler = Scheduler::new();
            
            println!("WASM-OS Interactive Scheduler");
            println!("Commands: load <file> <name>, start <id>, pause <id>, stop <id>, list, stats, quit");
            
            loop {
                print!("> ");
                use std::io::{self, Write};
                io::stdout().flush().unwrap();
                
                let mut input = String::new();
                io::stdin().read_line(&mut input).unwrap();
                let parts: Vec<&str> = input.trim().split_whitespace().collect();
                
                if parts.is_empty() {
                    continue;
                }
                
                match parts[0] {
                    "load" => {
                        if parts.len() < 3 {
                            println!("Usage: load <file> <name>");
                            continue;
                        }
                        
                        match fs::read(parts[1]) {
                            Ok(wasm_data) => {
                                let mut parser = WasmParser::new(&wasm_data);
                                match parser.parse() {
                                    Ok(module) => {
                                        let task_id = uuid::Uuid::new_v4().to_string();
                                        let config = SandboxConfig::default();
                                        
                                        match scheduler.load_task(task_id.clone(), parts[2].to_string(), module, config) {
                                            Ok(_) => println!("Task loaded with ID: {}", task_id),
                                            Err(e) => println!("Failed to load task: {}", e),
                                        }
                                    }
                                    Err(e) => println!("Failed to parse WASM: {}", e),
                                }
                            }
                            Err(e) => println!("Failed to read file: {}", e),
                        }
                    }
                    
                    "start" => {
                        if parts.len() < 2 {
                            println!("Usage: start <task_id>");
                            continue;
                        }
                        
                        match scheduler.start_task(parts[1]) {
                            Ok(_) => println!("Task started"),
                            Err(e) => println!("Failed to start task: {}", e),
                        }
                    }
                    
                    "pause" => {
                        if parts.len() < 2 {
                            println!("Usage: pause <task_id>");
                            continue;
                        }
                        
                        match scheduler.pause_task(parts[1]) {
                            Ok(_) => println!("Task paused"),
                            Err(e) => println!("Failed to pause task: {}", e),
                        }
                    }
                    
                    "stop" => {
                        if parts.len() < 2 {
                            println!("Usage: stop <task_id>");
                            continue;
                        }
                        
                        match scheduler.stop_task(parts[1]) {
                            Ok(_) => println!("Task stopped"),
                            Err(e) => println!("Failed to stop task: {}", e),
                        }
                    }
                    
                    "list" => {
                        let tasks = scheduler.list_tasks();
                        if tasks.is_empty() {
                            println!("No tasks loaded");
                        } else {
                            println!("Tasks:");
                            for task in tasks {
                                println!("  {} - {} ({:?})", task.id, task.name, task.status);
                            }
                        }
                    }
                    
                    "stats" => {
                        let stats = scheduler.get_system_stats();
                        println!("System Statistics:");
                        println!("  Total tasks: {}", stats.total_tasks);
                        println!("  Running tasks: {}", stats.running_tasks);
                        println!("  Failed tasks: {}", stats.failed_tasks);
                        println!("  Total instructions: {}", stats.total_instructions);
                        println!("  Total syscalls: {}", stats.total_syscalls);
                    }
                    
                    "quit" | "exit" => break,
                    
                    _ => println!("Unknown command. Available: load, start, pause, stop, list, stats, quit"),
                }
            }
        }
    }
    
    Ok(())
}