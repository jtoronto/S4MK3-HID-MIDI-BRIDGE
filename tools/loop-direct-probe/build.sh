#!/bin/bash
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-$(cd "$here/../.." && pwd)/dist/loop-direct-probe}"
if [[ -e "$out" ]]; then
    echo "Refusing to replace existing output: $out" >&2
    exit 1
fi
mkdir -p "$out"
xcrun swiftc -target arm64-apple-macos12.0 -warnings-as-errors -O \
    "$here/main.swift" -o "$out/loop-direct-probe"
"$out/loop-direct-probe" --mapping "$out/Direct Loop Skip Probe.djayMidiMapping"
plutil -lint "$out/Direct Loop Skip Probe.djayMidiMapping"
"$out/loop-direct-probe" --self-test
cp "$here/PROCEDURE.md" "$out/PROCEDURE.md"
