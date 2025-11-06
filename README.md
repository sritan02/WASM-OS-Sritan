# WASM-OS: A Sandboxed WebAssembly Runtime

A custom WebAssembly runtime built in Rust that provides secure, sandboxed execution of untrusted WASM code with custom ABI, task scheduling, and execution monitoring.

## Features

- **Custom WASM Parser & Executor**: Full WebAssembly bytecode parser and stack-based interpreter
- **Sandboxed Execution**: Strict resource limits and syscall filtering
- **Custom ABI**: Capability-based syscalls (`read_sensor`, `log`, `send_alert`)
- **Task Scheduling**: Round-robin scheduler for multiple WASM modules
- **HTTP API**: REST endpoints for runtime management
- **CLI Interface**: Direct execution and interactive scheduling
- **Security Analysis**: Static scanner for WASM modules

## Quick Start

### Build the project
```bash
cargo build --release
```

### Run a WASM module directly
```bash
./target/release/wasm-os run examples/simple.wasm
```

### Start the HTTP API server
```bash
./target/release/wasm-os server --port 8080
```

### Interactive scheduler
```bash
./target/release/wasm-os schedule
```

### Inspect a WASM module
```bash
./target/release/wasm-os inspect examples/simple.wasm
```

## Custom ABI

The runtime provides these sandboxed syscalls:

- `read_sensor(sensor_id: i32) -> i32`: Read sensor data
- `log(ptr: i32, len: i32)`: Log a message
- `send_alert(msg_ptr: i32, msg_len: i32, level: i32)`: Send alert

## HTTP API Endpoints

- `POST /tasks` - Load a new WASM task
- `POST /tasks/{id}/start` - Start a task
- `POST /tasks/{id}/pause` - Pause a task
- `POST /tasks/{id}/stop` - Stop a task
- `DELETE /tasks/{id}` - Remove a task
- `GET /tasks/{id}` - Get task info
- `GET /tasks` - List all tasks
- `GET /stats` - System statistics

## Security Features

- Memory isolation with bounds checking
- Instruction count limits
- Execution time limits
- Syscall count limits
- Import/export analysis
- No access to filesystem or networking by default

## Example Usage

```bash
# Load and run a task via API
curl -X POST http://localhost:8080/tasks \
  -H "Content-Type: application/json" \
  -d '{"name": "sensor-reader", "wasm_data": [...]}'

# Start the task
curl -X POST http://localhost:8080/tasks/{task-id}/start

# Check system stats
curl http://localhost:8080/stats
```

## Architecture

- **WASM Parser**: Parses `.wasm` binary format
- **Execution Engine**: Stack-based interpreter with linear memory
- **Sandbox**: Resource limits and syscall filtering
- **Scheduler**: Cooperative task scheduling
- **API Server**: HTTP interface for management
- **CLI**: Command-line tools for development

## Development

The project is structured as:
- `src/wasm/` - WebAssembly parsing and execution
- `src/sandbox/` - Security and resource management
- `src/scheduler/` - Task scheduling and management
- `src/api/` - HTTP API server
- `examples/` - Sample WASM modules