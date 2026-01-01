# Audaio

A desktop text-to-speech application built with Tauri 2.0 and SvelteKit, supporting both **Piper TTS** (fast, local) and **Coqui TTS** (high quality, voice cloning).

## Features

- **Dual TTS Backends**: Switch between Piper (fast) and Coqui (quality)
- **System Voice Detection**: Automatically finds installed Piper voice packages
- **Full Parameter Control**: All synthesis parameters exposed in the UI
- **Audio Playback & Download**: Built-in player with download support
- **Cross-platform**: Linux, macOS, Windows (via Tauri)

### Piper Settings
| Parameter | Range | Description |
|-----------|-------|-------------|
| Length Scale | 0.5-2.0 | Speech speed (1.0 = normal, higher = slower) |
| Noise Scale | 0.0-1.0 | Phoneme variability |
| Noise W | 0.0-1.0 | Phoneme width variability |
| Sentence Silence | 0.0-2.0s | Pause between sentences |
| Speaker ID | 0-N | For multi-speaker models |

### Coqui Settings
| Parameter | Range | Description |
|-----------|-------|-------------|
| Speed | 0.5-2.0 | Speech speed factor |
| Temperature | 0.0-1.0 | Generation randomness (XTTS) |
| Top-K | 1-100 | Top-k sampling |
| Top-P | 0.0-1.0 | Nucleus sampling |
| Repetition Penalty | 1.0-3.0 | Prevent repetition |
| Split Sentences | bool | Process sentences individually |

## Quick Start (Arch Linux)

```bash
git clone https://github.com/Raudbjorn/audaio.git
cd audaio
./setup.sh
```

## Requirements

### Arch Linux

```bash
# Build dependencies
sudo pacman -S --needed base-devel webkit2gtk-4.1 libayatana-appindicator nodejs npm rust

# Piper TTS (required for Piper backend)
paru -S piper-tts-git

# Voice packages (install as many as you want)
paru -S piper-voices-en-us-lessac piper-voices-en-gb-alba

# Coqui TTS (optional, for high-quality synthesis)
pip install coqui-tts
```

### Other Distros

1. Install [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)
2. Install Node.js 18+ and Rust
3. Install Piper TTS from [rhasspy/piper](https://github.com/rhasspy/piper)
4. Download voice models from [Hugging Face](https://huggingface.co/rhasspy/piper-voices)

## Installation

```bash
# Clone the repo
git clone https://github.com/Raudbjorn/audaio.git
cd audaio

# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

## Voice Management

### System Voices (Arch Linux)

Install voice packages from chaotic-aur:

```bash
# List available voices
paru -Ss piper-voices

# Install voices
paru -S piper-voices-en-us-lessac piper-voices-en-gb-alba piper-voices-pt-br
```

Voices are installed to `/usr/share/piper-voices/` and automatically detected.

### Bundled Voices

To bundle voices with the application:

```bash
# Copy voices to resources directory
cp /usr/share/piper-voices/en/en_US/lessac/medium/*.onnx* src-tauri/resources/models/

# Build with bundled voices
npm run tauri build
```

### Manual Voice Download

Download from [rhasspy/piper-voices](https://huggingface.co/rhasspy/piper-voices):

```bash
mkdir -p ~/.local/share/audaio/models/
cd ~/.local/share/audaio/models/

# Download a voice (need both .onnx and .onnx.json)
curl -LO "https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/lessac/medium/en_US-lessac-medium.onnx"
curl -LO "https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/lessac/medium/en_US-lessac-medium.onnx.json"
```

## Project Structure

```
audaio/
├── src/                    # SvelteKit frontend
│   ├── lib/
│   │   ├── api.ts         # Tauri API wrappers
│   │   └── types.ts       # TypeScript types
│   └── routes/
│       └── +page.svelte   # Main UI
├── src-tauri/
│   ├── src/
│   │   ├── lib.rs         # Tauri app entry
│   │   ├── commands/      # Tauri commands
│   │   ├── tts/
│   │   │   ├── piper.rs   # Piper backend (CLI)
│   │   │   ├── coqui.rs   # Coqui backend (HTTP)
│   │   │   └── config.rs  # Settings types
│   │   └── error.rs       # Error handling
│   └── resources/
│       └── models/        # Bundled voice models
├── setup.sh               # Setup script
└── package.json
```

## Configuration

Settings are stored in `~/.config/audaio/settings.json`.

## Building

```bash
# Development
npm run tauri dev

# Production build
npm run tauri build

# Output locations:
# - Binary: src-tauri/target/release/audaio
# - DEB: src-tauri/target/release/bundle/deb/
# - RPM: src-tauri/target/release/bundle/rpm/
```

## License

MIT

## Credits

- [Piper TTS](https://github.com/rhasspy/piper) - Fast local neural TTS
- [Coqui TTS](https://github.com/coqui-ai/TTS) - High-quality TTS with voice cloning
- [Tauri](https://tauri.app) - Desktop app framework
- [SvelteKit](https://kit.svelte.dev) - Frontend framework
