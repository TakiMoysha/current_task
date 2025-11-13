#!/bin/bash

# Uninstallation script for current-taskd

echo "🗑️  Uninstalling current-taskd..."

# Remove binaries
echo "📦 Removing binaries..."
rm -f ~/.local/bin/current-taskd
rm -f ~/.local/bin/rofi-task.sh

# Remove rofi theme (optional)
echo "🧹 Cleaning up rofi theme..."
rm -f ~/.config/rofi/task-theme.rasi

echo "✅ Uninstallation complete!"
echo ""
echo "📋 Note: Configuration data preserved at:"
echo "   ~/.config/current-taskd/task_state.json"
echo ""
echo "🗑️  To completely remove all data:"
echo "   rm -rf ~/.config/current-taskd/"
