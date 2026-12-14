# Standalone macOS app

The app bundle packages the native status-bar app, the release bridge, its
default LED, jog mapping, and hardware tension configurations, and separate
MIDI mappings for djay 5 and 6. It targets Apple Silicon (arm64) and macOS 12.0 or later.
Builds also retain the embedded screen font's OFL notice as
`Contents/Resources/S4ScreenSans-LICENSE.txt`.
Build it on an Apple Silicon Mac with Xcode
Command Line Tools, the Rust toolchain, and the locked Cargo dependencies
available:

```sh
bash macos/build-app.sh
```

The results are `dist/S4 MK3 Bridge.app`, the transfer archive
`dist/S4 MK3 Bridge-arm64.zip`, and the versioned release disk image
`dist/S4 MK3 Bridge-0.6.0-beta.1-arm64.dmg`. The script compiles
`macos/S4BridgeApp.swift` against the installed Apple macOS SDK, builds
`s4mk3-hid-midi-bridge` with `cargo build --locked --release`, copies
`examples/led-config.json`, `examples/jog-config.json`, and
`examples/tension-config.json` into the app resources as `default-led-config.json`,
`default-jog-config.json`, and `default-tension-config.json`, and creates
`S4 MK3 Bridge.djayMidiMapping` by running that same release bridge with
`--generate-mapping`. It adds `--djay6-assignable` to generate the second
mapping. Cargo identifies this release as `0.6.0-beta.1`;
the bundle uses numeric version `0.6.0`, build `10`, and records the complete
release in `S4BridgeReleaseVersion`. The script checks alignment with Cargo.
It generates `AppIcon.icns` from `macos/Assets/AppIcon.png` and includes an
Applications shortcut in the compressed read-only DMG.
If the app output already exists, move it aside before building again.

The bridge and then the app bundle receive ad-hoc signatures for local transfer
and launch. This is not Developer ID signing or notarization. Gatekeeper may
require the recipient to approve opening the transferred app; distribution to
unfamiliar Macs requires a separately provisioned Developer ID signing and
notarization process.

No package manager or project-specific runtime dependency needs to be installed
on the target laptop. The bundled bridge's linked libraries are checked during
the build; the script stops if it finds an absolute dependency outside
`/System/Library` or `/usr/lib`, instead of silently shipping a machine-local
library reference.

## Use on the DJ laptop

The maintained [user guide](../docs/user-guide.md) explains setup, everyday
workflows, mapping choices and recovery. This page also covers developer builds.

Download the DMG from GitHub Releases, open it, and drag the app to the
Applications shortcut. Eject the disk image and launch the installed app.
The ZIP is an alternative: unzip it and move the app to Applications.
The app lives in the menu bar and does not require Rust, Cargo, or this repository.
Its first launch opens Settings; closing that window leaves the menu-bar app
running.

