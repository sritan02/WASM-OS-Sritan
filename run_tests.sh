#!/bin/bash

echo "╔══════════════════════════════════════════════════════════════╗"
echo "║              WASM-OS Automated Test Suite                   ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo ""

PASS=0
FAIL=0

# Test 1: CLI Execution
echo "Test 1: CLI Execution (simple.wasm)"
if ./target/release/wasm-os run examples/simple.wasm 2>&1 | grep -q "Execution completed"; then
    echo "✓ PASS"
    ((PASS++))
else
    echo "✗ FAIL"
    ((FAIL++))
fi
echo ""

# Test 2: CLI Execution (math.wasm)
echo "Test 2: CLI Execution (math.wasm)"
if ./target/release/wasm-os run examples/math.wasm 2>&1 | grep -q "Execution completed"; then
    echo "✓ PASS"
    ((PASS++))
else
    echo "✗ FAIL"
    ((FAIL++))
fi
echo ""

# Test 3: CLI Execution (sensor.wasm)
echo "Test 3: CLI Execution (sensor.wasm)"
if ./target/release/wasm-os run examples/sensor.wasm 2>&1 | grep -q "Execution completed"; then
    echo "✓ PASS"
    ((PASS++))
else
    echo "✗ FAIL"
    ((FAIL++))
fi
echo ""

# Test 4: CLI Execution (alert.wasm)
echo "Test 4: CLI Execution (alert.wasm)"
if ./target/release/wasm-os run examples/alert.wasm 2>&1 | grep -q "Execution completed"; then
    echo "✓ PASS"
    ((PASS++))
else
    echo "✗ FAIL"
    ((FAIL++))
fi
echo ""

# Test 5: CLI Inspect
echo "Test 5: CLI Inspect"
if ./target/release/wasm-os inspect examples/simple.wasm 2>&1 | grep -q "WASM Module Inspection"; then
    echo "✓ PASS"
    ((PASS++))
else
    echo "✗ FAIL"
    ((FAIL++))
fi
echo ""

# Start server for API tests
echo "Starting server for API tests..."
lsof -ti:8080 | xargs kill -9 2>/dev/null
./target/release/wasm-os server --port 8080 > /tmp/wasm-server.log 2>&1 &
SERVER_PID=$!
sleep 3

# Test 6: API Health
echo "Test 6: API Health Check"
if curl -s http://localhost:8080/stats | grep -q "success"; then
    echo "✓ PASS"
    ((PASS++))
else
    echo "✗ FAIL"
    ((FAIL++))
fi
echo ""

# Test 7: API Load Task
echo "Test 7: API Load Task"
BYTES=$(hexdump -v -e '1/1 "%d,"' examples/simple.wasm | sed 's/,$//')
RESPONSE=$(curl -s -X POST http://localhost:8080/tasks \
  -H "Content-Type: application/json" \
  -d "{\"name\": \"test-task\", \"wasm_data\": [$BYTES]}")

if echo "$RESPONSE" | grep -q '"success":true'; then
    echo "✓ PASS"
    ((PASS++))
    TASK_ID=$(echo "$RESPONSE" | grep -o '"data":"[^"]*"' | cut -d'"' -f4)
else
    echo "✗ FAIL"
    ((FAIL++))
    TASK_ID=""
fi
echo ""

# Test 8: API Start Task
if [ -n "$TASK_ID" ]; then
    echo "Test 8: API Start Task"
    if curl -s -X POST "http://localhost:8080/tasks/$TASK_ID/start" | grep -q "success"; then
        echo "✓ PASS"
        ((PASS++))
    else
        echo "✗ FAIL"
        ((FAIL++))
    fi
    echo ""
    
    # Test 9: API Get Task
    echo "Test 9: API Get Task Info"
    if curl -s "http://localhost:8080/tasks/$TASK_ID" | grep -q "execution_history"; then
        echo "✓ PASS"
        ((PASS++))
    else
        echo "✗ FAIL"
        ((FAIL++))
    fi
    echo ""
    
    # Test 10: API Delete Task
    echo "Test 10: API Delete Task"
    if curl -s -X DELETE "http://localhost:8080/tasks/$TASK_ID" | grep -q "success"; then
        echo "✓ PASS"
        ((PASS++))
    else
        echo "✗ FAIL"
        ((FAIL++))
    fi
    echo ""
else
    echo "Test 8-10: SKIPPED (no task ID)"
    ((FAIL+=3))
fi

# Test 11: Web Files Exist
echo "Test 11: Web Files Exist"
if [ -f "web/index.html" ] && [ -f "web/js/api.js" ] && [ -f "web/css/style.css" ]; then
    echo "✓ PASS"
    ((PASS++))
else
    echo "✗ FAIL"
    ((FAIL++))
fi
echo ""

# Test 12: All Example Files Exist
echo "Test 12: Example Files Exist"
if [ -f "examples/simple.wasm" ] && [ -f "examples/math.wasm" ] && \
   [ -f "examples/sensor.wasm" ] && [ -f "examples/alert.wasm" ]; then
    echo "✓ PASS"
    ((PASS++))
else
    echo "✗ FAIL"
    ((FAIL++))
fi
echo ""

# Cleanup
kill $SERVER_PID 2>/dev/null

# Results
echo "╔══════════════════════════════════════════════════════════════╗"
echo "║                      Test Results                            ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo ""
echo "Total Tests: $((PASS + FAIL))"
echo "Passed: $PASS"
echo "Failed: $FAIL"
echo ""

if [ $FAIL -eq 0 ]; then
    echo "✓ ALL TESTS PASSED!"
    exit 0
else
    echo "✗ SOME TESTS FAILED"
    exit 1
fi
