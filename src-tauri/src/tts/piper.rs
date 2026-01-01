use std::path::{Path, PathBuf};
use std::process::Stdio;

use tempfile::NamedTempFile;
use tokio::process::Command;
use tracing::{debug, info, warn};

use crate::error::{AppError, Result};
use crate::tts::config::{Backend, PiperSettings, Voice};

const SYSTEM_VOICES_DIR: &str = "/usr/share/piper-voices";

pub struct PiperSynthesizer {
    models_dir: PathBuf,
    piper_path: Option<PathBuf>,
}

impl PiperSynthesizer {
    pub fn new(models_dir: PathBuf) -> Self {
        // Try different binary names: piper-tts (Arch), piper (upstream)
        let piper_path = which::which("piper-tts")
            .or_else(|_| which::which("piper"))
            .ok();

        if piper_path.is_none() {
            warn!("Piper CLI not found in PATH. Install with: paru -S piper-tts-git");
        }

        Self {
            models_dir,
            piper_path,
        }
    }

    pub fn models_dir(&self) -> &Path {
        &self.models_dir
    }

    pub fn is_available(&self) -> bool {
        self.piper_path.is_some()
    }

    pub async fn synthesize(&self, text: &str, settings: &PiperSettings) -> Result<Vec<u8>> {
        let piper_path = self.piper_path.as_ref().ok_or_else(|| {
            AppError::BackendUnavailable(
                "Piper CLI not found. Install with: paru -S piper-tts-git".to_string(),
            )
        })?;

        let model_path = if settings.voice_model.is_empty() {
            self.get_default_model()?
        } else {
            PathBuf::from(&settings.voice_model)
        };

        if !model_path.exists() {
            return Err(AppError::ModelNotFound(format!(
                "Model not found: {}",
                model_path.display()
            )));
        }

        // Create temp file for output
        let output_file = NamedTempFile::with_suffix(".wav")
            .map_err(|e| AppError::Io(e))?;
        let output_path = output_file.path().to_path_buf();

        debug!(
            model = ?model_path,
            text_len = text.len(),
            speaker = settings.speaker_id,
            length_scale = settings.length_scale,
            "Synthesizing with Piper CLI"
        );

        // Build piper command
        let mut cmd = Command::new(piper_path);
        cmd.arg("--model")
            .arg(&model_path)
            .arg("--output_file")
            .arg(&output_path)
            .arg("--length_scale")
            .arg(settings.length_scale.to_string())
            .arg("--noise_scale")
            .arg(settings.noise_scale.to_string())
            .arg("--noise_w")
            .arg(settings.noise_w.to_string())
            .arg("--sentence_silence")
            .arg(settings.sentence_silence.to_string());

        // Add speaker ID if multi-speaker model
        if settings.speaker_id > 0 {
            cmd.arg("--speaker").arg(settings.speaker_id.to_string());
        }

        // Pipe text to stdin
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| {
            AppError::Piper(format!("Failed to spawn piper process: {}", e))
        })?;

        // Write text to stdin
        if let Some(mut stdin) = child.stdin.take() {
            use tokio::io::AsyncWriteExt;
            stdin.write_all(text.as_bytes()).await.map_err(|e| {
                AppError::Piper(format!("Failed to write to piper stdin: {}", e))
            })?;
        }

        let output = child.wait_with_output().await.map_err(|e| {
            AppError::Piper(format!("Failed to wait for piper: {}", e))
        })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(AppError::Piper(format!(
                "Piper exited with error: {}",
                stderr
            )));
        }

        // Read the output WAV file
        let wav_data = tokio::fs::read(&output_path).await.map_err(|e| {
            AppError::Piper(format!("Failed to read output file: {}", e))
        })?;

        info!(
            size = wav_data.len(),
            "Piper synthesis complete"
        );

        Ok(wav_data)
    }

    fn get_default_model(&self) -> Result<PathBuf> {
        let voices = self.list_voices_sync()?;
        voices
            .first()
            .map(|v| PathBuf::from(&v.id))
            .ok_or_else(|| AppError::ModelNotFound("No Piper models found".to_string()))
    }

    pub fn list_voices_sync(&self) -> Result<Vec<Voice>> {
        let mut voices = Vec::new();

        // Scan local models directory
        if self.models_dir.exists() {
            self.scan_directory_for_voices(&self.models_dir, &mut voices)?;
        }

        // Scan system voices directory (recursive)
        let system_dir = PathBuf::from(SYSTEM_VOICES_DIR);
        if system_dir.exists() {
            self.scan_directory_recursive(&system_dir, &mut voices)?;
        }

        voices.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(voices)
    }

    fn scan_directory_for_voices(&self, dir: &Path, voices: &mut Vec<Voice>) -> Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map(|e| e == "onnx").unwrap_or(false) {
                let config_path = path.with_extension("onnx.json");
                if config_path.exists() {
                    if let Ok(voice) = self.parse_voice_from_model(&path, &config_path) {
                        voices.push(voice);
                    }
                }
            }
        }
        Ok(())
    }

    fn scan_directory_recursive(&self, dir: &Path, voices: &mut Vec<Voice>) -> Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                // Recurse into subdirectories
                let _ = self.scan_directory_recursive(&path, voices);
            } else if path.extension().map(|e| e == "onnx").unwrap_or(false) {
                let config_path = path.with_extension("onnx.json");
                if config_path.exists() {
                    if let Ok(voice) = self.parse_voice_from_model(&path, &config_path) {
                        voices.push(voice);
                    }
                }
            }
        }
        Ok(())
    }

    pub async fn list_voices(&self) -> Result<Vec<Voice>> {
        // Run synchronously in blocking task
        let models_dir = self.models_dir.clone();
        tokio::task::spawn_blocking(move || {
            let synth = PiperSynthesizer::new(models_dir);
            synth.list_voices_sync()
        })
        .await
        .map_err(|e| AppError::Piper(format!("Task join error: {}", e)))?
    }

    fn parse_voice_from_model(&self, model_path: &Path, config_path: &Path) -> Result<Voice> {
        let config_json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(config_path)?)?;

        let filename = model_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown");

        // Try to extract quality from path (e.g., /medium/ or /high/)
        let quality = model_path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .filter(|q| ["low", "medium", "high", "x_low"].contains(q))
            .map(|q| match q {
                "x_low" => "X-Low",
                "low" => "Low",
                "medium" => "Medium",
                "high" => "High",
                _ => q,
            });

        // Create a nice display name
        let name = if let Some(q) = quality {
            format!("{} ({})", filename, q)
        } else {
            filename.to_string()
        };

        let language = config_json["language"]["name_english"]
            .as_str()
            .unwrap_or("Unknown")
            .to_string();

        let sample_rate = config_json["audio"]["sample_rate"].as_u64().map(|r| r as u32);

        let num_speakers = config_json["num_speakers"].as_u64().unwrap_or(1) as u32;
        let speakers: Vec<String> = if num_speakers > 1 {
            (0..num_speakers).map(|i| format!("Speaker {}", i)).collect()
        } else {
            vec![]
        };

        let description = config_json["dataset"].as_str().map(|s| s.to_string());

        Ok(Voice {
            id: model_path.to_string_lossy().to_string(),
            name,
            language,
            backend: Backend::Piper,
            description,
            sample_rate,
            speakers,
        })
    }
}
