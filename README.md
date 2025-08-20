# Zombie Status Bar

A macOS status bar application that monitors and manages development processes running on ports 3000-3020.

## Features

- **Real-time monitoring**: Scans ports 3000-3020 every 2 seconds using `lsof`
- **Status bar display**: Shows clean process count as "0", "1", "2" etc. with detailed tooltips
- **Dynamic menu**: Click to reveal menu with individual process entries and bulk actions
- **Safe process termination**: Uses SIGTERM→SIGKILL fallback for clean shutdowns
- **Multi-threaded architecture**: Non-blocking UI with efficient background monitoring

## Requirements

- macOS (uses macOS-specific system tray APIs)
- Rust 1.70+
- `lsof` command (pre-installed on macOS)

## Installation

### Quick Setup (Recommended)

1. Clone and install as background service:

```bash
git clone <repository-url>
cd zombie-statusbar
./install.sh
```

This will build the app and set it up to run automatically in the background.

### Manual Installation

1. Clone the repository:

```bash
git clone <repository-url>
cd zombie-statusbar
```

2. Build the application:

```bash
cargo build --release
```

3. Run manually (stops when terminal closes):

```bash
cargo run --release
```

## Usage

1. **Launch**: Run the application - it will appear in your macOS status bar
2. **Monitor**: The status bar shows:
   - "0" when no development processes are running
   - Clean numbers "1", "2", "3" etc. when processes are detected (with tooltip showing ports)
3. **Manage**: Click the status bar icon to open the menu:
   - **Kill All Processes**: Terminates all detected development processes
   - **Quit**: Exits the application
   - **Individual entries**: "Kill: Port 3001: node (PID 1234)" - click to kill specific process

## Running Automatically

The `./install.sh` script (recommended above) handles this automatically. For manual setup:

### Option 1: macOS Launch Agent (Recommended)

Create a launch agent to run automatically on login:

```bash
# Create the launch agent directory
mkdir -p ~/Library/LaunchAgents

# Create the plist file
cat > ~/Library/LaunchAgents/com.zombie-statusbar.plist << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.zombie-statusbar</string>
    <key>ProgramArguments</key>
    <array>
        <string>/Users/YOUR_USERNAME/Downloads/ai fun projects/zombie-statusbar/target/release/zombie-statusbar</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/tmp/zombie-statusbar.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/zombie-statusbar.error.log</string>
</dict>
</plist>
EOF

# Replace YOUR_USERNAME with your actual username
sed -i '' "s/YOUR_USERNAME/$(whoami)/g" ~/Library/LaunchAgents/com.zombie-statusbar.plist

# Load the launch agent
launchctl load ~/Library/LaunchAgents/com.zombie-statusbar.plist
```

### Option 2: Background Process

Run in background (will stop when terminal closes):

```bash
nohup ./target/release/zombie-statusbar > /tmp/zombie-statusbar.log 2>&1 &
```

### Option 3: Login Items (GUI)

1. Open System Preferences → Users & Groups → Login Items
2. Click "+" and add the compiled binary at `target/release/zombie-statusbar`

### Managing the Service

```bash
# Stop the service
launchctl unload ~/Library/LaunchAgents/com.zombie-statusbar.plist

# Start the service
launchctl load ~/Library/LaunchAgents/com.zombie-statusbar.plist

# Check if running
launchctl list | grep zombie-statusbar

# View logs
tail -f /tmp/zombie-statusbar.log
```

## How It Works

The application uses a multi-threaded architecture:

- **Main thread**: Handles UI events and menu interactions
- **Monitor thread**: Runs `lsof -ti :PORT -sTCP:LISTEN` every 2 seconds for ports 3000-3020
- **Menu handler thread**: Processes menu clicks and maps them to process termination actions

Process killing uses a safe two-step approach:

1. Send SIGTERM (graceful shutdown)
2. Wait 500ms, then send SIGKILL if process still exists

## Development

Build in debug mode:

```bash
cargo build
```

Run with logging:

```bash
RUST_LOG=debug cargo run
```

## Architecture

- `tray-icon`: macOS status bar integration
- `winit`: Event loop management
- `nix`: Signal handling (SIGTERM/SIGKILL)
- `crossbeam-channel`: Thread communication
- `tokio`: Async runtime (future extensibility)

## Limitations

- macOS only (uses Cocoa/Core Graphics APIs)
- Requires `lsof` command availability
- Monitors fixed port range (3000-3020)
- May require elevated permissions for killing some processes
