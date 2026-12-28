use std::env;
use std::fs;
use std::path::PathBuf;

use crate::error::{Error, Result};

pub fn home_dir() -> Result<PathBuf> {
    env::var("HOME")
        .map(PathBuf::from)
        .map_err(|_| Error::validation("HOME is not set"))
}

pub fn default_vault_path() -> Result<PathBuf> {
    Ok(home_dir()?.join("Documents").join("TaskTracker"))
}

pub fn config_dir() -> Result<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Ok(PathBuf::from(xdg).join("task-tracker"));
        }
    }
    Ok(home_dir()?.join(".config").join("task-tracker"))
}

pub fn config_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.json"))
}

pub fn read_configured_vault() -> Result<PathBuf> {
    if let Ok(override_dir) = env::var("TASK_TRACKER_VAULT") {
        if !override_dir.trim().is_empty() {
            return Ok(PathBuf::from(override_dir));
        }
    }
    let path = config_file()?;
    if path.exists() {
        let raw = fs::read_to_string(path)?;
        let value: serde_json::Value = serde_json::from_str(&raw)?;
        if let Some(vault) = value.get("vaultPath").and_then(|item| item.as_str()) {
            if !vault.trim().is_empty() {
                return Ok(PathBuf::from(vault));
            }
        }
    }
    default_vault_path()
}

pub fn write_configured_vault(path: &str) -> Result<()> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir)?;
    let payload = serde_json::json!({ "vaultPath": path });
    fs::write(config_file()?, serde_json::to_string_pretty(&payload)?)?;
    Ok(())
}
