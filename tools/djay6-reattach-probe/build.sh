#!/bin/bash
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-$(cd "$here/../.." && pwd)/dist/djay6-reattach-probe}"
if [[ -e "$out" ]]; then
    echo "Refusing to replace existing output: $out" >&2
    exit 1
fi
mkdir -p "$out"
xcrun swiftc -target arm64-apple-macos12.0 -warnings-as-errors -O \
    "$here/main.swift" -o "$out/djay6-reattach-probe"
"$out/djay6-reattach-probe" --mapping a "$out/S4AttachA.djayMidiMapping"
"$out/djay6-reattach-probe" --mapping b "$out/S4AttachB.djayMidiMapping"
plutil -lint "$out/S4AttachA.djayMidiMapping" "$out/S4AttachB.djayMidiMapping"
"$out/djay6-reattach-probe" --self-test
cp "$here/PROCEDURE.md" "$out/PROCEDURE.md"
