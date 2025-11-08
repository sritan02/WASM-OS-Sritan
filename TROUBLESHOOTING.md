# Troubleshooting Guide

## Common Issues & Fixes

### 1. "Failed to load task" Error

**Problem:** File upload fails on Tasks page

**Solutions:**

**A. Check server is running:**
```bash
lsof -i:8080
# If nothing, start server:
./target/release/wasm-os server --port 8080
```

**B. Check browser console (F12):**
- Look for CORS errors
- Check network tab for failed requests
- Verify file is being read correctly

**C. Test with curl:**
```bash
# Convert WASM to byte array
BYTES=$(hexdump -v -e '1/1 "%d,"' examples/simple.wasm | sed 's/,$//')

# Test API directly
curl -X POST http://localhost:8080/tasks \
  -H "Content-Type: application/json" \
  -d "{\"name\": \"test\", \"wasm_data\": [$BYTES]}"
```

**D. Use correct file:**
- File: `examples/simple.wasm` (NOT simple.wat)
- Size: ~100 bytes
- Magic number: 0x00 0x61 0x73 0x6d

### 2. Execution Error

**Problem:** Task loads but fails to execute

**Check:**
```bash
# Test CLI execution first
./target/release/wasm-os run examples/simple.wasm

# Should output:
# Executing function: main
# [WASM LOG] Message at ptr=0, len=20
# Execution completed in ~6µs
```

**If CLI works but web doesn't:**
- Open browser console (F12)
- Check for JavaScript errors
- Verify task ID is correct
- Check task status in Tasks page

### 3. Monitor Page - No Logs

**This is normal!** Logs are simulated for demo purposes.

**To see real logs:**
1. Load a task on Tasks page
2. Start the task
3. Monitor page will show:
   - CPU/Memory usage
   - Task status
   - Simulated activity logs

### 4. Server Won't Start

**Error: "Address already in use"**
```bash
# Kill existing server
lsof -ti:8080 | xargs kill -9

# Wait and restart
sleep 2
./target/release/wasm-os server --port 8080
```

### 5. CORS Errors

**Problem:** Browser blocks API requests

**Fix:** Server already has CORS enabled. If still seeing errors:
```bash
# Rebuild with latest code
cargo build --release

# Restart server
./target/release/wasm-os server --port 8080
```

## Step-by-Step Test

### Test 1: CLI Works
```bash
./target/release/wasm-os run examples/simple.wasm
```
Expected: Success message with metrics

### Test 2: API Works
```bash
# Start server
./target/release/wasm-os server --port 8080 &

# Test stats endpoint
curl http://localhost:8080/stats

# Should return JSON with success: true
```

### Test 3: Web Interface Loads
```bash
# Open browser
open http://localhost:8080/

# Should see:
# - Dashboard with stats
# - Navigation menu
# - No console errors
```

### Test 4: File Upload Works
1. Go to Tasks page
2. Enter name: "test"
3. Select: `examples/simple.wasm`
4. Click "Load Task"
5. Open console (F12) - check for errors
6. Should see success notification

### Test 5: Task Execution
1. After loading task
2. Click "Start" button
3. Status changes to "Running"
4. Check Monitor page for activity

## Debug Mode

**Enable detailed logging:**

1. Open browser console (F12)
2. Run:
```javascript
localStorage.setItem('debug', 'true');
location.reload();
```

3. All API calls will be logged

## Quick Fixes

**Reset everything:**
```bash
# Kill server
lsof -ti:8080 | xargs kill -9

# Rebuild
cargo build --release

# Clear browser cache
# Chrome: Ctrl+Shift+Delete
# Firefox: Ctrl+Shift+Delete

# Restart
bash COMPLETE_DEMO.sh
```

## Still Not Working?

**Check these files exist:**
```bash
ls -lh examples/simple.wasm
ls -lh web/index.html
ls -lh web/js/api.js
ls -lh target/release/wasm-os
```

**Verify WASM file is valid:**
```bash
hexdump -C examples/simple.wasm | head -1
# Should start with: 00 61 73 6d
```

**Test minimal upload:**
```bash
# Open: http://localhost:8080/test-upload.html
# Upload: examples/simple.wasm
# Check console for detailed output
```

## Contact

If issues persist, check:
1. Server logs in terminal
2. Browser console (F12)
3. Network tab in DevTools
4. File permissions on examples/simple.wasm
