#!/usr/bin/env bash
set -euo pipefail

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

info() { echo -e "${BLUE}[INFO]${NC} $1"; }
success() { echo -e "${GREEN}[OK]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
error() { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

echo -e "${BLUE}"
echo "╔═══════════════════════════════════════╗"
echo "║       Audaio Setup Script             ║"
echo "║   Text-to-Speech Desktop App          ║"
echo "╚═══════════════════════════════════════╝"
echo -e "${NC}"

# Check if running on Arch Linux
if [[ ! -f /etc/arch-release ]]; then
    warn "This script is designed for Arch Linux."
    warn "For other distros, please install dependencies manually."
    echo "See README.md for instructions."
    exit 1
fi

# Check for AUR helper
if command -v paru &>/dev/null; then
    AUR_HELPER="paru"
elif command -v yay &>/dev/null; then
    AUR_HELPER="yay"
else
    error "No AUR helper found. Please install paru or yay first."
fi

info "Using AUR helper: $AUR_HELPER"

# Install system dependencies
info "Installing system dependencies..."
sudo pacman -S --needed --noconfirm \
    base-devel \
    webkit2gtk-4.1 \
    libayatana-appindicator \
    nodejs \
    npm \
    rust \
    || error "Failed to install system dependencies"
success "System dependencies installed"

# Install Piper TTS
info "Installing Piper TTS..."
$AUR_HELPER -S --needed --noconfirm piper-tts-git || warn "Failed to install piper-tts-git"

# Check if piper-tts is available
if command -v piper-tts &>/dev/null; then
    success "Piper TTS installed"
else
    warn "Piper TTS not found in PATH"
fi

# Ask about voice packages
echo ""
info "Would you like to install some voice packages?"
echo "  1) English US (lessac, ryan, amy) - ~200MB"
echo "  2) English GB (alba, cori) - ~130MB"
echo "  3) Both English US and GB - ~330MB"
echo "  4) Skip voice installation"
echo ""
read -rp "Select option [1-4]: " voice_choice

case $voice_choice in
    1)
        info "Installing English US voices..."
        $AUR_HELPER -S --needed --noconfirm \
            piper-voices-en-us-lessac \
            piper-voices-en-us-ryan \
            piper-voices-en-us-amy \
            || warn "Some voice packages failed to install"
        ;;
    2)
        info "Installing English GB voices..."
        $AUR_HELPER -S --needed --noconfirm \
            piper-voices-en-gb-alba \
            piper-voices-en-gb-cori \
            || warn "Some voice packages failed to install"
        ;;
    3)
        info "Installing English US and GB voices..."
        $AUR_HELPER -S --needed --noconfirm \
            piper-voices-en-us-lessac \
            piper-voices-en-us-ryan \
            piper-voices-en-us-amy \
            piper-voices-en-gb-alba \
            piper-voices-en-gb-cori \
            || warn "Some voice packages failed to install"
        ;;
    *)
        info "Skipping voice installation"
        ;;
esac

# Install npm dependencies
info "Installing npm dependencies..."
npm install || error "Failed to install npm dependencies"
success "npm dependencies installed"

# Ask about Coqui TTS
echo ""
read -rp "Install Coqui TTS for high-quality synthesis? (requires Python) [y/N]: " install_coqui
if [[ $install_coqui =~ ^[Yy]$ ]]; then
    info "Installing Coqui TTS..."
    pip install --user coqui-tts || warn "Failed to install Coqui TTS"
    success "Coqui TTS installed"
fi

# Create models directory
mkdir -p ~/.local/share/audaio/models

echo ""
echo -e "${GREEN}╔═══════════════════════════════════════╗${NC}"
echo -e "${GREEN}║         Setup Complete!               ║${NC}"
echo -e "${GREEN}╚═══════════════════════════════════════╝${NC}"
echo ""
echo "To run Audaio:"
echo "  npm run tauri dev     # Development mode"
echo "  npm run tauri build   # Build for production"
echo ""
echo "Installed voices can be found at:"
echo "  /usr/share/piper-voices/"
echo ""

# Ask if user wants to run the app
read -rp "Start Audaio now? [Y/n]: " start_app
if [[ ! $start_app =~ ^[Nn]$ ]]; then
    npm run tauri dev
fi
