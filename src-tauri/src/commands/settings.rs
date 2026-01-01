use std::path::PathBuf;

use directories::ProjectDirs;
use parking_lot::RwLock;
use once_cell::sync::Lazy;
use tracing::{info, warn};

use crate::error::AppError;
use crate::tts::config::AppSettings;

static SETTINGS: Lazy<RwLock<AppSettings>> = Lazy::new(|| {
    RwLock::new(load_settings_from_disk().unwrap_or_default())
});

fn settings_path() -> Option<PathBuf> {
    ProjectDirs::from("dev", "sveinbjorn", "audaio")
        .map(|dirs| dirs.config_dir().join("settings.json"))
}

fn load_settings_from_disk() -> Option<AppSettings> {
    let path = settings_path()?;
    if !path.exists() {
        return None;
    }

    match std::fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str(&content) {
            Ok(settings) => {
                info!(?path, "Loaded settings from disk");
                Some(settings)
            }
            Err(e) => {
                warn!(?path, error = %e, "Failed to parse settings file");
                None
            }
        },
        Err(e) => {
            warn!(?path, error = %e, "Failed to read settings file");
            None
        }
    }
}

fn save_settings_to_disk(settings: &AppSettings) -> Result<(), AppError> {
    let path = settings_path().ok_or_else(|| {
        AppError::Config("Could not determine settings path".to_string())
    })?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let content = serde_json::to_string_pretty(settings)?;
    std::fs::write(&path, content)?;
    info!(?path, "Saved settings to disk");
    Ok(())
}

#[tauri::command]
pub fn get_settings() -> AppSettings {
    SETTINGS.read().clone()
}

#[tauri::command]
pub fn save_settings(settings: AppSettings) -> Result<(), AppError> {
    save_settings_to_disk(&settings)?;
    *SETTINGS.write() = settings;
    Ok(())
}

#[tauri::command]
pub fn reset_settings() -> Result<AppSettings, AppError> {
    let default_settings = AppSettings::default();
    save_settings_to_disk(&default_settings)?;
    *SETTINGS.write() = default_settings.clone();
    Ok(default_settings)
}

#[tauri::command]
pub fn get_models_dir() -> Result<PathBuf, AppError> {
    let settings = SETTINGS.read();

    if let Some(ref dir) = settings.models_dir {
        return Ok(PathBuf::from(dir));
    }

    ProjectDirs::from("dev", "sveinbjorn", "audaio")
        .map(|dirs| dirs.data_dir().join("models"))
        .ok_or_else(|| AppError::Config("Could not determine models directory".to_string()))
}

#[tauri::command]
pub fn get_app_data_dir() -> Result<PathBuf, AppError> {
    ProjectDirs::from("dev", "sveinbjorn", "audaio")
        .map(|dirs| dirs.data_dir().to_path_buf())
        .ok_or_else(|| AppError::Config("Could not determine app data directory".to_string()))
}
