#!/bin/bash

echo "=========================================="
echo "WASM-OS Complete Demo"
echo "=========================================="
echo ""

# Kill any existing server
lsof -ti:8080 | xargs kill -9 2>/dev/null

echo "1. Starting WASM-OS Server..."
./target/release/wasm-os server --port 8080 &
SERVER_PID=$!
sleep 3

echo ""
echo "2. Server started (PID: $SERVER_PID)"
echo ""
echo "=========================================="
echo "Web Interface Available:"
echo "=========================================="
echo ""
echo "  Dashboard:  http://localhost:8080/"
echo "  Tasks:      http://localhost:8080/pages/tasks.html"
echo "  Execute:    http://localhost:8080/pages/execute.html"
echo "  Inspect:    http://localhost:8080/pages/inspect.html"
echo "  Monitor:    http://localhost:8080/pages/monitor.html"
echo ""
echo "=========================================="
echo "API Endpoints:"
echo "=========================================="
echo ""
echo "  Stats:      http://localhost:8080/stats"
echo "  Tasks:      http://localhost:8080/tasks"
echo ""
echo "=========================================="
echo ""
echo "Opening web browser..."
sleep 1

# Try to open browser
if command -v open &> /dev/null; then
    open http://localhost:8080/
elif command -v xdg-open &> /dev/null; then
    xdg-open http://localhost:8080/
else
    echo "Please open http://localhost:8080/ in your browser"
fi

echo ""
echo "Press Ctrl+C to stop the server"
echo ""

# Wait for Ctrl+C
trap "echo ''; echo 'Stopping server...'; kill $SERVER_PID 2>/dev/null; exit 0" INT
wait $SERVER_PID
