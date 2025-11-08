# WASM-OS Test Cases

## 1. Basic Functionality Tests

### Test 1.1: Simple WASM Execution
**File:** `examples/simple.wasm`
**Steps:**
1. Start server: `./target/release/wasm-os server --port 8080`
2. Go to Execute page
3. Upload `simple.wasm`
4. Click Execute

**Expected:**
- ✓ Success message
- ✓ Instructions: 6
- ✓ Syscalls: 2
- ✓ Status: Completed

### Test 1.2: Math Operations
**File:** `examples/math.wasm`
**Steps:**
1. Go to Execute page
2. Upload `math.wasm`
3. Click Execute

**Expected:**
- ✓ Instructions: 13
- ✓ Syscalls: 1
- ✓ Status: Completed

### Test 1.3: Multi-Syscall Test
**File:** `examples/sensor.wasm`
**Steps:**
1. Go to Execute page
2. Upload `sensor.wasm`
3. Click Execute

**Expected:**
- ✓ Instructions: 13
- ✓ Syscalls: 4
- ✓ Status: Completed

### Test 1.4: Alert System
**File:** `examples/alert.wasm`
**Steps:**
1. Go to Execute page
2. Upload `alert.wasm`
3. Click Execute

**Expected:**
- ✓ Multiple alerts logged
- ✓ Syscalls: 4
- ✓ Status: Completed

---

## 2. Task Management Tests

### Test 2.1: Load Task
**Steps:**
1. Go to Tasks page
2. Name: "test-task"
3. Upload `simple.wasm`
4. Click Load Task

**Expected:**
- ✓ Success notification
- ✓ Task appears in list
- ✓ Status: Ready

### Test 2.2: Start Task
**Steps:**
1. Load a task (Test 2.1)
2. Click Start button

**Expected:**
- ✓ Status changes to Completed
- ✓ Metrics appear (runs, instructions, syscalls)
- ✓ Last execution timestamp shown

### Test 2.3: Multiple Executions
**Steps:**
1. Load a task
2. Click Start 5 times

**Expected:**
- ✓ Runs counter: 5
- ✓ Total instructions increases
- ✓ "View History (5)" button appears

### Test 2.4: View Execution History
**Steps:**
1. Execute task 3 times
2. Click "View History (3)"

**Expected:**
- ✓ Modal opens
- ✓ Shows 3 executions
- ✓ Each has timestamp, duration, metrics
- ✓ All marked as success (✓)

### Test 2.5: Delete Task
**Steps:**
1. Load a task
2. Click Delete
3. Confirm

**Expected:**
- ✓ Confirmation dialog
- ✓ Task removed from list
- ✓ Success notification

---

## 3. Inspect Page Tests

### Test 3.1: Inspect Simple Module
**Steps:**
1. Go to Inspect page
2. Upload `simple.wasm`
3. Click Inspect

**Expected:**
- ✓ Types: 3
- ✓ Functions: 1
- ✓ Memory: Present
- ✓ Imports detected
- ✓ Security warnings shown

### Test 3.2: Inspect Complex Module
**Steps:**
1. Upload `sensor.wasm`
2. Click Inspect

**Expected:**
- ✓ More imports detected
- ✓ Security analysis shows warnings
- ✓ Module structure displayed

---

## 4. Monitor Page Tests

### Test 4.1: Real-time Updates
**Steps:**
1. Go to Monitor page
2. Wait 5 seconds

**Expected:**
- ✓ System logs appear
- ✓ CPU/Memory bars visible
- ✓ Auto-refresh working

### Test 4.2: Task Status Display
**Steps:**
1. Load 2 tasks on Tasks page
2. Go to Monitor page

**Expected:**
- ✓ Both tasks shown
- ✓ Status badges visible
- ✓ Task IDs displayed

---

## 5. Dashboard Tests

### Test 5.1: System Stats
**Steps:**
1. Go to Dashboard
2. Load and run 2 tasks
3. Refresh Dashboard

**Expected:**
- ✓ Total Tasks: 2
- ✓ Running/Completed count updates
- ✓ Total instructions increases
- ✓ Total syscalls increases

### Test 5.2: Connection Status
**Steps:**
1. Stop server
2. Check Dashboard

**Expected:**
- ✓ "Connection Failed" message
- ✓ Red error indicator
- ✓ Instructions to start server

---

## 6. Error Handling Tests

### Test 6.1: Invalid File Upload
**Steps:**
1. Go to Tasks page
2. Upload a .txt file
3. Click Load Task

**Expected:**
- ✓ Error notification
- ✓ "Invalid WASM magic number" or similar
- ✓ Task not loaded

