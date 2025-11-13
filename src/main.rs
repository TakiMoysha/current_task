use anyhow::Result;
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "current-taskd")]
#[command(about = "A simple tool for managing your current working task")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Set the current working task
    Set {
        /// The task name to set
        task: String,
    },
    /// Get the current working task
    Get,
}

#[derive(Serialize, Deserialize, Default)]
struct TaskState {
    current_task: Option<String>,
    last_updated: Option<String>,
}

struct TaskManager {
    state_file: PathBuf,
}

impl TaskManager {
    fn new() -> Result<Self> {
        let config_dir = Self::get_config_dir()?;
        let app_dir = config_dir.join("current-taskd");
        fs::create_dir_all(&app_dir)?;
        
        let state_file = app_dir.join("task_state.json");
        
        Ok(TaskManager { state_file })
    }

    fn get_config_dir() -> Result<PathBuf> {
        // Check XDG_CONFIG_HOME first
        if let Ok(xdg_config) = env::var("XDG_CONFIG_HOME") {
            return Ok(PathBuf::from(xdg_config));
        }
        
        // Fall back to ~/.config
        dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))
    }

    fn load_state(&self) -> Result<TaskState> {
        if !self.state_file.exists() {
            return Ok(TaskState::default());
        }

        let content = fs::read_to_string(&self.state_file)?;
        let state: TaskState = serde_json::from_str(&content)?;
        Ok(state)
    }

    fn save_state(&self, state: &TaskState) -> Result<()> {
        let content = serde_json::to_string_pretty(state)?;
        fs::write(&self.state_file, content)?;
        Ok(())
    }

    fn set_task(&self, task: String) -> Result<()> {
        let mut state = self.load_state()?;
        state.current_task = Some(task);
        state.last_updated = Some(chrono::Utc::now().to_rfc3339());
        self.save_state(&state)?;
        Ok(())
    }

    fn get_task(&self) -> Result<Option<String>> {
        let state = self.load_state()?;
        Ok(state.current_task)
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let task_manager = TaskManager::new()?;

    match cli.command {
        Commands::Set { task } => {
            task_manager.set_task(task.clone())?;
            println!("Task set: {}", task);
        }
        Commands::Get => {
            match task_manager.get_task()? {
                Some(task) => println!("{}", task),
                None => println!("No current task set"),
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_task_manager() -> (TaskManager, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let state_file = temp_dir.path().join("task_state.json");
        let task_manager = TaskManager { state_file };
        (task_manager, temp_dir)
    }

    #[test]
    fn test_task_state_default() {
        let state = TaskState::default();
        assert!(state.current_task.is_none());
        assert!(state.last_updated.is_none());
    }

    #[test]
    fn test_load_state_nonexistent_file() {
        let (task_manager, _temp_dir) = create_test_task_manager();
        let state = task_manager.load_state().unwrap();
        assert!(state.current_task.is_none());
        assert!(state.last_updated.is_none());
    }

    #[test]
    fn test_save_and_load_state() {
        let (task_manager, _temp_dir) = create_test_task_manager();
        
        let mut state = TaskState::default();
        state.current_task = Some("Test task".to_string());
        state.last_updated = Some("2024-01-01T00:00:00Z".to_string());
        
        task_manager.save_state(&state).unwrap();
        let loaded_state = task_manager.load_state().unwrap();
        
        assert_eq!(loaded_state.current_task, Some("Test task".to_string()));
        assert_eq!(loaded_state.last_updated, Some("2024-01-01T00:00:00Z".to_string()));
    }

    #[test]
    fn test_set_task() {
        let (task_manager, _temp_dir) = create_test_task_manager();
        
        task_manager.set_task("My new task".to_string()).unwrap();
        
        let state = task_manager.load_state().unwrap();
        assert_eq!(state.current_task, Some("My new task".to_string()));
        assert!(state.last_updated.is_some());
    }

    #[test]
    fn test_get_task_empty() {
        let (task_manager, _temp_dir) = create_test_task_manager();
        
        let task = task_manager.get_task().unwrap();
        assert!(task.is_none());
    }

    #[test]
    fn test_get_task_with_value() {
        let (task_manager, _temp_dir) = create_test_task_manager();
        
        task_manager.set_task("Test task".to_string()).unwrap();
        let task = task_manager.get_task().unwrap();
        
        assert_eq!(task, Some("Test task".to_string()));
    }

    #[test]
    fn test_update_existing_task() {
        let (task_manager, _temp_dir) = create_test_task_manager();
        
        task_manager.set_task("First task".to_string()).unwrap();
        task_manager.set_task("Second task".to_string()).unwrap();
        
        let task = task_manager.get_task().unwrap();
        assert_eq!(task, Some("Second task".to_string()));
    }

    #[test]
    fn test_xdg_config_fallback() {
        let original = env::var("XDG_CONFIG_HOME").ok();
        
        // Remove XDG_CONFIG_HOME to test fallback
        unsafe {
            env::remove_var("XDG_CONFIG_HOME");
        }
        let config_dir = TaskManager::get_config_dir().unwrap();
        
        // Should fall back to dirs::config_dir()
        let expected = dirs::config_dir().unwrap();
        assert_eq!(config_dir, expected);
        
        // Clean up
        unsafe {
            match original {
                Some(val) => env::set_var("XDG_CONFIG_HOME", val),
                None => env::remove_var("XDG_CONFIG_HOME"),
            }
        }
    }

    #[test]
    fn test_task_persistence_across_instances() {
        let temp_dir = TempDir::new().unwrap();
        let state_file = temp_dir.path().join("task_state.json");
        
        // First instance
        {
            let task_manager = TaskManager { state_file: state_file.clone() };
            task_manager.set_task("Persistent task".to_string()).unwrap();
        }
        
        // Second instance
        {
            let task_manager = TaskManager { state_file };
            let task = task_manager.get_task().unwrap();
            assert_eq!(task, Some("Persistent task".to_string()));
        }
    }

    #[test]
    fn test_json_serialization() {
        let state = TaskState {
            current_task: Some("Test task".to_string()),
            last_updated: Some("2024-01-01T00:00:00Z".to_string()),
        };
        
        let json = serde_json::to_string(&state).unwrap();
        let deserialized: TaskState = serde_json::from_str(&json).unwrap();
        
        assert_eq!(deserialized.current_task, state.current_task);
        assert_eq!(deserialized.last_updated, state.last_updated);
    }
}
