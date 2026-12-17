#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export MACOSX_DEPLOYMENT_TARGET=14.0
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt --check
cargo test --offline
cargo build --offline --release
build="$(mktemp -d "${TMPDIR:-/tmp}/vesuvio-stage.XXXXXXXX")"
bundle="$build/Vesuvio.app"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
cp App/Resources/Vesuvio.icns App/Resources/MenuVolcano*.png "$bundle/Contents/Resources/"
cp App/Info.plist "$bundle/Contents/Info.plist"
swiftc -swift-version 5 -O -import-objc-header App/Core.h App/Vesuvio.swift \
    -framework AppKit -framework Carbon -framework ImageIO -framework UniformTypeIdentifiers \
    target/release/libvesuvio_core.a -o "$bundle/Contents/MacOS/Vesuvio"
plutil -lint "$bundle/Contents/Info.plist"
codesign --force --sign - "$bundle"
codesign --verify --strict "$bundle"
printf '%s\n' "$bundle"
