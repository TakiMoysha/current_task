# current-taskd

A simple, lightweight tool for managing your current working task, perfect for integration with i3status-rust and desktop environments.

## Features

- **Set current task**: Store your current working task persistently
- **Get current task**: Retrieve the current task for display in status bars
- **XDG Base Directory support**: Respects `XDG_CONFIG_HOME` environment variable
- **File-based storage**: Tasks are stored in `$XDG_CONFIG_HOME/current-taskd/task_state.json` or `~/.config/current-taskd/task_state.json`
- **Timestamp tracking**: Automatically tracks when tasks were last updated
- **Lightweight**: No dependencies, pure standard library, single binary

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd current-taskd
```

2. Build the project:
```bash
cargo build --release
```

3. Install the binary (optional):
```bash
sudo cp target/release/current-taskd /usr/local/bin/
```

4. For desktop integration with rofi and i3status-rust:
```bash
./examples/scripts/install.sh
```

## Usage

### Set a task
```bash
current-taskd set "Working on Rust daemon project"
```

### Get current task
```bash
current-taskd get
```


## Integration with i3status-rust

Add this to your `~/.config/i3status-rust/config.toml`:

```toml
[[block]]
block = "custom"
command = "current-taskd get || echo ''"
format = "$text"
interval = 10
```

The `|| echo ''` ensures the block doesn't show error messages when no task is set.

## File Storage

Tasks are stored in JSON format at `$XDG_CONFIG_HOME/current-taskd/task_state.json` (or `~/.config/current-taskd/task_state.json` if `XDG_CONFIG_HOME` is not set):

```json
{
  "current_task": "Working on Rust daemon project",
  "last_updated": "2024-11-13T02:25:00.000Z"
}
```

### XDG Base Directory Support

The application follows the XDG Base Directory Specification:
- If `XDG_CONFIG_HOME` is set, uses `$XDG_CONFIG_HOME/current-taskd/`
- Otherwise falls back to `~/.config/current-taskd/`

Example with custom config directory:
```bash
export XDG_CONFIG_HOME=/custom/config
current-taskd set "My task"  # Stores in /custom/config/current-taskd/task_state.json
```

## Testing

Run the comprehensive test suite:

```bash
cargo test
```

The tests cover:
- Task state management (set/get/update)
- File persistence across application instances
- XDG Base Directory specification compliance
- JSON serialization/deserialization
- Error handling for missing files

## Future Features

- Task time tracking
- Task history
- Notifications for task reminders
- Integration with project management tools
- Web interface for task management

## License

MIT License
