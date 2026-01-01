pub mod config;
pub mod coqui;
pub mod piper;

use std::path::PathBuf;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use once_cell::sync::OnceCell;
use tracing::info;

use crate::error::{AppError, Result};
use config::{Backend, SynthesisRequest, SynthesisResult, Voice};
use coqui::CoquiClient;
use piper::PiperSynthesizer;

static ENGINE: OnceCell<TtsEngine> = OnceCell::new();

pub struct TtsEngine {
    piper: PiperSynthesizer,
    coqui: CoquiClient,
}

impl TtsEngine {
    pub fn new(models_dir: PathBuf, coqui_port: u16) -> Self {
        Self {
            piper: PiperSynthesizer::new(models_dir),
            coqui: CoquiClient::new(coqui_port),
        }
    }

    pub fn piper(&self) -> &PiperSynthesizer {
        &self.piper
    }

    pub fn coqui(&self) -> &CoquiClient {
        &self.coqui
    }

    pub async fn synthesize(&self, request: SynthesisRequest) -> Result<SynthesisResult> {
        match request.backend {
            Backend::Piper => {
                let settings = request.piper.unwrap_or_default();
                let wav_data = self.piper.synthesize(&request.text, &settings).await?;

                // Parse WAV header to get sample rate and calculate duration
                let (sample_rate, duration_secs) = parse_wav_info(&wav_data)?;

                Ok(SynthesisResult {
                    audio_data: BASE64.encode(&wav_data),
                    format: "wav".to_string(),
                    sample_rate,
                    duration_secs,
                })
            }
            Backend::Coqui => {
                let settings = request.coqui.unwrap_or_default();
                let (wav_data, sample_rate) = self.coqui.synthesize(&request.text, &settings).await?;

                // Estimate duration from file size (16-bit mono samples)
                let data_size = wav_data.len().saturating_sub(44);
                let duration_secs = data_size as f32 / (sample_rate as f32 * 2.0);

                Ok(SynthesisResult {
                    audio_data: BASE64.encode(&wav_data),
                    format: "wav".to_string(),
                    sample_rate,
                    duration_secs: duration_secs.max(0.0),
                })
            }
        }
    }

    pub async fn list_voices(&self, backend: Option<Backend>) -> Result<Vec<Voice>> {
        let mut voices = Vec::new();

        match backend {
            Some(Backend::Piper) => {
                voices.extend(self.piper.list_voices().await?);
            }
            Some(Backend::Coqui) => {
                voices.extend(self.coqui.list_voices().await?);
            }
            None => {
                voices.extend(self.piper.list_voices().await?);
                voices.extend(self.coqui.list_voices().await?);
            }
        }

        Ok(voices)
    }
}

fn parse_wav_info(wav_data: &[u8]) -> Result<(u32, f32)> {
    if wav_data.len() < 44 {
        return Err(AppError::AudioEncoding("WAV data too short".to_string()));
    }

    // Parse sample rate from WAV header (bytes 24-27)
    let sample_rate = u32::from_le_bytes([
        wav_data[24],
        wav_data[25],
        wav_data[26],
        wav_data[27],
    ]);

    // Parse bits per sample (bytes 34-35)
    let bits_per_sample = u16::from_le_bytes([wav_data[34], wav_data[35]]);

    // Parse number of channels (bytes 22-23)
    let channels = u16::from_le_bytes([wav_data[22], wav_data[23]]);

    // Calculate duration
    let data_size = wav_data.len().saturating_sub(44);
    let bytes_per_sample = (bits_per_sample / 8) as usize * channels as usize;
    let num_samples = if bytes_per_sample > 0 {
        data_size / bytes_per_sample
    } else {
        0
    };
    let duration_secs = num_samples as f32 / sample_rate as f32;

    Ok((sample_rate, duration_secs))
}

pub fn init_engine(models_dir: PathBuf, coqui_port: u16) {
    ENGINE.get_or_init(|| {
        info!(?models_dir, coqui_port, "Initializing TTS engine");
        TtsEngine::new(models_dir, coqui_port)
    });
}

pub fn engine() -> &'static TtsEngine {
    ENGINE.get().expect("TTS engine not initialized")
}
