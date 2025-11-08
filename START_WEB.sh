#!/bin/bash

echo "=========================================="
echo "WASM-OS Web Interface Launcher"
echo "=========================================="
echo ""

# Build if needed
if [ ! -f "./target/release/wasm-os" ]; then
    echo "Building WASM-OS..."
    cargo build --release
    echo ""
fi

# Start the server
echo "Starting WASM-OS server with web interface..."
echo ""
echo "Web UI: http://localhost:8080/"
echo "API:    http://localhost:8080/stats"
echo ""
echo "Press Ctrl+C to stop"
echo ""

./target/release/wasm-os server --port 8080
