# WASM Test Files

## Available Files

### 1. simple.wasm (100 bytes)
**Purpose:** Basic test - reads sensor and logs
**Syscalls:** read_sensor, log
**Instructions:** 6
**Use for:** Quick testing, first upload

**Test:**
```bash
./target/release/wasm-os run examples/simple.wasm
```

### 2. math.wasm (117 bytes)
**Purpose:** Math operations - addition and multiplication
**Syscalls:** log
**Instructions:** 13
**Use for:** Testing arithmetic operations

**Test:**
```bash
./target/release/wasm-os run examples/math.wasm
```

### 3. sensor.wasm (199 bytes)
**Purpose:** Multi-sensor reading with alerts
**Syscalls:** read_sensor (2x), log, send_alert
**Instructions:** 13
**Use for:** Testing multiple syscalls

**Test:**
```bash
./target/release/wasm-os run examples/sensor.wasm
```

### 4. alert.wasm (197 bytes)
**Purpose:** Alert system with different levels
**Syscalls:** log, send_alert (3x)
**Instructions:** ~15
**Use for:** Testing alert functionality

**Test:**
```bash
./target/release/wasm-os run examples/alert.wasm
```

## Web Interface Testing

### Execute Page Test
1. Go to: http://localhost:8080/pages/execute.html
2. Upload any .wasm file
3. Click "Execute"
4. See results and metrics

**Try each file:**
- `simple.wasm` - Fast, minimal
- `math.wasm` - More instructions
- `sensor.wasm` - Multiple syscalls
- `alert.wasm` - Alert testing

### Inspect Page Test
1. Go to: http://localhost:8080/pages/inspect.html
2. Upload any .wasm file
3. Click "Inspect"
4. See module structure and security analysis

**What to look for:**
- Types count
- Functions count
- Imports (syscalls)
- Exports (main, memory)
- Security warnings

### Tasks Page Test
1. Go to: http://localhost:8080/pages/tasks.html
2. Load each file with different names:
   - simple.wasm → "simple-task"
   - math.wasm → "math-task"
   - sensor.wasm → "sensor-task"
   - alert.wasm → "alert-task"
3. Start each task
4. Watch status changes

## Expected Results

### simple.wasm
```
[WASM LOG] Message at ptr=0, len=20
Instructions: 6
Syscalls: 2
Time: ~6µs
```

### math.wasm
```
[WASM LOG] Message at ptr=8, len=18
Instructions: 13
Syscalls: 1
Time: ~7µs
```

### sensor.wasm
```
[WASM LOG] Message at ptr=8, len=15
[WASM ALERT] Level=2, Message at ptr=24, len=20
Instructions: 13
Syscalls: 4
Time: ~11µs
```

### alert.wasm
```
[WASM LOG] Message at ptr=0, len=13
[WASM ALERT] Level=0, Message at ptr=16, len=12
[WASM ALERT] Level=1, Message at ptr=32, len=15
[WASM ALERT] Level=2, Message at ptr=48, len=16
Instructions: ~15
Syscalls: 4
Time: ~7µs
```

## Security Analysis

### simple.wasm
- ✓ Minimal imports
- ✓ Small size
- ✓ No security risks

### math.wasm
- ✓ Only log syscall
- ✓ Pure computation
- ✓ Safe

### sensor.wasm
- ⚠ Multiple sensor reads
- ⚠ Alert capability
- ✓ Within limits

### alert.wasm
- ⚠ Multiple alerts
- ⚠ Different severity levels
- ✓ Controlled output

## Creating Your Own

### Template:
```wat
(module
  (import "env" "log" (func $log (param i32 i32)))
  
  (memory 1)
  (export "memory" (memory 0))
  (export "main" (func $main))
  
  (func $main
    ;; Your code here
    i32.const 0
    i32.const 10
    call $log
  )
  
  (data (i32.const 0) "Your message")
)
```

### Compile:
```bash
wat2wasm examples/your-file.wat -o examples/your-file.wasm
```

### Test:
```bash
./target/release/wasm-os run examples/your-file.wasm
```

## Quick Test All

```bash
for file in examples/*.wasm; do
  echo "Testing $file..."
  ./target/release/wasm-os run "$file"
  echo ""
done
```

## File Sizes
- simple.wasm: 100 bytes
- math.wasm: 117 bytes
- alert.wasm: 197 bytes
- sensor.wasm: 199 bytes

All files are under 200 bytes and execute in <15µs!