### Test 6.2: Empty File Name
**Steps:**
1. Go to Tasks page
2. Leave name empty
3. Select file
4. Click Load Task

**Expected:**
- ✓ Form validation error
- ✓ Cannot submit

### Test 6.3: No File Selected
**Steps:**
1. Enter task name
2. Don't select file
3. Click Load Task

**Expected:**
- ✓ "Please select a WASM file" error
- ✓ No upload attempted

---

## 7. Performance Tests

### Test 7.1: Multiple Tasks
**Steps:**
1. Load 5 different tasks
2. Start all 5
3. Check performance

**Expected:**
- ✓ All execute successfully
- ✓ No crashes
- ✓ Metrics tracked separately

### Test 7.2: Rapid Execution
**Steps:**
1. Load one task
2. Click Start 10 times rapidly

**Expected:**
- ✓ All executions recorded
- ✓ History shows 10 entries
- ✓ Metrics accumulate correctly

---

## 8. CLI vs Web Parity Tests

### Test 8.1: CLI Execution
**Steps:**
```bash
./target/release/wasm-os run examples/simple.wasm
```

**Expected:**
- ✓ Execution time shown
- ✓ Instructions: 6
- ✓ Syscalls: 2
- ✓ Memory: 0 bytes

### Test 8.2: Web Execution (Same File)
**Steps:**
1. Execute `simple.wasm` on Execute page

**Expected:**
- ✓ Same instruction count (6)
- ✓ Same syscall count (2)
- ✓ Results match CLI

### Test 8.3: CLI Inspect
**Steps:**
```bash
./target/release/wasm-os inspect examples/simple.wasm
```

**Expected:**
- ✓ Module info displayed
- ✓ Security analysis shown

### Test 8.4: Web Inspect (Same File)
**Steps:**
1. Inspect `simple.wasm` on Inspect page

**Expected:**
- ✓ Same module info as CLI
- ✓ Same security warnings

---

## 9. Security Tests

### Test 9.1: Resource Limits
**Create test file with loop:**
```wat
(module
  (func $main
    (loop $infinite
      br $infinite
    )
  )
  (export "main" (func $main))
)
```

**Expected:**
- ✓ Execution time limit hit (5s)
- ✓ Task fails with timeout error
- ✓ System remains stable

### Test 9.2: Memory Bounds
**Expected:**
- ✓ Memory limited to 16 pages
- ✓ Out-of-bounds access caught
- ✓ Error message shown

---

## 10. Integration Tests

### Test 10.1: Full Workflow
**Steps:**
1. Start server
2. Open Dashboard
3. Load task on Tasks page
4. Execute 3 times
5. View history
6. Check Monitor page
7. Inspect module
8. Delete task

**Expected:**
- ✓ All pages work together
- ✓ Data consistent across pages
- ✓ No errors

### Test 10.2: Multi-User Simulation
**Steps:**
1. Open 2 browser tabs
2. Load different tasks in each
3. Execute both

**Expected:**
- ✓ Both tasks tracked separately
- ✓ Stats update correctly
- ✓ No conflicts

---

## Test Results Template

```
Test Case: [ID]
Date: [Date]
Tester: [Name]

Steps Executed:
1. ✓/✗ Step 1
2. ✓/✗ Step 2
3. ✓/✗ Step 3

Expected Results: ✓/✗
Actual Results: [Description]
Issues Found: [None/Description]
Status: PASS/FAIL
```

---

## Quick Test Script

```bash
#!/bin/bash
echo "Running WASM-OS Tests..."

# Test 1: CLI execution
echo "Test 1: CLI Execution"
./target/release/wasm-os run examples/simple.wasm

# Test 2: Start server
echo "Test 2: Starting Server"
./target/release/wasm-os server --port 8080 &
SERVER_PID=$!
sleep 3

# Test 3: API health
echo "Test 3: API Health"
curl -s http://localhost:8080/stats

# Test 4: Load task via API
echo "Test 4: Load Task"
BYTES=$(hexdump -v -e '1/1 "%d,"' examples/simple.wasm | sed 's/,$//')
curl -s -X POST http://localhost:8080/tasks \
  -H "Content-Type: application/json" \
  -d "{\"name\": \"test\", \"wasm_data\": [$BYTES]}"

# Cleanup
kill $SERVER_PID
echo "Tests Complete!"
```

---

## Success Criteria

**All tests should:**
- ✓ Execute without crashes
- ✓ Show correct metrics
- ✓ Display proper error messages
- ✓ Update UI in real-time
- ✓ Match CLI behavior
- ✓ Handle edge cases gracefully

**Project is ready when:**
- [ ] All 10 test categories pass
- [ ] No critical bugs found
- [ ] Performance acceptable
- [ ] Documentation complete
