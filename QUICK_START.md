# WASM-OS Quick Start Guide

## 🚀 Start in 3 Steps

### Step 1: Start Server
```bash
cd /Users/sritanreddy/WASM-OS-Sritan
./target/release/wasm-os server --port 8080
```

### Step 2: Open Browser
```
http://localhost:8080/
```

### Step 3: Upload & Run
1. Click **Tasks** in menu
2. Enter name: `my-task`
3. Choose file: `examples/simple.wasm`
4. Click **Load Task**
5. Click **Start**

## ✅ What You Should See

### Dashboard Page
- Total Tasks: 0 → 1
- Running Tasks: 0 → 1
- System Status: Connected ✓

### Tasks Page
- Task card with your task name
- Status badge: Ready → Running
- Control buttons: Start/Pause/Stop/Delete

### Monitor Page
- CPU/Memory bars updating
- Live task status
- System logs scrolling

## ⚠️ Common Issues

### "Connection error" in logs
**Cause:** Server not running  
**Fix:** Start server in Step 1

### "Failed to load task"
**Cause:** Wrong file selected  
**Fix:** Use `examples/simple.wasm` (NOT .wat)

### Page won't load
**Cause:** Port 8080 in use  
**Fix:**
```bash
lsof -ti:8080 | xargs kill -9
./target/release/wasm-os server --port 8080
```

## 📝 Test Commands

### CLI Test
```bash
./target/release/wasm-os run examples/simple.wasm
```
Expected output:
```
Executing function: main
[WASM LOG] Message at ptr=0, len=20
Execution completed in 6µs
```

### API Test
```bash
curl http://localhost:8080/stats
```
Expected output:
```json
{"success":true,"data":{...}}
```

## 🎯 Full Demo

Run everything automatically:
```bash
bash COMPLETE_DEMO.sh
```

This will:
- Start the server
- Open your browser
- Show all 5 pages

## 📚 More Help

- Full guide: `WEB_GUIDE.md`
- Troubleshooting: `TROUBLESHOOTING.md`
- All commands: `RUN.md`

## 🎉 Success Checklist

- [ ] Server starts without errors
- [ ] Dashboard loads and shows stats
- [ ] Can navigate between pages
- [ ] Can upload simple.wasm
- [ ] Task loads successfully
- [ ] Task starts and runs
- [ ] Monitor shows activity

**All checked? You're ready to use WASM-OS!**
