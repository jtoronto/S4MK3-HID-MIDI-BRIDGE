# Deck A LOOP/MOVE spike

Disposable Apple Silicon CLI (macOS 12+ deployment target). No S4, HID,
production bridge, or production mapping is needed. Only `--live` opens
CoreMIDI and listens on loopback; nothing sends OSC. The build, `--help`,
`--mapping`, and `--self-test` are offline.

## Prepare offline

From the directory containing this distribution's `PROCEDURE.md`:

```sh
./loop-move-spike --self-test
./loop-move-spike --help
plutil -lint 'Deck A LOOP-MOVE Spike.djayMidiMapping'
```

To build another copy without replacing the supplied artifacts, run from the
repository root:

```sh
bash tools/loop-move-spike/build.sh "$(mktemp -d)/loop-move-spike"
```

## Attended software-only setup

Run the following commands from the directory containing the intended
distribution's `PROCEDURE.md`, not from an older distribution.

1. Stop the production bridge, leave the S4 disconnected, and use a paused
   practice track well away from either end. Record Djay's version/build,
   original OSC sending configuration, and any deck settings to restore.
2. In a terminal, run exactly one spike instance:

   ```sh
   RUN=$(mktemp -d "$HOME/Documents/loop-move-spike.XXXXXX")
   set -o pipefail
   ./loop-move-spike --live --port 19100 | tee "$RUN/session.log"
   ```

   Use `--port 19100` if Djay already sends to `127.0.0.1:19100`;
   leave Djay's OSC settings unchanged. Omit `--port` to listen on the
   default `127.0.0.1:19182`. The spike refuses an occupied OSC port or a
   preexisting endpoint with its name; do not take over another listener.
   In another terminal, install **only** the spike mapping using Djay's
   document-open flow and confirm/select it for **S4 MK3 Deck A LOOP-MOVE Spike**:

   ```sh
   open -a 'djay Pro' 'Deck A LOOP-MOVE Spike.djayMidiMapping'
   ```

   Confirm MIDI input and feedback are enabled for that virtual endpoint.
3. Confirm Djay is already sending OSC to the loopback address and port
   printed by the spike. If using the default-port setup instead, set Djay's
   OSC **sending** target to `127.0.0.1:19182` and start sending. Then
   (re)load the paused Deck A practice track so the spike sees
   `song/bpm`. Disable Sync, neutralize tempo, and disable Slip for these
   measurements. Verify the deck is paused in the UI. Deliberately turn the
   loop on then off in the UI to observe its mode, and change the loop size
   to observe `loop/beats`. Do not depend on a startup dump. Check `status`.
   If the current process has already observed one unambiguous matching
   jump-size MIDI flag, independently observed OSC mode and loop size can
   establish `READY` without sending a redundant selector. The connection
   callback previously observed in the trial included CC 80–89 with CC 86
   at 127; selecting an unchanged 8 did not repeat that positive. This
   startup path is an offline-tested change, not a live-validated result.
   If the MIDI observation is missing, conflicting, or different, the spike
   sends the selector and still requires a matching post-send MIDI `127`.
   Without both independent OSC mode and supported loop size it cannot become
   ready, regardless of the jump-size flag. If evidence is absent, record the
   refusal and stop rather than infer a size or retry a MOVE.

## Measure

In the spike terminal, one command per line. `before` and `after` report
received sample timestamps and displacement. Reposition/re-cue in the UI
between trials, wait until the visible controls and `status` agree, then
take a fresh `before`. Do not reposition, play, edit the grid, or change
the loop by hand between the two snapshots of a trial.

