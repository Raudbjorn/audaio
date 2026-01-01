use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    #[default]
    Piper,
    Coqui,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    #[default]
    Wav,
    Mp3,
    Ogg,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PiperSettings {
    /// Path to the voice model (.onnx file)
    pub voice_model: String,
    /// Speaker ID for multi-speaker models (0-N)
    #[serde(default)]
    pub speaker_id: u32,
    /// Speech rate: 1.0 = normal, higher = slower
    #[serde(default = "default_length_scale")]
    pub length_scale: f32,
    /// Phoneme variability (0.0 - 1.0)
    #[serde(default = "default_noise_scale")]
    pub noise_scale: f32,
    /// Phoneme width variability (0.0 - 1.0)
    #[serde(default = "default_noise_w")]
    pub noise_w: f32,
    /// Pause between sentences in seconds (0.0 - 2.0)
    #[serde(default = "default_sentence_silence")]
    pub sentence_silence: f32,
}

fn default_length_scale() -> f32 {
    1.0
}
fn default_noise_scale() -> f32 {
    0.667
}
fn default_noise_w() -> f32 {
    0.8
}
fn default_sentence_silence() -> f32 {
    0.2
}

impl Default for PiperSettings {
    fn default() -> Self {
        Self {
            voice_model: String::new(),
            speaker_id: 0,
            length_scale: default_length_scale(),
            noise_scale: default_noise_scale(),
            noise_w: default_noise_w(),
            sentence_silence: default_sentence_silence(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoquiSettings {
    /// Model name (e.g., "tts_models/en/ljspeech/tacotron2-DDC")
    pub model: String,
    /// Speaker name for multi-speaker models
    #[serde(default)]
    pub speaker: Option<String>,
    /// Language code for multilingual models
    #[serde(default)]
    pub language: Option<String>,
    /// Speech speed factor (0.5 - 2.0)
    #[serde(default = "default_speed")]
    pub speed: f32,
    /// Split text into sentences for processing
    #[serde(default = "default_true")]
    pub split_sentences: bool,
    /// Path to reference audio for voice cloning
    #[serde(default)]
    pub speaker_wav: Option<String>,
    /// Generation temperature for XTTS (0.0 - 1.0)
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    /// Top-k sampling for XTTS (1 - 100)
    #[serde(default = "default_top_k")]
    pub top_k: u32,
    /// Top-p/nucleus sampling for XTTS (0.0 - 1.0)
    #[serde(default = "default_top_p")]
    pub top_p: f32,
    /// Repetition penalty for XTTS (1.0 - 2.0)
    #[serde(default = "default_repetition_penalty")]
    pub repetition_penalty: f32,
    /// Length penalty for XTTS (0.5 - 2.0)
    #[serde(default = "default_length_penalty")]
    pub length_penalty: f32,
}

fn default_speed() -> f32 {
    1.0
}
fn default_true() -> bool {
    true
}
fn default_temperature() -> f32 {
    0.65
}
fn default_top_k() -> u32 {
    50
}
fn default_top_p() -> f32 {
    0.85
}
fn default_repetition_penalty() -> f32 {
    2.0
}
fn default_length_penalty() -> f32 {
    1.0
}

impl Default for CoquiSettings {
    fn default() -> Self {
        Self {
            model: "tts_models/en/ljspeech/tacotron2-DDC".to_string(),
            speaker: None,
            language: None,
            speed: default_speed(),
            split_sentences: default_true(),
            speaker_wav: None,
            temperature: default_temperature(),
            top_k: default_top_k(),
            top_p: default_top_p(),
            repetition_penalty: default_repetition_penalty(),
            length_penalty: default_length_penalty(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// Active TTS backend
    #[serde(default)]
    pub backend: Backend,
    /// Output audio format
    #[serde(default)]
    pub output_format: OutputFormat,
    /// Auto-play audio after synthesis
    #[serde(default = "default_true")]
    pub auto_play: bool,
    /// Save synthesis history
    #[serde(default)]
    pub save_history: bool,
    /// Directory for downloaded/additional models
    #[serde(default)]
    pub models_dir: Option<String>,
    /// Port for Coqui TTS server
    #[serde(default = "default_coqui_port")]
    pub coqui_server_port: u16,
    /// Piper-specific settings
    #[serde(default)]
    pub piper: PiperSettings,
    /// Coqui-specific settings
    #[serde(default)]
    pub coqui: CoquiSettings,
}

fn default_coqui_port() -> u16 {
    5002
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            backend: Backend::default(),
            output_format: OutputFormat::default(),
            auto_play: true,
            save_history: false,
            models_dir: None,
            coqui_server_port: default_coqui_port(),
            piper: PiperSettings::default(),
            coqui: CoquiSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voice {
    pub id: String,
    pub name: String,
    pub language: String,
    pub backend: Backend,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub sample_rate: Option<u32>,
    #[serde(default)]
    pub speakers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynthesisRequest {
    pub text: String,
    #[serde(default)]
    pub backend: Backend,
    #[serde(default)]
    pub piper: Option<PiperSettings>,
    #[serde(default)]
    pub coqui: Option<CoquiSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynthesisResult {
    /// Base64-encoded audio data
    pub audio_data: String,
    /// Audio format (wav, mp3, ogg)
    pub format: String,
    /// Sample rate in Hz
    pub sample_rate: u32,
    /// Duration in seconds
    pub duration_secs: f32,
}
