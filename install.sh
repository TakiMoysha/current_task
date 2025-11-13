#!/bin/bash

# Install script for current-taskd

set -e

echo "Building current-taskd..."
cargo build --release

echo "Installing to /usr/local/bin..."
sudo cp target/release/current-taskd /usr/local/bin/

echo "Setting permissions..."
sudo chmod +x /usr/local/bin/current-taskd

echo "Installation complete!"
echo ""
echo "Usage:"
echo "  current-taskd set \"Your task name\""
echo "  current-taskd get"
echo ""
echo "For i3status integration, see README.md"
