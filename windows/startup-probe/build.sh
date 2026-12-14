#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
: "${TOOLCHAIN:?Set TOOLCHAIN to the extracted LLVM-MinGW directory}"
: "${S4_BRIDGE_WINEPREFIX:?Set a disposable initialized Wine prefix}"
export DOTNET="${DOTNET:-$(command -v dotnet)}"
out="${1:?Supply a new absolute path ending in .zip}"
[[ "$out" == /*.zip && ! -e "$out" ]] || { echo "Expected a new absolute ZIP path" >&2; exit 1; }
work="$(mktemp -d "${TMPDIR:-/tmp}/startup-probe.XXXXXXXX")"
trap 'rm -rf "$work"' EXIT
package="$work/S4-Startup-Probe"
mkdir "$work/libs"
ln -s "$TOOLCHAIN/lib/clang/23/lib/windows/libclang_rt.builtins-x86_64.a" "$work/libs/libgcc.a"
ln -s "$TOOLCHAIN/x86_64-w64-mingw32/lib/libunwind.a" "$work/libs/libgcc_eh.a"
export PATH="$TOOLCHAIN/bin:$PATH"
export CC_x86_64_pc_windows_gnu="$TOOLCHAIN/bin/x86_64-w64-mingw32-clang"
export AR_x86_64_pc_windows_gnu="$TOOLCHAIN/bin/llvm-ar"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$CC_x86_64_pc_windows_gnu"
export CARGO_TARGET_DIR="$work/target" CARGO_PROFILE_RELEASE_LTO=fat
cargo rustc --release --locked --offline --bin s4mk3-hid-midi-bridge \
    --target x86_64-pc-windows-gnu -- --cfg s4_startup_probe -L "native=$work/libs"
receiver="$work/target/x86_64-pc-windows-gnu/release/s4mk3-hid-midi-bridge.exe"
llvm-objdump -p "$receiver" > "$work/imports"
grep -q midiInOpen "$work/imports"
if grep -Ei 'midiOut(Open|ShortMsg|LongMsg)|hid\.dll|winusb\.dll' "$work/imports"; then
    echo "Unexpected device output or HID import" >&2
    exit 1
fi

cache="${NUGET_PACKAGES:-$HOME/.nuget/packages}"
export WINEPREFIX="$S4_BRIDGE_WINEPREFIX"
export CSWINRT_PACKAGE="$cache/microsoft.windows.cswinrt/2.2.0"
export CSWINRT_METADATA="$cache/microsoft.windows.sdk.net.ref/10.0.26100.57/winmd"
export MIDI_API_PACKAGE="$cache/windows.devices.midi2/0.99.92-preview.11"
export CSWINRT_GENERATED="$work/cswinrt/"
project=windows/startup-probe/StartupProbe.csproj
args=("-p:ArtifactsPath=$work/host" "-p:UseSharedCompilation=false" "-p:SelfContained=true")
"$DOTNET" restore "$project" --locked-mode --source "$cache" "${args[@]}" --tl:off
"$DOTNET" publish "$project" --no-restore -c Release "${args[@]}" --tl:off \
    "-p:CsWinRTExe=$PWD/windows/midi-probe/cswinrt-wine.sh" \
    "-p:CsWinRTWindowsMetadata=$CSWINRT_METADATA" "-p:CsWinRTGeneratedFilesDir=$CSWINRT_GENERATED" \
    "-p:IIDOptimizerInterimDir=$work/iid/" "-p:S4ProbeDotnet=$DOTNET" -o "$package"
rm -f "$package"/*.pdb
cp "$receiver" "$package/StartupReceiver.exe"
cp docs/windows/runbooks/midi-startup-probe.md "$package/READ-ME.md"
cp LICENSE "$package/Bridge-LICENSE.txt"
cp "$cache/microsoft.netcore.app.runtime.win-x64/10.0.14/"{LICENSE,THIRD-PARTY-NOTICES}.TXT "$package/"
for file in StartupProbe.exe StartupProbe.dll coreclr.dll Windows.Devices.Midi2.{dll,winmd,pri} \
    Microsoft-MIDI-LICENSE.txt CsWinRT-{LICENSE,NOTICE}.txt; do
    test -s "$package/$file" || { echo "Missing $file" >&2; exit 1; }
done
mkdir -p "$(dirname "$out")"
cd "$work"
zip -qrX "$work/archive.zip" S4-Startup-Probe
unzip -tq "$work/archive.zip"
mv "$work/archive.zip" "$out"
shasum -a 256 "$out"