1. Connect the S4 and its power adapter. Use **Check controller** if needed.
2. In **Settings → Bridge**, choose the [profile for your djay version](../docs/user-guide.md#choose-your-djay-profile)
   and click **Start bridge**. New installations default to djay 6.
   Existing installations keep the saved profile.
3. Use **Install Djay mapping…**, save under a new filename, and accept djay’s import.
4. For djay 6, select **Traktor Kontrol S4 MK3 Bridge 0.6.0-beta.1** under
   **Traktor Kontrol S4 MK3 Bridge (djay 6)**. For djay 5, select
   **S4 MK3 Bridge** under **S4 MK3 MIDI Full**.
   Djay may append a number to the imported configuration name on repeated imports.
   If only a blank S4 MK3 configuration appears, restart Djay with the bridge
   already running. Do not run a separate CLI bridge at the same time.
5. Keep audio routed directly through the S4 in Djay.

### S4 screens

**Choosing a mode:** Stop the bridge before changing modes.
Choose **Direct HID** to keep the bridge's motor tuning and optional S4 screens.
Choose **NI Bridge** to let the Native Instruments hardware service run both
platters and both screens. In that mode, leave the NI service running; the
Direct HID screen toggle and driver handover instructions do not apply.
The **Jog** tab shows one NI tension setting for both wheels (0–255, default
107). Changing it does not change the motor tuning used by Direct HID.
Both modes offer Vinyl at startup, backspin detection, and scratch and pitch
bend mapping. Backspin motor assistance is only available in Direct HID.

The following screen setup instructions are for **Direct HID**.

Version 0.2.0-beta.1 includes a **Screens** settings tab and shared
**Enable S4 screens** menu toggle. Use the normal full-profile **Start bridge**
action; **Save and restart** keeps your selected screen support and saved
LED/tension settings. Minimal MIDI,
HID probe, controller checks and mapping export remain screen-free.

HOTCUE/SAMPLES shows JUMP, active LOOP size, KEY and global RANGE.
STEMS/MUTE shows actual mute/solo feedback; Shift changes the upper row to ONLY.
All pages use a smooth font embedded in the bridge.

Stop any separate prototype bridge before starting this app. Use **Install
Djay mapping...** under a new name and select that build's mapping in Djay;
older mappings can lack numeric, FX or navigation feedback. Preserve custom
mappings. A runtime-only musical-key fix does not require replacing a mapping
that already supplies the current numeric feedback.
Quit Traktor/Mixxx before using the screens. If NIHardwareAgent owns the display,
use the app's handover controls rather than manually quitting it. See the
[ordered screen-driver instructions](../docs/guides/screen-driver-handover.md#start-with-screens).
The app can stop NIHardwareAgent with confirmation or explicit automatic-stop
consent, and restore an agent it stopped. Screen handover force-closes only the
verified background driver: its normal shutdown blanks the S4 panels, while the
guarded forced stop preserves them. Active Traktor, Maschine or Komplete Kontrol
blocks the operation; the app never closes those applications.
Manual **Restart Native Instruments screen driver** works even with screen
support off and no previous app ownership. See the
[ordered handover and recovery guide](../docs/guides/screen-driver-handover.md).
Screen failures turn the running status icon red while MIDI/LEDs/tension continue.
The app's Stop/Quit path also stops screen service.

Screen support is included in 0.2.0-beta.1 and newer.
Build into a separate folder with `S4_BRIDGE_OUTPUT_DIR=/absolute/output/path`
when invoking `macos/build-app.sh`.

### Updated encoder layout

Use a build containing the encoder increment and reinstall its generated
mapping through **Install Djay mapping...**, saving under a new filename.
Keep custom mappings under their existing names, then select the new mapping
in Djay. Restarting an older bridge or selecting its old mapping isn't enough.

This layout is full-profile only. Physical naming is corrected for all
rotations and only left presses. LOOP turn/press use native
`autoLoopDurationRotary` / `autoLoopOnOff`, independent of jump size.
Shifted LOOP turn uses `autoLoopMoveRotary`; shifted press uses `reloop`
to reactivate the stored loop range. Manual loop in/out is unmapped.
Reinstall this rebuilt bundle's mapping under a new filename to apply Reloop,
preserving existing custom mappings.

REV now uses native `reverseHold`: releasing it ends reverse, even after a
deck or Shift change. It does not automatically enable or restore Slip.
Normal Browse direction is corrected once in the mapping. Hold Preview to
start preview, turn BROWSER while held to scrub, and release to stop. No Shift
is required. Without Preview or Shift, BROWSER browses normally. Complete preview-toggle pulses
are sent on press and release, including shutdown. If preview was already
active or changes externally, close it using the mouse to recover.
Shift+BROWSER press still goes back, and LOOP is unchanged. Shift+CUE jumps
to the beginning of the song, leaving normal CUE unchanged. Playlist now
marks/unmarks selected songs and Star switches the library table (Note 11/B-1).
Shift+BROWSER rotation selects next/previous sources with separate note pulses.
Holding Preview takes the scrub route, with or without Shift.
Use a rebuilt bridge and install its newly generated mapping under a new name,
preserving existing custom mappings. Physical encoder direction and multi-detent
response for the held preview route still need a live check.

Physical crossfader assignments and curve wait for raw Djay playback feedback
before their initial application, then follow physical changes only. This
supports both launch orders without repeatedly overriding later UI choices.
After mapping reselection or reconnect, use **Stop bridge** / **Start bridge**
to initialize a fresh session; automatic reconnect detection is unavailable.
The updated mapping's channel-7 playback outputs are required.

Rebuilding or replacing the app does not overwrite saved LED preferences in
Application Support. User-corrected palette values remain separate from
bundled defaults. Save or export any editor-only changes before quitting.

Normal MOVE jumps with or without an active loop using CC 2 on channels 1-4
(`skipRotary`). Press MOVE to toggle size-select mode for that logical deck:
the press sends no MIDI, there is no timeout, and unshifted rotation uses
CC 7 (`skipDurationRotary`) to change the native jump value immediately.
Press again to exit, not to save. Shift+MOVE temporarily selects one beat,
uses native CC2 jumping with the full detent count, then restores the last
confirmed jump size. Normal-channel notes 64-73 select sizes 1/8 through 64.
An unknown/conflicting size is not guessed. The old fixed-jump notes 5/14
remain mapping aliases but are not the runtime Shift+MOVE route.

A/B/C/D retain independent native Djay loop/jump values and independent
local mode flags. The bridge doesn't count or reset shared sizes. Only the
selected deck selector pulses while selecting, with a 1.2-second
palette-brightness cycle and dark trough; hidden decks retain their modes
without flashing inactive buttons. Mode exit restores normal lighting.
**Stop bridge** followed by **Start bridge** initializes every mode flag off.
The full profile enables S4 screens when the Screens setting is on. Hardware jog tension is configured
separately below.

The [encoder live check](../docs/reference/full-midi-test.md#encoder-layout-live-check)
covers A/C/B/D independence, duplicate press/release, Shift while selecting,
active-loop movement, independent LOOP size, pulse restoration, and restart.

LED, run, jog mapping, and hardware tension preferences are stored under
`~/Library/Application Support/S4 MK3 Bridge/`. LEDs and Palette cover every
current LED JSON setting; import/export accepts a full or partial LED JSON object.
**Save and restart** applies edits to an active bridge. Invalid settings remain
visible and do not silently replace saved preferences.

### Startup positions and FX pickup

Version 0.2.0-beta.1 synchronizes all four channel volumes and high/mid/low EQ
to the physical positions after mapping feedback arrives. Shared FX controls
preserve software values until pickup. Mismatched parameter knobs blink their
FX buttons; dry/wet blinks the strip's main ON button. Optional `FX SYNC` screen
headers identify the affected deck and strip without replacing Info/STEMS.
Install the same build's new mapping and restart the bridge after changing it.
See [setup and operation](../docs/guides/controls-state-sync.md). These additions are
not in the published beta.3 download.

The current runtime also preserves musical-key feedback across track-loading
notifications. Actual no-key feedback clears KEY to `--` on eject; unavailable
feedback remains `?`. This key fix changes no MIDI addresses. See the
[screen reference](../docs/guides/screens.md#info-page-hotcue-and-samples).

### Mixer ON and Neural Mix EQ

**Djay 6:** Use **A+C** or **B+D** with screens active and choose **Stems EQ**.
**ON** switches Mixer FX; **Shift+ON** arms Instant FX targets.
See [assigning and playing effects](../docs/user-guide.md#assign-and-play-effects-in-djay-6).

**Djay 5:**

With the updated full-profile bridge and its newly exported mapping, channel ON
buttons use dim/bright white for normal EQ or cyan for Neural Mix EQ. Bright
means that deck is the Instant FX target. An active Instant FX takes priority
using its button color, then restores the mode indication on release. Unknown
mode is dark until Djay sends feedback.

Press Filter to flash cyan awaiting a deck, then press its ON to toggle only
that deck's EQ mode without changing the FX target. Press Filter again to
cancel; outside selection ON retains its normal target-selection behavior.
Filter no longer resets the selected filter. Install the new mapping under a
new filename and preserve any custom mappings. The
[live check](../docs/validation/controls/neural-mix-eq-check.md) covers feedback and transitions
for all four decks.

### Hardware jog tension

The **Jog** tab has a separate **Hardware** section. Its shared
**Jog Wheel Tension** slider (Assist / Neutral / Brake) configures both wheels, while
each wheel keeps independent movement and touch behavior. A first install
starts at **Neutral (0)**; later launches restore the saved value.
Channel 1's fader remains a normal mixer control, not a tension selector.

The integer range is -100 to 100: negative values select assistance (endpoint
7000), positive values select braking (endpoint 30000), and zero selects
neutral. Those endpoints are uncalibrated force ceilings, not torque units or
constant force. Assistance requires each wheel's own touch and movement;
braking can continue after release while that wheel is moving.

Use the existing **Save preferences** action before the next start, or
**Save and restart** while running. No mapping generation or reinstallation
is required for hardware tension. Only the full-controller runtime receives
`--tension-config PATH`; minimal, probe, controller checks, and mapping export
do not receive it.

The file is separate from jog mapping settings:
`~/Library/Application Support/S4 MK3 Bridge/tension-config.json`.
Its bundled default is `{"tension":0}`. A partial object (`{}`) keeps the
bundled default. Malformed JSON, noninteger values (including `1.0` and
booleans), out-of-range values, and unknown fields are rejected. Invalid
saved files are preserved until explicit reset and save; invalid editor
values remain in the editor without replacing saved preferences.

The [live integration check](../docs/guides/jog-tension-integration.md) covers
assistance/braking with Djay controls and LEDs, Stop/Quit clearing force,
saved-setting restore while stopped, and explicit restart after USB reconnect.

The menu-bar symbol is green while the bridge is running and returns to the
normal system appearance in other states. Diagnostics shows the app's bundled
release version and build number.

The beta.3 [timeout recovery fix](../docs/validation/jog/tension-timeout-recovery.md)
clears force after a 50 ms input gap without closing the bridge. Diagnostics
logs `TENSION_SUSPENDED`; control/feedback processing continues while tension
history is reset. Fresh input establishes a new baseline and logs
`TENSION_INPUT_RECOVERED`; force returns only after each wheel qualifies new
movement with its usual touch rules. No Stop/Start is needed, and the saved
value is unchanged.
Older beta.2 packages still exit on this timeout. Physical recovery testing
remains pending.

### Global Neural Mix Mute FX

With the updated bridge and matching Djay mapping, either MUTE button toggles
Djay's Mute/Solo Echo Out setting. The white-only lamps are bright when Djay
reports on, dim when it reports off, and dark until feedback arrives. STEMS
still selects the Neural Mix pad layer.

Use **Install Djay mapping…**, save under a new name to preserve your
existing mapping, and select it for the [matching device](../docs/user-guide.md#choose-your-djay-profile) in djay.
If your selected mapping already supports Mute FX, a bridge-only color
update does not require reinstalling it.
For a live check, toggle the setting in Djay and check both LEDs, then
toggle it from each physical MUTE button. Check that neither press changes
the pad layer and that stem mutes/solos use the effect on more than one deck.

### Jog mapping preferences

The generated mapping assigns **Shift+Sync** on either side to Djay's
tempo-range cycle. **This is global: it changes the tempo-fader range for all
decks, not just the selected deck.** Normal Sync remains deck-specific.
Install and select the new mapping to apply this binding; existing custom
mappings are preserved.

The mapping sections of the **Jog** tab configure native Djay **Speed** and
**Reaction**, globally for decks A-D. Defaults:

| Action | Speed | Reaction |
| --- | ---: | ---: |
| Scratch while touching | 2.7% | 150% |
| Pitch bend without touch | 2.7% | 17% |

Speed is the mapping's `rotarySensitivity`; Reaction is `rotaryAcceleration`.
Seek remains unchanged. Save persists these values separately in
`~/Library/Application Support/S4 MK3 Bridge/jog-config.json`.
An older installation without this file uses the bundled defaults.

Use **Install Djay mapping...** to generate a mapping from the current jog
editor values, save under a new name, and select that configuration in Djay.
The bundled generator handles export without opening HID or MIDI, even while
the bridge is running. Export replaces the chosen destination atomically
after the native save dialog's overwrite confirmation. Preserve existing
custom mappings, including **S4 MK3 Bridge 2**, under their existing names.
Saving or restarting the bridge alone does not apply mapping changes in Djay.

These mapping parameters do not fix backspin termination on touch release.
Hardware tension is independent of them.

### Current-source motorized playback testing

TT enables each physical motor independently; JOG selects Vinyl on/red or
off/blue. Normal mode defaults to Vinyl on and TT to off, with separate saved
startup choices. Use the existing matching mapping with Internal-mode feedback.
For TT jog seek, hold Shift before touching and turning the platter top.
Shift alone does not seek from untouched powered or coasting rotation.
Newly loaded Internal tracks support top-touch Scratch before the first
Play/Pause feedback. Manual Scratch readiness does not authorize motor force.
Steady TT rotation emits no jog correction; measured deviations use
pitch bend. The response update uses a true 2.25 RPM quiet band with
smooth onset over the next 1 RPM. Braking to the provisional lower floor or a
confirmed abrupt stop enters Scratch; forward nudges remain on pitch bend.
After entry, top contact holds Scratch through fast forward/reverse strokes;
release allows the usual speed-based exit. An abrupt stop from normal rotation
can enter after 4 ms of fresh no-motion sensor time instead of waiting for the
100 ms bend average. Actual audio latency and scratch feel need physical checks.
TT Scratch also uses the existing backspin detection threshold, additive speed
increase and BACKSPIN screen indicator, including with Vinyl off after the
speed-floor handoff. Detection/boost follows real backward travel after release
and clears on catch or stop. The separate backspin motor-assist pulse remains
Normal-only; TT playback motor behavior is unchanged.
Holding or braking retains assistance, tapered linearly over the final 2 RPM
below target to zero at/above measured target, including touch-release fallback.
Current source puts **Base force** first in **Jog > Motorized platters**,
with separate braking and nudge **Strength/Shape** controls always visible.
Defaults are 7,000 force units, 10x braking / Shape 1, 3x nudge / Shape 1.6,
and a 1% lower scratch handoff. Tick **Advanced settings** for the remaining
motor controls. **Restore defaults** resets only the motorized platter
settings in the editor, leaving wheel tension, backspin and mapping choices.
Save and restart applies changes; no mapping export is needed.
Physical feel and Djay's audio floor remain unverified.

Debug motor captures include the actual loaded configuration for each launch
through `S4_MOTOR_CONFIG`, alongside bounded `MOTOR_TT_STATE` reports of touch,
authorization, owner and requested force. Requested force is not measured torque.
Live RPM and CC4 bend indicators remain bridge diagnostics, not audio feedback.
Normal log detail records TT-state transitions without repeating unchanged
idle state; Debug retains periodic motor samples.
Routine slider/encoder values and successful screen-frame writes are Debug-only.
Log and live-platter updates
are isolated from preference editors, and diagnostic views render only while
their tab is selected.
The visible log appends and trims native text storage incrementally, avoiding a
full 60,000-character SwiftUI layout on every output batch. Copy log remains
bounded to the same retained history.

Normal rings advance with playback, follow Scratch and freeze on pause;
TT rings follow the physical wheel. These source-only additions are still
being beta tested, not included in the published download. See the
[workflow and limits](../docs/user-guide.md#testing-motorized-playback).
Testing controls are not a final end-user settings contract.

**Stop bridge** and **Quit S4 MK3 Bridge** ask the bridge to stop and wait for
it to exit. Closing the Settings window does not stop it. In current source
builds, if the bridge stops unexpectedly, the app waits briefly and tries
to reconnect up to three times in the session. The S4 icon turns yellow and
stays yellow even if the bridge recovers. **Auto restarts** beside Start/Stop
shows the number of attempts. **Stop** or **Quit** cancels a pending restart.
If the app reports **No S4 MK3 found**, it skips any remaining retries.
Connect USB and the S4 power adapter, then choose **Start bridge**.
If all attempts fail for another reason, choose **Start bridge** to begin a fresh session without
quitting Djay. This resets the warning and the restart count; it does not
delete the failed run logs.

Current source builds automatically save each bridge run and controller check
under `~/Library/Application Support/S4 MK3 Bridge/bridge-logs/`. Select
**Show last failed run in Finder** from the S4 menu to find the failure from
before a retry. Use **Show bridge logs in Finder** for the full folder, including
runs from before you quit the app. Each run folder has a timestamped
`session.log` with the launch arguments, mode, versions, errors and exit result.
`bridge.log` holds recent standard output and errors; `bridge.previous.log`,
when present, holds the preceding segment. The app keeps up to 10 run folders
and two 4 MiB output segments per run. Share the failed run folder after
checking it for private information (paths, raw reports, or other debug data).
Live platter samples are separate and still require opting into motor
diagnostic capture. Raw/debug logging is intended for troubleshooting.

Continuous mode permits an idle controller and stops cleanly without requiring
input activity. A fixed-duration run retains the CLI probe's activity checks.

See [configurable-controls.md](../docs/guides/configurable-controls.md) for the
distinction between existing preferences, useful future input-sensitivity
settings, and hardware/protocol constants that should remain fixed.
The verified build/UI evidence and remaining limits are recorded in
[macos-app-qa.md](../docs/validation/macos/macos-app-qa.md).

## Developer checks

The app's full-controller launch includes `--screens` when enabled, and a live
screen-control pipe. The standalone CLI
still requires an explicit `--midi full --screens`. See
[screen setup and physical checks](../docs/guides/screens.md), including the
NIHardwareAgent interface-ownership conflict. Beta.3 and older published
mapping-only builds do not contain this integration.

```sh
swift test --package-path macos
cargo test --locked
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
bash -n macos/build-app.sh
```
