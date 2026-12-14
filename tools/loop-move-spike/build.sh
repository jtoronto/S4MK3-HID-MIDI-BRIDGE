#!/bin/bash
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-$(cd "$here/../.." && pwd)/dist/loop-move-spike}"
mkdir -p "$out"
if [[ -e "$out/loop-move-spike" || -e "$out/Deck A LOOP-MOVE Spike.djayMidiMapping" ]]; then
    echo "Refusing to replace existing spike artifacts in $out" >&2
    exit 1
fi
xcrun swiftc -target arm64-apple-macos12.0 -warnings-as-errors -O \
    "$here/Spike.swift" "$here/OSC.swift" "$here/Live.swift" "$here/SelfTest.swift" "$here/main.swift" \
    -o "$out/loop-move-spike"
"$out/loop-move-spike" --mapping "$out/Deck A LOOP-MOVE Spike.djayMidiMapping"
plutil -lint "$out/Deck A LOOP-MOVE Spike.djayMidiMapping"
"$out/loop-move-spike" --self-test
cp -n "$here/PROCEDURE.md" "$out/PROCEDURE.md"
