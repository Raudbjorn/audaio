use tracing::info;

use crate::error::AppError;
use crate::tts::config::{Backend, Voice};
use crate::tts::engine;

#[tauri::command]
pub async fn list_voices(backend: Option<Backend>) -> Result<Vec<Voice>, AppError> {
    info!(?backend, "Listing voices");
    engine().list_voices(backend).await
}

#[tauri::command]
pub async fn get_voice(voice_id: String) -> Result<Option<Voice>, AppError> {
    let voices = engine().list_voices(None).await?;
    Ok(voices.into_iter().find(|v| v.id == voice_id))
}

#[tauri::command]
pub async fn check_coqui_available() -> Result<bool, AppError> {
    Ok(engine().coqui().check_available().await)
}

#[tauri::command]
pub async fn start_coqui_server(model: Option<String>) -> Result<(), AppError> {
    engine()
        .coqui()
        .start_server(model.as_deref())
        .await
}

#[tauri::command]
pub fn stop_coqui_server() -> Result<(), AppError> {
    engine().coqui().stop_server();
    Ok(())
}
