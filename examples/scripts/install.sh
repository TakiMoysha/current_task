#!/bin/bash

# Installation script for current-taskd

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$(dirname "$SCRIPT_DIR")")"

echo "🚀 Installing current-taskd..."

# Build the project
echo "📦 Building current-taskd..."
cd "$PROJECT_ROOT"
cargo build --release

# Create local bin directory
mkdir -p ~/.local/bin

# Install binaries
echo "📋 Installing binaries..."
cp target/release/current-taskd ~/.local/bin/
cp examples/scripts/rofi-task.sh ~/.local/bin/

# Make scripts executable
chmod +x ~/.local/bin/current-taskd
chmod +x ~/.local/bin/rofi-task.sh

# Install rofi theme (optional)
echo "🎨 Installing rofi theme..."
mkdir -p ~/.config/rofi
cp examples/rofi/task-theme.rasi ~/.config/rofi/ 2>/dev/null || true

echo "🎉 Installation complete!"
echo ""
echo "📋 Usage:"
echo "1. Set your first task: rofi-task.sh set"
echo "2. Open task menu: rofi-task.sh menu"
echo "3. Get current task: current-taskd get"
echo ""
echo "📁 Configuration files:"
echo "- Task storage: ~/.config/current-taskd/task_state.json"
echo "- Rofi theme: ~/.config/rofi/task-theme.rasi"
echo ""
echo "🔧 i3wm key bindings (add to ~/.config/i3/config):"
echo "bindsym \$mod+t exec rofi-task.sh menu"
echo "bindsym \$mod+Shift+t exec rofi-task.sh set"
echo ""
echo "📊 i3status-rust integration:"
echo "[[block]]"
echo "block = \"custom\""
echo "command = \"current-taskd get || echo ''\""
echo "format = \"\$text\""
echo "interval = 8"
