use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use parking_lot::Mutex;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, warn};

use crate::error::{AppError, Result};
use crate::tts::config::{Backend, CoquiSettings, Voice};

pub struct CoquiClient {
    client: Client,
    port: u16,
    server_process: Mutex<Option<Child>>,
    is_available: AtomicBool,
}

#[derive(Debug, Serialize)]
struct SynthesizeRequest {
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    speaker_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    speaker_wav: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    style_wav: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ModelsResponse {
    models: Vec<ModelInfo>,
}

#[derive(Debug, Deserialize)]
struct ModelInfo {
    name: String,
    #[serde(default)]
    languages: Vec<String>,
    #[serde(default)]
    speakers: Vec<String>,
    #[serde(default)]
    description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ServerInfo {
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    speakers: Vec<String>,
    #[serde(default)]
    languages: Vec<String>,
}

impl CoquiClient {
    pub fn new(port: u16) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(120))
                .build()
                .expect("Failed to create HTTP client"),
            port,
            server_process: Mutex::new(None),
            is_available: AtomicBool::new(false),
        }
    }

    fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub async fn check_available(&self) -> bool {
        let result = self
            .client
            .get(format!("{}/api/tts", self.base_url()))
            .send()
            .await;

        let available = result.is_ok();
        self.is_available.store(available, Ordering::SeqCst);
        available
    }

    pub fn is_available(&self) -> bool {
        self.is_available.load(Ordering::SeqCst)
    }

    pub async fn start_server(&self, model: Option<&str>) -> Result<()> {
        if self.check_available().await {
            info!("Coqui TTS server already running");
            return Ok(());
        }

        info!(port = self.port, "Starting Coqui TTS server");

        let mut cmd = Command::new("tts-server");
        cmd.arg("--port")
            .arg(self.port.to_string())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        if let Some(m) = model {
            cmd.arg("--model_name").arg(m);
        }

        let child = cmd.spawn().map_err(|e| {
            AppError::BackendUnavailable(format!(
                "Failed to start Coqui TTS server. Is coqui-tts installed? Error: {}",
                e
            ))
        })?;

        {
            let mut guard = self.server_process.lock();
            *guard = Some(child);
        }

        // Wait for server to become available
        for i in 0..30 {
            tokio::time::sleep(Duration::from_millis(500)).await;
            if self.check_available().await {
                info!(attempts = i + 1, "Coqui TTS server is ready");
                return Ok(());
            }
        }

        Err(AppError::BackendUnavailable(
            "Coqui TTS server failed to start within 15 seconds".to_string(),
        ))
    }

    pub fn stop_server(&self) {
        let mut guard = self.server_process.lock();
        if let Some(mut child) = guard.take() {
            info!("Stopping Coqui TTS server");
            let _ = child.kill();
            let _ = child.wait();
        }
        self.is_available.store(false, Ordering::SeqCst);
    }

    pub async fn synthesize(&self, text: &str, settings: &CoquiSettings) -> Result<(Vec<u8>, u32)> {
        if !self.is_available() {
            self.start_server(Some(&settings.model)).await?;
        }

        debug!(text_len = text.len(), model = %settings.model, "Synthesizing with Coqui");

        // Build query parameters for the TTS endpoint
        let mut url = format!("{}/api/tts", self.base_url());
        let mut params = vec![("text", text.to_string())];

        if let Some(ref speaker) = settings.speaker {
            params.push(("speaker_id", speaker.clone()));
        }

        if let Some(ref language) = settings.language {
            params.push(("language_id", language.clone()));
        }

        if let Some(ref speaker_wav) = settings.speaker_wav {
            params.push(("speaker_wav", speaker_wav.clone()));
        }

        // Append query string
        if !params.is_empty() {
            url.push('?');
            url.push_str(
                &params
                    .iter()
                    .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
                    .collect::<Vec<_>>()
                    .join("&"),
            );
        }

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| AppError::Coqui(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::Coqui(format!(
                "Server returned {}: {}",
                status, body
            )));
        }

        let audio_data = response
            .bytes()
            .await
            .map_err(|e| AppError::Coqui(format!("Failed to read response: {}", e)))?;

        // Coqui returns WAV format, typically 22050 Hz
        Ok((audio_data.to_vec(), 22050))
    }

    pub async fn list_voices(&self) -> Result<Vec<Voice>> {
        // Try to get server info if available
        if !self.is_available() {
            // Return a default list of common models
            return Ok(self.default_voice_list());
        }

        match self.fetch_server_info().await {
            Ok(info) => {
                let voice = Voice {
                    id: info.model.clone().unwrap_or_else(|| "default".to_string()),
                    name: info
                        .model
                        .clone()
                        .unwrap_or_else(|| "Current Model".to_string()),
                    language: info.languages.first().cloned().unwrap_or_else(|| "en".to_string()),
                    backend: Backend::Coqui,
                    description: None,
                    sample_rate: Some(22050),
                    speakers: info.speakers,
                };
                Ok(vec![voice])
            }
            Err(e) => {
                warn!(error = %e, "Failed to fetch Coqui server info");
                Ok(self.default_voice_list())
            }
        }
    }

    async fn fetch_server_info(&self) -> Result<ServerInfo> {
        let response = self
            .client
            .get(format!("{}/api/tts", self.base_url()))
            .send()
            .await?;

        if response.status().is_success() {
            // The /api/tts endpoint returns HTML, so we need to parse differently
            // For now, return a default
            Ok(ServerInfo {
                model: None,
                speakers: vec![],
                languages: vec!["en".to_string()],
            })
        } else {
            Err(AppError::Coqui("Failed to fetch server info".to_string()))
        }
    }

    fn default_voice_list(&self) -> Vec<Voice> {
        vec![
            Voice {
                id: "tts_models/en/ljspeech/tacotron2-DDC".to_string(),
                name: "LJSpeech Tacotron2".to_string(),
                language: "English".to_string(),
                backend: Backend::Coqui,
                description: Some("High quality English TTS".to_string()),
                sample_rate: Some(22050),
                speakers: vec![],
            },
            Voice {
                id: "tts_models/en/ljspeech/vits".to_string(),
                name: "LJSpeech VITS".to_string(),
                language: "English".to_string(),
                backend: Backend::Coqui,
                description: Some("Fast VITS model".to_string()),
                sample_rate: Some(22050),
                speakers: vec![],
            },
            Voice {
                id: "tts_models/multilingual/multi-dataset/xtts_v2".to_string(),
                name: "XTTS v2 (Multilingual)".to_string(),
                language: "Multilingual".to_string(),
                backend: Backend::Coqui,
                description: Some(
                    "High quality multilingual TTS with voice cloning".to_string(),
                ),
                sample_rate: Some(24000),
                speakers: vec![],
            },
            Voice {
                id: "tts_models/de/thorsten/vits".to_string(),
                name: "Thorsten VITS".to_string(),
                language: "German".to_string(),
                backend: Backend::Coqui,
                description: Some("German VITS model".to_string()),
                sample_rate: Some(22050),
                speakers: vec![],
            },
        ]
    }
}

impl Drop for CoquiClient {
    fn drop(&mut self) {
        self.stop_server();
    }
}

