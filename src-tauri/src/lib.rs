mod commands;
mod error;
mod tts;

use std::path::PathBuf;

use directories::ProjectDirs;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use commands::*;

fn init_logging() {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer())
        .init();
}

fn get_models_dir() -> PathBuf {
    // First check if there's a bundled resources dir
    if let Ok(exe_path) = std::env::current_exe() {
        let resources_dir = exe_path
            .parent()
            .map(|p| p.join("resources").join("models"));
        if let Some(dir) = resources_dir {
            if dir.exists() {
                return dir;
            }
        }
    }

    // Fall back to user data directory
    ProjectDirs::from("dev", "sveinbjorn", "audaio")
        .map(|dirs| dirs.data_dir().join("models"))
        .unwrap_or_else(|| PathBuf::from("./models"))
}

fn ensure_models_dir(dir: &PathBuf) {
    if !dir.exists() {
        if let Err(e) = std::fs::create_dir_all(dir) {
            tracing::warn!(?dir, error = %e, "Failed to create models directory");
        } else {
            info!(?dir, "Created models directory");
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_logging();

    let models_dir = get_models_dir();
    ensure_models_dir(&models_dir);

    // Get Coqui port from settings or use default
    let coqui_port = commands::get_settings().coqui_server_port;

    // Initialize TTS engine
    tts::init_engine(models_dir, coqui_port);

    info!("Starting Audaio");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            // Synthesis
            synthesize,
            synthesize_preview,
            // Voices
            list_voices,
            get_voice,
            check_coqui_available,
            start_coqui_server,
            stop_coqui_server,
            // Settings
            commands::get_settings,
            save_settings,
            reset_settings,
            commands::get_models_dir,
            get_app_data_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
