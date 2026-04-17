#!/usr/bin/env bash
set -euo pipefail

echo "Installing git pre-commit hook..."
cat > .git/hooks/pre-commit <<'HOOKEOF'
#!/usr/bin/env bash
set -e
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 scripts/verify-docs.py
HOOKEOF
chmod +x .git/hooks/pre-commit
echo "Pre-commit hook installed."

echo "Verifying FFmpeg..."
if ! command -v ffmpeg &> /dev/null; then
    echo "ERROR: FFmpeg not found. Install via 'brew install ffmpeg' or 'apt install ffmpeg'."
    exit 1
fi
FFMPEG_VERSION=$(ffmpeg -version | head -1 | sed -E 's/.*version ([0-9.]+).*/\1/')
echo "FFmpeg $FFMPEG_VERSION found."

echo "Ready. Run: cargo build --workspace"
