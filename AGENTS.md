# Agent guide

## Project goal

Use the Native Instruments Traktor Kontrol S4 MK3 with Djay Pro on macOS.

The current product is an Apple Silicon menu-bar app bundling a Rust
HID-to-MIDI bridge, generated Djay mapping, and LED preferences. The DJ
laptop must not require Rust or Cargo.

A standalone hardware bridge remains a longer-term goal. Current source
includes optional screens, motor-assisted jog tension, and motorized playback.
Additional screen pages, motor features, and new haptics remain deferred unless
explicitly requested.

## Architecture

- `src/main.rs`: CLI, HID opening, report framing, descriptor corrections,
  and bridge lifecycle.
- `src/input.rs`: full-profile input snapshots and stale-interrupt rejection.
- `src/midi.rs`: minimal MIDI profile.
- `src/full/catalog.rs`: shared physical-control and Djay-action catalog.
- `src/full/mod.rs`: deck/layer routing, held-note ownership, and MIDI emission.
- `src/full/mapping.rs`: generated native `.djayMidiMapping` plist.
- `src/full/feedback.rs`: virtual MIDI destination, decoding, and state cache.
- `src/full/leds.rs`: validated preferences and button/pad rendering.
- `src/full/output.rs`: native LED reports, ring presentation, and meters.
- `macos/S4BridgeApp.swift`: AppKit status item, SwiftUI settings, child process.
- `macos/build-app.sh`: standalone bundle and transferable archive.
- `examples/`: MIDI diagnostics and example LED configuration.
- `reference/`: supplied controller documentation.
- `docs/`: design, mapping references, capture evidence, and validation records.

## Read before changing behavior

- `docs/user-guide.md`
- `docs/reference/mapping-audit.md`
- `docs/reference/encoder-capture.md`
- `docs/reference/djay-action-reference.md`
- `docs/reference/bridge-function-reference.md`
- `docs/research/djay/traktor-djay-comparison.md`
- `docs/guides/led-feedback.md`
- `macos/README.md`

Historical validation records describe their tested revisions. Do not assume
the packaged app or older test counts describe the current working tree.

## Documentation audiences

- `docs/README.md` is the documentation index. Update it when adding, moving,
  or retiring a major documentation entry.
- Organize documentation by its primary purpose: `docs/guides/` for current
  focused instructions, `docs/reference/` for technical references,
  `docs/research/` for investigations and proposals, and `docs/validation/`
  for historical test and acceptance evidence. Put Windows-specific setup,
  contracts, runbooks, research, and validation under `docs/windows/`.
  Put user-facing release notes under `docs/releases/notes/` and release
  preparation and evidence under `docs/releases/validation/`. Keep shared
  documentation assets in `docs/images/`, `docs/mockups/`, and
  `docs/fixtures/`.
- Keep `docs/user-guide.md` and `docs/issues.md` at the documentation root.
  Choose a document's home by its primary audience and purpose rather than
  duplicating content. Label historical proposals and results clearly, and
  preserve their provenance and verification limits.
- Date research, investigation, and validation records when the relevant
  date is established; use `YYYY-MM-DD` for new dated filenames. Do not
  invent dates for older records or rename stable links just to add one.
  Living guides and references do not require dates in their filenames.
- When moving or renaming documents, update affected repository links and
  path references, check that links resolve, and preserve prominent published
  entry points with forwarding pages where appropriate.
- `docs/user-guide.md` is the canonical, workflow-oriented user guide. Keep it
  understandable without MIDI/development knowledge. When user-visible
  controls, mappings, feedback, setup or preferences change, update the
  relevant guide section in the same change alongside focused references.
  Check descriptions against the catalog, generator and runtime; keep current
  source-build behavior distinct from published-download availability.
- `README.md` is public-facing product documentation. Keep it focused on
  requirements, installation, current controls, usage, and known limitations.
  Distinguish published downloads from source-only features when necessary.
- Do not use README files as development diaries. Keep dated local-build
  updates, temporary artifact paths, test counts and transcripts, commit or
  approval history, and user-acceptance quotes out of them.
- Put internal build, investigation, and acceptance history in clearly named
  validation records under `docs/`, such as
  `docs/validation/screens/app-screen-integration-validation.md` and
  `docs/validation/screens/screen-driver-handover-validation.md`.
- A successful set is general usage evidence, not proof that every individual
  control or fault/recovery path was exercised. Preserve focused verification
  limits in the corresponding validation records.
- Keep user setup guides separate from those records. README links for setup
  and troubleshooting must lead to current instructions, not session history.
  `macos/README.md` may document developer build commands, but not internal
  progress updates.

## Commands

Run from the repository root:

       cargo fmt --all -- --check
       cargo clippy --locked --all-targets --all-features -- -D warnings
       cargo test --locked
       cargo build --locked --all-targets
       swift test --package-path macos
       bash -n macos/build-app.sh
       plutil -lint macos/Info.plist
       git diff --check

