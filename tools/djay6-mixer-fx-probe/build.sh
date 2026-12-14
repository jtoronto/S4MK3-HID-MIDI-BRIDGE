#!/bin/bash
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-$(cd "$here/../.." && pwd)/dist/djay6-mixer-fx-probe}"
if [[ -e "$out" ]]; then
    echo "Refusing to replace existing output: $out" >&2
    exit 1
fi
mkdir -p "$out"
xcrun swiftc -target arm64-apple-macos12.0 -warnings-as-errors -O \
    "$here/main.swift" -o "$out/djay6-mixer-fx-probe"
"$out/djay6-mixer-fx-probe" --mapping "$out/Mixer FX Probe.djayMidiMapping"
plutil -lint "$out/Mixer FX Probe.djayMidiMapping"
"$out/djay6-mixer-fx-probe" --self-test
cp "$here/PROCEDURE.md" "$out/PROCEDURE.md"