| Trial | Steps after setup | Evidence to record |
| --- | --- | --- |
| LOOP only control | Loop off and ready at 4. `before`, `loop +`, wait for ready at 8, `after`. | One LOOP CC and selector, no MOVE CC. Paused playhead should not jump. |
| Rapid forward and backward, loop off | Start at 4. `before`, `rapid +`, then `after` once paused `playback/time` has settled. Repeat starting at 8 with `rapid -`. | Queued MOVE released once after the new 8/4 size flag, or explicit refusal. Expected playhead displacement: +8 / −4 grid beats. |
| Fractional, loop off | Start at 1/4. `before`, `rapid + -`, `after`. Repeat starting at 1/2 with `rapid - +`. | Expected −1/2 / +1/4 grid beat. Second sign is MOVE direction. |
| Active loop, both directions | Activate an 8-beat loop in the UI. Check `status` for both boundaries and ready size. `before`, `move +`, `after`; take a fresh `before`, `move -`, `after`. Separately repeat the rapid case with a loop active. | Both boundaries should move in the commanded direction by the selected interval. Check that the post-MOVE width matches the selected size. A rapid active trial can also resize the loop: compare against a LOOP-only trial with the same starting region and detent to subtract resizing effects. The paused playhead alone is not the active-loop oracle. |
| External change | While ready, change LOOP size in the UI and wait for new ready state; try `move -`. | Old readiness invalidated; absolute selector and the new MIDI flag precede use of the new size. |
| Unknown/timeout | Try `move +` before setup. Skip the live timeout comparison if leaving Djay's OSC settings untouched. Otherwise, establish ready at 4, temporarily disable OSC sending, then enter `rapid +` and wait for refusal. Restore OSC and re-establish observations. | No CC 2 on refusal, including after feedback resumes; the LOOP CC may already have changed the visible size. |

Keep the terminal log and any UI notes. Treat `MIDI TX` as a host send,
not as evidence that Djay moved. Use `/djay/turntable1/song/bpm`, Djay's
reported grid BPM, **not** a file tag: `beats = seconds × grid BPM / 60`.
The candidate's 77.5 BPM and 12.387098-second 16-beat width agree. As a
sanity check, 1/8, 1/4, 1/2, and 8 beats at 77.5 BPM are approximately
0.096774, 0.193548, 0.387097, and 6.193548 seconds. Verify the positive
grid BPM and mode at each snapshot. A missing or not-updated boundary is
**unmeasured**, not necessarily zero; record disagreement or unavailable
samples rather than passing the trial. Compare against the no-MOVE baseline
and judge residuals against the practice track's grid and control repeatability.

## Contract and teardown

- Supported ladder: 1/8, 1/4, 1/2, 1, 2, 4, 8, 16, 32, 64. LOOP outside
  this supported ladder, or with unknown size/mode, is refused. Mode means
  Djay's observed Deck A loop-active bit. Both known modes use the native
  `skipRotary`; the spike does not synthesize playhead or loop positions.
- One 350 ms budget from LOOP acceptance covers the expected OSC size, the
  absolute skip-size selector and its matching positive MIDI flag. The old
  OSC size is ignored while waiting. Only one MOVE can queue, and no rejected
  or expired MOVE is retried. An unexpected supported loop size cancels the
  queued MOVE and starts an independent resync. Native skip-size drift blocks
  new moves until resync. A mode change during a transaction cancels it.
  Cached startup feedback never releases a queued MOVE or confirms `sync`;
  these still need their own post-send flag.
- Channel 1: LOOP rotary CC 1; MOVE rotary CC 2; selectors notes 64–73;
  skip-size feedback CC 80–89. The rotary wire uses 65/63 for +/−.
  `reset` discards local observations and rejects MIDI callbacks timestamped
  at or before reset; re-establish all evidence afterwards. A negative for
  the known jump size or conflicting positives makes the cache unknown.
- OSC timestamps are local UDP dequeue times; MIDI timestamps are local
  callback times. Delayed or reordered packets that happen to match can
  still pass these filters, and dropped changes can leave old idle evidence.
  The deadline bounds local waiting, not Djay processing. This is a bounded
  observational check, not a handshake or proof of causality. The offline
  tests cannot establish Djay mapping acceptance, feedback timing, or
  displacement. After a disconnect/reload or suspected feedback loss,
  re-establish observations before making further claims.
- When done, `quit` (or Ctrl-C), restore any OSC/deck settings you changed, and
  remove only the spike's imported Djay configuration. Leave the production
  mapping unchanged.
