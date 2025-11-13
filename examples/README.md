# current-taskd Examples

This directory contains example configurations and scripts for integrating `current-taskd` with various Linux desktop components.

## Quick Installation

Run the automated installation script:

```bash
./scripts/install.sh
```

This will:
- Build and install the binary to `~/.local/bin/`
- Install rofi interface script and theme
- Provide configuration examples for i3status-rust

## Manual Installation

### 1. Rofi Interface

Install the rofi script and theme:

```bash
# Copy script to PATH
cp scripts/rofi-task.sh ~/.local/bin/
chmod +x ~/.local/bin/rofi-task.sh

# Install theme (optional)
mkdir -p ~/.config/rofi
cp rofi/task-theme.rasi ~/.config/rofi/
```

Use the rofi interface with the custom theme:
```bash
rofi-task.sh menu -theme ~/.config/rofi/task-theme.rasi
```

### 2. i3status-rust Integration

Add to your `~/.config/i3status-rust/config.toml`:
```toml
[[block]]
block = "custom"
command = "current-taskd get || echo ''"
format = "$text"
interval = 8
```

## Usage Examples

### Basic Commands
```bash
# Set a task
current-taskd set "Working on documentation"

# Get current task
current-taskd get

# Clear task
current-taskd set ""
```

### With Rofi Interface
```bash
# Interactive task setting
rofi-task.sh set

# Show task management menu
rofi-task.sh menu

# Show current task
rofi-task.sh get
```

### Key Bindings (i3wm example)

Add to your `~/.config/i3/config`:
```
# Task management with rofi
bindsym $mod+t exec --no-startup-id "rofi-task.sh menu"
bindsym $mod+Shift+t exec --no-startup-id "rofi-task.sh set"
```

## File Structure

```
examples/
├── rofi/
│   └── task-theme.rasi                 # Rofi theme for task interface
├── i3status/
│   └── current-task-config             # Legacy i3status configuration
├── scripts/
│   ├── install.sh                      # Automated installation
│   ├── uninstall.sh                    # Clean removal
│   └── rofi-task.sh                    # Rofi interface script
└── README.md                           # This file
```

## Troubleshooting

### Binary Not Found
```bash
# Verify binary location
which current-taskd

# Check if ~/.local/bin is in PATH
echo $PATH | grep -o ~/.local/bin
```

### Task Not Persisting
```bash
# Check config directory
ls -la ~/.config/current-taskd/

# Verify XDG_CONFIG_HOME (if set)
echo $XDG_CONFIG_HOME
```

### Rofi Interface Not Working
```bash
# Test rofi
rofi -e "Test message"

# Check if rofi-task.sh is in PATH
which rofi-task.sh

# Test rofi interface
rofi-task.sh get
```

## Customization

### Rofi Theme
Edit `rofi/task-theme.rasi` to customize:
- Colors and background
- Border styles and radius
- Font and text styling
- Window dimensions

### Rofi Interface Behavior
Edit `scripts/rofi-task.sh` to customize:
```bash
# Change window width
rofi -dmenu -p "Set task:" -theme-str 'window {width: 60%;}'

# Add more menu options
echo -e "Set new task\nShow current task\nClear task\nTask history" | rofi -dmenu

# Customize notification behavior
notify-send -t 3000 "Custom message" "$TASK"  # Longer timeout
```
