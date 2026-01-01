use tracing::{debug, info};

use crate::error::AppError;
use crate::tts::config::{Backend, CoquiSettings, PiperSettings, SynthesisRequest, SynthesisResult};
use crate::tts::engine;

#[tauri::command]
pub async fn synthesize(
    text: String,
    backend: Backend,
    piper_settings: Option<PiperSettings>,
    coqui_settings: Option<CoquiSettings>,
) -> Result<SynthesisResult, AppError> {
    if text.trim().is_empty() {
        return Err(AppError::Config("Text cannot be empty".to_string()));
    }

    info!(
        backend = ?backend,
        text_len = text.len(),
        "Synthesizing text"
    );

    let request = SynthesisRequest {
        text,
        backend,
        piper: piper_settings,
        coqui: coqui_settings,
    };

    let result = engine().synthesize(request).await?;

    debug!(
        format = %result.format,
        sample_rate = result.sample_rate,
        duration = result.duration_secs,
        "Synthesis complete"
    );

    Ok(result)
}

#[tauri::command]
pub async fn synthesize_preview(
    voice_id: String,
    backend: Backend,
) -> Result<SynthesisResult, AppError> {
    let preview_text = "Hello, this is a preview of the selected voice.";

    let request = match backend {
        Backend::Piper => SynthesisRequest {
            text: preview_text.to_string(),
            backend,
            piper: Some(PiperSettings {
                voice_model: voice_id,
                ..Default::default()
            }),
            coqui: None,
        },
        Backend::Coqui => SynthesisRequest {
            text: preview_text.to_string(),
            backend,
            piper: None,
            coqui: Some(CoquiSettings {
                model: voice_id,
                ..Default::default()
            }),
        },
    };

    engine().synthesize(request).await
}