Build the portable app:

       bash macos/build-app.sh

Outputs:

- `dist/S4 MK3 Bridge.app`
- `dist/S4 MK3 Bridge-arm64.zip`
- `dist/S4 MK3 Bridge-0.6.0-beta.1-arm64.dmg`

Cargo package/executable: `s4mk3-hid-midi-bridge`, release `0.6.0-beta.1`.
The bundle uses numeric version `0.6.0`, build `10`, and custom
`S4BridgeReleaseVersion` for the complete prerelease identifier.
`macos/Assets/AppIcon.png` generates the bundled `.icns` during packaging.

The build script refuses to overwrite an existing app bundle. Preserve an
owned previous build before rebuilding. Do not delete unrelated artifacts.

Verify a rebuilt package:

       codesign --verify --deep --strict "dist/S4 MK3 Bridge.app"
       unzip -tq "dist/S4 MK3 Bridge-arm64.zip"
       hdiutil verify "dist/S4 MK3 Bridge-0.6.0-beta.1-arm64.dmg"

Signing is currently ad-hoc, not Developer ID signing or notarization.

## Mapping contracts

Keep runtime emission and generated mappings consistent. Read both the catalog
and generator when changing an address or action.

User-facing MIDI channels are one-based; plist channels are zero-based:

- Decks A-D: channels 1-4.
- Shifted deck actions: channels 9-12.
- Mixer: channel 5.
- Deck selection: channel 6.
- Dedicated playback/meter/loading feedback: channel 7.

A MIDI address includes endpoint, direction, channel, message type, and numeric
note/CC. Pitch names such as C2 are not sufficient identifiers.

Preserve the minimal profile. Preserve held-note and jog-touch ownership across
deck, Shift, pad-mode, and FX-target changes.

## Verified encoder fields

Payload offsets exclude the report ID:

| Physical knob | Rotation            | Press             |
| ------------- | ------------------- | ----------------- |
| Left MOVE     | Byte 19 low nibble  | Byte 6 mask 0x04  |
| Left LOOP     | Byte 19 high nibble | Byte 6 mask 0x20  |
| Right MOVE    | Byte 20 high nibble | Byte 15 mask 0x20 |
| Right LOOP    | Byte 21 low nibble  | Byte 15 mask 0x04 |

Clockwise is +1 and counterclockwise -1 modulo 16. Shift does not change these
fields. The pinned upstream rotation names are reversed on both sides, but
only the left press names are reversed. Do not blindly swap right presses.

Current custom Djay behavior: LOOP selects loop length; pressing LOOP activates
it. MOVE uses an independent jump length, jumping without a loop and moving
the loop when active. MOVE press toggles per-deck jump-size selection, with
Shift+MOVE always jumping one beat. The earlier shared-length proposal is
superseded. An encoder rename alone does not prove software behavior.

## Hardware and verification boundaries

- Check for competing bridge processes before opening HID.
- Do not claim audio interfaces for control translation.
- Master, booth, and headphone controls remain hardware-local.
- Do not send motor commands or screen traffic without explicit scope.
- Do not equate physical platter position with Djay playback position.
- Do not infer software state from button presses when real feedback is needed.
- Successful HID writes, generated keys, and passing unit tests do not establish
  physical behavior. Label untested behavior plainly.

Use deterministic regressions at existing test boundaries. Preserve real
decoder, translator, mapping, and feedback behavior in tests. Subscribe before
triggering asynchronous actions and use bounded timeouts; do not use fixed
sleeps to make tests pass.

## Workspace discipline

The working tree is shared and can contain user edits and unfinished work.

- Read files before editing; preserve changes you did not make.
- Use `apply_patch` for source and documentation edits.
- Never commit, push, rewrite history, or discard changes unless requested.
- Preserve user-edited Djay mappings under their existing names.
- Keep generated bundles, local capture logs, and large packet captures out
  of commits.

## Windows build artifacts and evidence

- Put one-off Windows builds, copied SDKs, Rust targets, and temporary packages
  in a unique task-owned directory under `${TMPDIR:-/tmp}` on macOS, or the
  platform temporary directory on Windows. Use a fresh child path for each
  build; the Windows build scripts require output paths that do not yet exist.
- Reuse the retained Windows cross-build toolchain instead of preserving
  another SDK or dependency copy for each run. A build may stage its own copy
  inside its temporary workspace.
- Use `.omo/evidence` as scratch space only while work is in progress. Before
  clearing it, record durable findings, verification limits and any necessary
  provenance in `docs/`. Keep user mappings and irreplaceable source snapshots
  outside the scratch tree. Do not make builds or maintained docs depend on it.
- Keep an exact temporary package while an attended test or investigation
  needs it. Once the work is finished, preserve the useful evidence and remove
  the task-owned build workspace. Do not rely on the OS to clear it, and do
  not remove user files or older artifacts of uncertain ownership.
- After substantial Windows build work, check that task-owned temporary output
  was removed and report anything intentionally retained, including why it is
  still needed.
