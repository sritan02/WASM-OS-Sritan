# WASM-OS Web Interface Guide

## 🌐 Complete Web Frontend

The WASM-OS now includes a full-featured web interface with 5 pages:

### Pages

1. **Dashboard** (`/index.html`)
   - System statistics overview
   - Real-time metrics
   - Activity logs
   - Connection status

2. **Tasks** (`/pages/tasks.html`)
   - Load new WASM modules
   - Manage running tasks
   - Start/Pause/Stop/Delete tasks
   - View task status

3. **Execute** (`/pages/execute.html`)
   - Upload and execute WASM modules
   - View execution results
   - See performance metrics
   - Execution time tracking

4. **Inspect** (`/pages/inspect.html`)
   - Analyze WASM module structure
   - Security risk assessment
   - Import/Export analysis
   - Module information

5. **Monitor** (`/pages/monitor.html`)
   - Real-time system monitoring
   - CPU and memory usage
   - Live task status
   - System logs

## 🚀 Quick Start

### Start the Web Interface
```bash
bash START_WEB.sh
```

### Or manually:
```bash
./target/release/wasm-os server --port 8080
```

Then open: **http://localhost:8080/**

## 📋 Features

✅ **Real-time Updates** - Auto-refresh every 2-5 seconds  
✅ **File Upload** - Drag & drop WASM modules  
✅ **Task Management** - Full CRUD operations  
✅ **Security Analysis** - Built-in WASM parser  
✅ **Responsive Design** - Works on all devices  
✅ **REST API Integration** - All backend features accessible  

## 🔌 API Endpoints

All endpoints return JSON with format:
```json
{
  "success": true,
  "data": {...},
  "error": null
}
```

### Available Endpoints:
- `GET /stats` - System statistics
- `GET /tasks` - List all tasks
- `GET /tasks/{id}` - Get task info
- `POST /tasks` - Load new task
- `POST /tasks/{id}/start` - Start task
- `POST /tasks/{id}/pause` - Pause task
- `POST /tasks/{id}/stop` - Stop task
- `DELETE /tasks/{id}` - Remove task

## 🎨 UI Features

### Dashboard
- Live system metrics
- Task counters
- Instruction/syscall tracking
- Connection status indicator

### Task Management
- Upload WASM files
- Real-time task list
- Color-coded status badges
- One-click task controls

### Execution
- Direct WASM execution
- Performance metrics display
- Execution time tracking
- Error handling

### Inspector
- Client-side WASM parsing
- Security risk analysis
- Module structure display
- Import/export detection

### Monitor
- CPU/Memory usage bars
- Live task status grid
- Scrolling system logs
- Auto-updating metrics

## 🔒 Security

- CORS enabled for local development
- Sandboxed WASM execution
- Resource limit enforcement
- Syscall filtering
- Memory bounds checking

## 📁 File Structure

```
web/
├── index.html          # Dashboard
├── pages/
│   ├── tasks.html      # Task management
│   ├── execute.html    # Execute WASM
│   ├── inspect.html    # Module inspector
│   └── monitor.html    # Real-time monitor
├── css/
│   └── style.css       # Unified styling
└── js/
    ├── api.js          # API client
    ├── dashboard.js    # Dashboard logic
    ├── tasks.js        # Task management
    ├── execute.js      # Execution handler
    ├── inspect.js      # WASM parser
    └── monitor.js      # Monitoring logic
```

## 🎯 Requirements Met

✅ Custom WASM Parser & Executor  
✅ Sandboxed Execution  
✅ Custom ABI (read_sensor, log, send_alert)  
✅ Task Scheduling  
✅ HTTP API  
✅ CLI Interface  
✅ Security Analysis  
✅ **Web Frontend (NEW)**  
✅ **Real-time Monitoring (NEW)**  
✅ **File Upload (NEW)**  
✅ **Visual Dashboard (NEW)**  

## 🔧 Development

To modify the frontend:
1. Edit files in `web/` directory
2. Refresh browser (no rebuild needed)
3. API changes require `cargo build --release`

## 📊 Usage Example

1. Start server: `bash START_WEB.sh`
2. Open browser: `http://localhost:8080`
3. Go to Tasks page
4. Upload `examples/simple.wasm`
5. Click "Start" to execute
6. View results in Monitor page

**Frontend and Backend are now fully connected!**
