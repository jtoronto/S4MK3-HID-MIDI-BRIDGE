# djay 6 MIDI startup probe for Windows x64

This is an attended diagnostic for the existing Windows MIDI Services and
Basic Loopback installation. It repeatedly connects and removes the bridge's
transient port. It needs no S4 and sends no MIDI. Do not run it during a set.

1. Quit the bridge from the tray, including any experimental version. Leave
   the S4 disconnected. Use the already imported djay 6 mapping for
   **Traktor S4 MK3 Bridge (BLOOP)**, not the old **S4 MK3 Bridge BLOOP**.
   The probe does not install or select mappings.
2. Open djay 6. Load A and B in Internal mode, THRU off. Play A on a long
   loop and pause B. Leave djay open and do not touch the controls.
3. Extract the whole ZIP. Open PowerShell beside `StartupProbe.exe` and run:

   ```powershell
   .\StartupProbe.exe --run all 1 5 500
   ```

4. Watch for three connections, then check the printed report folder.
   If djay prompts for a mapping, hangs or changes state, press Ctrl+C
   to finish the current trial and stop. Discard that comparison. Resolve
   setup separately before another run. Do not switch mappings mid-test.
5. If the first round behaves normally, `.\StartupProbe.exe --run all 3 5 500`
   rotates the starting mode over three rounds. To test a particular delay
   use `.\StartupProbe.exe --run delayed 1 5 1000`. For a longer prepared
   run use `.\StartupProbe.exe --run prepared 20 5 500`.
6. Save the entire report folder. Confirm the terminal has returned and
   the port disappeared. For normal use quit djay, start the real bridge,
   wait for ready and reopen djay.

The arguments after `--run` are mode, rounds (1-20), seconds listening
after attachment (1-30), and delay in milliseconds (1-5000). Defaults:
`all 1 5 500`. Without `--run`, the probe only prints usage or an error.
The Windows host holds the bridge instance lock and uses the same ownership
checks with separate diagnostic receipts. Do not delete ownership receipts
or remove ports manually if cleanup reports a failure.

## What to compare

- **Current** is the probe's historical name for the old startup order.
  It creates BLOOP before launching the receiver and does not reproduce
  the full bridge's process startup cost.
- **Prepared** starts the worker and checks the input is absent before
  publication. It polls WinMM for the exact name and opens input on arrival.
- **Delayed** uses the same watcher, then deliberately waits after detection.
  Compare it with Prepared to isolate the cost of missing early messages.

`%LOCALAPPDATA%\S4BridgeDiagnostics\Startup` holds a new folder per run.
`summary.csv` has one row per completed trial. The final column requires both
decks loaded, A playing, B paused, explicit Internal on and THRU off for
both, and at least one djay 6 assignable FX reply. It does not certify full
FX state. In JSONL `result` arrays run A-D; `null` means unobserved, distinct
from false or zero. `fx_values` gives three parameters then three wet/dry
values per deck. Check `mixer_enabled` and `magic_cue` separately.

Each JSONL event has UTC and monotonic microseconds from trial start.
`create-request` and `created` bracket publication. `attached` records
the worker's Unix epoch in microseconds; add its `detected_us`, `opening_us`,
`attached_us` or first feedback offsets to that epoch for approximate UTC.
The receiver timestamps callbacks before queueing them. CSV playback and FX
times use that same worker origin. Compare first feedback minus `attached_us`
for relative latency; a callback may precede the return from opening input.

`session` samples start after endpoint creation and worker registration,
roughly every 100 ms. `input` and `output` are from djay's perspective.
The first true sample is when a connection was **observed**, not the exact
open time. A short connection can be missed. Unknown direction or a failed
query is inconclusive. An open output with better feedback in Prepared
than Delayed supports the missed-burst hypothesis. No observed output in
any mode warrants investigating reconnection and mapping selection first.
Check the final `removed` event; a failed trial is not a zero-feedback trial.

## Developer build on macOS

Use the release's cached Cargo and NuGet inputs, Windows GNU Rust target,
LLVM-MinGW 20260922 UCRT, .NET 10.0.403 and an isolated Wine prefix. Set
`TOOLCHAIN` to the extracted toolchain, `DOTNET` to the SDK executable and
`S4_BRIDGE_WINEPREFIX` to the initialized prefix. From the repository root:

```bash
out="$(mktemp -d "${TMPDIR:-/tmp}/s4-probe.XXXXXXXX")"
bash windows/startup-probe/build.sh "$out/S4-Startup-Probe-win-x64.zip"
```

Only this build passes `--cfg s4_startup_probe` to the receiver. Keep the
diagnostic archive separate from the release.

## Verify the full Windows bridge

The normal Windows app prepares its receiver before publishing BLOOP for
Full Direct HID and NI Bridge. Use the matching host and worker from one
package. Do not use the receive-only probe as the worker.

1. Quit any other bridge from the tray. Leave djay open with the same
   two tracks, A looping and B paused. Connect the S4 for this test.
2. Launch the extracted `S4Bridge.exe`. Use Full mode with the djay 6 mapping
   already imported for the probe. The portable app uses the normal bridge
   preferences. Leave screen/motor diagnostics off.
3. Start the bridge without touching the decks. Look for `S4_BLOOP_PREPARED 1`
   before `BLOOP_CREATED`, then confirm `S4_BLOOP_ATTACHED 1` and bridge
   readiness. The input may attach before the host logs endpoint creation.
4. Check A playing, B paused and FX state before touching controls. Record
   missing feedback separately from startup errors. Stop, leave djay open,
   and repeat. Test Direct HID and NI Bridge separately.

See the [Kensuke probe and Direct HID results](../validation/midi-startup-2026-12-14.md)
for observations and limits of the experiment.
