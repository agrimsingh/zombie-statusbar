#!/bin/bash

# Zombie Status Bar - Launch Script
echo "Starting Zombie Status Bar..."

# Build in release mode if binary doesn't exist or source is newer
if [ ! -f "target/release/zombie-statusbar" ] || [ "src/main.rs" -nt "target/release/zombie-statusbar" ]; then
    echo "Building application..."
    cargo build --release
fi

# Launch the application
echo "Launching status bar application..."
./target/release/zombie-statusbar
