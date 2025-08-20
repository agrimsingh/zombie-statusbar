#!/bin/bash

set -e

echo "🧟 Zombie Status Bar - Auto-Start Setup"
echo "======================================"

# Get the current directory
CURRENT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BINARY_PATH="$CURRENT_DIR/target/release/zombie-statusbar"

# Build if needed
if [ ! -f "$BINARY_PATH" ]; then
    echo "📦 Building application..."
    cargo build --release
fi

# Create launch agent directory
mkdir -p ~/Library/LaunchAgents

# Create the plist file
PLIST_PATH="$HOME/Library/LaunchAgents/com.zombie-statusbar.plist"

echo "📝 Creating launch agent at $PLIST_PATH"

cat > "$PLIST_PATH" << EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.zombie-statusbar</string>
    <key>ProgramArguments</key>
    <array>
        <string>$BINARY_PATH</string>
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

# Unload if already loaded (ignore errors)
launchctl unload "$PLIST_PATH" 2>/dev/null || true

# Load the launch agent
echo "🚀 Loading launch agent..."
launchctl load "$PLIST_PATH"

echo ""
echo "✅ Setup complete! Zombie Status Bar will now:"
echo "   • Start automatically when you log in"
echo "   • Restart if it crashes"
echo "   • Run in the background"
echo ""
echo "🔧 Management commands:"
echo "   Stop:  launchctl unload ~/Library/LaunchAgents/com.zombie-statusbar.plist"
echo "   Start: launchctl load ~/Library/LaunchAgents/com.zombie-statusbar.plist"
echo "   Logs:  tail -f /tmp/zombie-statusbar.log"
echo ""
echo "The app should appear in your status bar now!"
