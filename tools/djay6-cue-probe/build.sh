#!/bin/bash
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
out="$(cd "$here/../.." && pwd)/dist/djay6-cue-probe"
if [[ -e "$out" ]]; then
    echo "Refusing to replace existing output: $out" >&2
    exit 1
fi
mkdir -p "$out"
xcrun swiftc -target arm64-apple-macos12.0 -warnings-as-errors -O \
    "$here/main.swift" "$here/Transport.swift" -o "$out/djay6-cue-probe"
"$out/djay6-cue-probe" --mapping "$out/Djay 6 Cue Probe.djayMidiMapping"
plutil -lint "$out/Djay 6 Cue Probe.djayMidiMapping"
"$out/djay6-cue-probe" --self-test
cp "$here/PROCEDURE.md" "$out/PROCEDURE.md"
