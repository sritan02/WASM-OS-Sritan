#!/bin/bash

echo "=========================================="
echo "WASM-OS: Sandboxed WebAssembly Runtime"
echo "=========================================="
echo ""

WASM_OS="./target/release/wasm-os"

# 1. Run WASM module directly
echo "1. Running WASM module directly..."
echo "Command: $WASM_OS run examples/simple.wasm"
echo ""
$WASM_OS run examples/simple.wasm
echo ""

# 2. Inspect WASM module
echo "=========================================="
echo "2. Inspecting WASM module for security..."
echo "Command: $WASM_OS inspect examples/simple.wasm"
echo ""
$WASM_OS inspect examples/simple.wasm
echo ""

# 3. Test scheduler
echo "=========================================="
echo "3. Testing Interactive Scheduler..."
echo "Command: $WASM_OS schedule"
echo ""
echo -e "load examples/simple.wasm sensor-reader\nlist\nstats\nquit" | $WASM_OS schedule
echo ""

# 4. Start HTTP server
echo "=========================================="
echo "4. Starting HTTP API Server..."
echo "Command: $WASM_OS server --port 8080"
echo ""
$WASM_OS server --port 8080 &
SERVER_PID=$!
sleep 2

# 5. Test API endpoints
echo "=========================================="
echo "5. Testing HTTP API Endpoints..."
echo ""

echo "GET /stats"
curl -s http://localhost:8080/stats | python3 -m json.tool 2>/dev/null || curl -s http://localhost:8080/stats
echo ""
echo ""

echo "GET /tasks"
curl -s http://localhost:8080/tasks | python3 -m json.tool 2>/dev/null || curl -s http://localhost:8080/tasks
echo ""
echo ""

# 6. Cleanup
echo "=========================================="
echo "6. Stopping server..."
kill $SERVER_PID 2>/dev/null
echo "Server stopped (PID: $SERVER_PID)"
echo ""

echo "=========================================="
echo "WASM-OS Demo Complete!"
echo "=========================================="
echo ""
echo "Available commands:"
echo "  $WASM_OS run <file>       - Execute WASM module"
echo "  $WASM_OS inspect <file>   - Analyze module security"
echo "  $WASM_OS schedule         - Interactive task scheduler"
echo "  $WASM_OS server --port N  - Start HTTP API server"
echo ""
