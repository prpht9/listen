#!/bin/bash
set -e

INSTALL_DIR="$HOME/.local/bin"

echo "Installing listen..."

mkdir -p "$INSTALL_DIR"

if ! command -v cargo &> /dev/null; then
    echo "Error: Rust/Cargo is required but not installed."
    echo "Install it from: https://rustup.rs/"
    exit 1
fi

echo "Building release binary..."
cargo build --release

cp target/release/listen "$INSTALL_DIR/listen"
chmod +x "$INSTALL_DIR/listen"

if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    echo ""
    echo "Add this to your ~/.zshrc or ~/.bashrc:"
    echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
    echo ""
fi

echo "✓ Installed successfully!"
echo ""
echo "Usage:"
echo "  listen           # record and transcribe (english)"
echo "  listen -l es     # spanish"
echo "  listen -m medium # better model"
echo ""
echo "Press ENTER to stop recording"
