# LOOP/MOVE spike: partial macOS verification

Date: 2026-12-02. The supplied `dist/loop-move-spike` package was tested
without accessing an S4, production bridge, production mapping, or audio playback.
Earlier attempts were incomplete; the later paused-deck measurements and
their limits are recorded below.

## Offline checks

The supplied executable's `--self-test` reported PASS for its bounded
LOOP/MOVE, stale/late input, timeout, mismatch, resync, fractional MIDI/OSC,
and grid-displacement tests. `--help` ran and `plutil -lint` reported OK for
the supplied temporary mapping. These checks are not evidence of live Djay
behavior.

## Live unknown-state refusal

One isolated spike instance opened its virtual endpoint and loopback UDP
listener at `127.0.0.1:19182`. Before configuring Djay, `status` reported
`mode=unknown size=unknown blocked`. The command `move +` produced
`REFUSE MOVE: unknown loop mode`. The session log contains no `MIDI TX`
line. The instance then exited successfully on `quit`.

The private raw log is in `~/Documents/loop-move-spike.6GQQKL/session.log`.
This establishes the observed unknown-mode refusal only. It does not test
unknown size with known mode, timeout, post-feedback behavior, or Djay's
response to the mapping.

## Blocker and remaining measurements

djay Pro 6.0 build 72351 was already running. A normal `open -a` request
returned success, but the desktop toolkit found no djay window, including
after the request. The existing application was not hidden according to the
macOS application inventory. Its deck state and original OSC settings could
not be inspected, so the temporary mapping was not installed and OSC
settings were not changed.

At that stage no LOOP-only, rapid, fractional, active-loop, external-change,
or timeout trial had been performed, so their deltas and latencies were
unmeasured. See the later port-19100 trial for subsequent measurements.

## Resume attempt

The desktop toolkit subsequently found the djay main window. Its screenshot
showed empty decks, deck A's loop length at 8 and loop off. Attempts to open
Settings using background delivery and then an approved foreground grant
both failed: macOS did not establish the target as djay's exact key window,
and the toolkit reported that neither menu command was dispatched. The
foreground grant was released. Original OSC settings remain unverified; no
spike, mapping import, or live displacement trial was started on this attempt.

## Cleanup

The isolated spike exited, and a process/port inspection found no running
spike and no listener on UDP 19182. No Djay mapping, deck control, or OSC
setting was changed by this attempt. The existing djay process was left
running; its state remains unverified.

## Resume with Settings open: MIDI callback crash

The user opened djay Settings. The Advanced page showed OSC enabled and
sending to `127.0.0.1:19100`; the MIDI Devices page showed no USB controller.
The production bridge and an existing spike process were not found in the
process check, and UDP 19182 was free. One isolated spike was started; it
reported that it was listening on `127.0.0.1:19182`. The supplied mapping
was opened in djay and its installation confirmation accepted.

Immediately afterward, before changing OSC or issuing any trial commands,
the spike aborted with exit 134 and the message `failed to allocate
1489958515000799 bytes of memory with alignment 8`. The macOS crash report
identifies `SIGABRT`, Swift allocation failure, and an array allocation in
the `Live.startMIDI()` callback under `MIDIEventListForEachEvent`. This is
the observed stack, not a demonstrated root cause. No MOVE commands were
sent. The private spike log remains in
`~/Documents/loop-move-spike.1jt7XK/session.log`; the system crash report
is `loop-move-spike-2026-12-01-231543.ips`.

The installed test mapping file was selected by its exact name in Finder and
moved to Trash; its original path no longer exists. The supplied mapping in
`dist/` was not removed. Because the virtual endpoint had crashed, djay's
in-memory configuration cache could not be independently verified. No
unrelated mapping was deliberately changed. No deck control or OSC setting
was changed; OSC was observed sending to the original 19100 destination
before the crash. The spike process and UDP 19182 listener were absent
afterward. At that stage live beat deltas, latencies, and timeout behavior
remained unmeasured.

## Rebuilt probe: feedback observed, setup blocked

In a subsequent attempt with the rebuilt executable, one spike process
started on UDP 19182 and remained running while it received a MIDI callback
containing channel 1 CC 80 through 89, with CC 86 at 127 and the other nine
values at 0. This is consistent with djay's cached spike mapping still
sending size feedback; the mapping cache was not independently inspected.
The callback did not reproduce the previous allocation abort during this
observation. `status` still reported `mode=unknown size=unknown blocked`,
because OSC was not redirected to the spike. No movement was commanded.
The probe exited normally on `quit`; its endpoint and UDP 19182 were absent
afterward. Its private log is
`~/Documents/loop-move-spike.A6GbOR/session.log`.

The desktop toolkit found djay's main window and showed empty decks. It
refused to dispatch the Settings menu because the target was not the exact
key window. After an approved foreground grant and an attempted raise, the
foreground menu request also reported that the target did not become the
key window; nothing was posted. The grant was released. No mapping, deck,
or OSC setting was changed in this attempt, and live beat deltas, timing,
and timeout behavior remain unmeasured. Endpoint uniqueness was not
independently enumerated while the probe was running.

## Rebuilt port-19100 paused-deck trial

The user supplied a build supporting `--live --port 19100` and required
Settings to remain untouched. The tested executable SHA-256 was
`201d7e555b271fcaeab39e9dcdd6cd80ed87b270dcab2559c5e219b7087ae6e9`.
One spike ran on the existing localhost OSC destination. Its startup received
the ten CC 80-89 feedback values, including CC 86 at 127; subsequent selector
changes received matching positive flags. No mapping was installed or changed
in this attempt; djay's previously cached spike configuration supplied the
observed feedback. The initially loaded practice track was ejected and
reloaded while paused so the probe observed `song/bpm=77.5`, then positioned
in the track interior. Loop mode was explicitly observed on and off and loop
size changes were observed before trials. Deck A was paused at neutral tempo.

### Measured results

Beat deltas below are the probe's measured time differences multiplied by
77.5/60. They are observations on this one track and build, not hardware or
playing-deck acceptance.

| Trial | Observed result |
| --- | --- |
| Off, LOOP only 4 to 8 | Playhead +0.000000 s, +0.000000 beats. One LOOP CC and selector; no MOVE CC. |
| Off, rapid +, 4 to 8 | Queued MOVE sent once after the matching flag; playhead +6.193520 s, +7.999963 beats. |
| Off, rapid -, 8 to 4 | Queued MOVE sent once after the matching flag; playhead -3.096771 s, -3.999996 beats. |
| Off, rapid + -, 1/4 to 1/2 | Playhead -0.387085 s, -0.499985 beats. |
| Off, rapid - +, 1/2 to 1/4 | Playhead +0.193542 s, +0.249992 beats. |
| Active 8, MOVE + | Loop in +7.999992 beats; loop out +8.000032 beats; resulting width 8.000032 beats. |
| Active 8, MOVE - | Loop in -7.999992 beats; loop out -8.000032 beats; resulting width 7.999992 beats. |
| Active 8, LOOP only to 16 | Loop in +0.000000 beats; loop out +8.000032 beats; width 16.000024 beats. |
| Active 8, rapid + to 16 | Loop in +16.000024 beats; loop out +24.000174 beats; width 16.000142 beats. Against the same-region LOOP-only control, the out-boundary residual is +16.000142 beats. |
| External size 2 to 4, then MOVE - | Old readiness was blocked; absolute selector and matching CC 85 flag preceded ready. Playhead then moved -3.096786 s, -4.000016 beats. |

For off-loop trials the old boundary samples were not refreshed; the probe
correctly reported those boundary deltas unavailable rather than zero.

### Local timing and limits

The following elapsed times are local monotonic timestamps from LOOP MIDI
send to the new OSC size, matching MIDI flag, and queued MOVE MIDI send,
respectively, in milliseconds. They are not end-to-end Djay processing or
audio latency and do not prove causal ordering beyond the observed callbacks.

| Trial | OSC size | Matching flag | MOVE send |
| --- | ---: | ---: | ---: |
| LOOP only 4 to 8 | 1.201 | 6.152 | not sent |
| Rapid forward 4 to 8 | 1.278 | 2.453 | 2.470 |
| Rapid backward 8 to 4 | 1.350 | 2.228 | 2.256 |
| Fractional backward | 1.078 | 1.702 | 1.735 |
| Fractional forward | 1.103 | 1.637 | 1.659 |
| Active rapid 8 to 16 | 1.141 | 5.225 | 5.254 |

For active eight-beat MOVE, local MIDI send to the in/out boundary callbacks
was 2.242/2.283 ms forward and 1.457/1.515 ms backward. The initial attempt
to select the already-active eight-beat jump size timed out waiting for a
new positive flag; changing size generated fresh feedback and established
readiness. This is a synchronization refusal, not the requested OSC-loss
timeout comparison. That timeout trial was **not run**, because the procedure
requires disabling OSC while the user's explicit instruction prohibited
touching Settings. No claim is made about post-timeout feedback behavior.

The probe exited successfully and UDP 19100 was verified free afterward.
Deck A was returned empty, loop off, loop and beat-jump lengths 8; the other
decks were left empty. The cached test mapping and OSC settings were not
changed. Raw session evidence remains private at
`~/Documents/loop-move-spike.3ryPK9/session.log`.

## Cold-start follow-up (offline)

The separate startup-cache build reuses a matching MIDI jump-size observation
from the current probe session only once OSC has independently established
loop mode and selected loop length. This avoids sending an unchanged size
selector and waiting for a MIDI flag that may not be re-emitted. The packaged
self-test passed the matching, mismatched, missing, reset and stale-callback
cases. Rapid LOOP → MOVE still requires post-send confirmation.

This does not bootstrap absent OSC state. If djay starts sending only
periodic traffic, MOVE still waits for actual mode and size observations.
The alternative native `skipForwardLoop` trial was paused after a send caused
no observable displacement; djay's selection of the test mapping had not
been confirmed. This is not a negative result for the native action.

In the paired follow-up, a fresh passive listener on the existing OSC
destination received 252 datagrams with 24 distinct addresses in the first
five seconds of traffic. Deck A reported playback time but neither
`loop/active` nor `loop/beats`. This tests joining an already-running
sender, not starting djay or enabling OSC with the listener in place.

The paired trial identified `S4 MK3 D` as the isolated virtual sender by
disconnecting it. The imported mapping did not populate this device's
configuration. MIDI Learn did, and the saved test configuration confirmed
channel 1 note 61 bound to `turntable1.skipForwardLoop`. With the operator
confirming Deck A paused, loop off, LOOP 4 and ordinary Beat Jump 16, one
native command moved playback time from 49.682415 to 52.779186 seconds.
At the observed 77.5 BPM that is +3.999996 beats, not +16. The sender
does not consume OSC or set any jump size; OSC was only the measurement.
With a paused four-beat loop active, one native forward command moved the
loop boundaries from 52.771271 / 55.868042 to 55.868042 / 58.964813 seconds.
At 77.5 BPM both boundaries moved +3.999996 beats and the resulting width
was 3.999996 beats. No separate loop-active update was observed during
this move. This establishes forward displacement with and without an
active loop. In a follow-up, resizing the active loop from 4 to 8 without
touching Beat Jump yielded boundaries 55.868042 / 62.061584 seconds.
The first forward MOVE after the resize advanced them to
62.061584 / 68.255127 seconds: +7.999992 beats at each boundary, with an
eight-beat width. This tested the first move after resize, not a timed
rapid resize/move pair. After MIDI Learn bound channel 1 note 60 to
`turntable1.skipBackwardLoop`, one native backward command on the same
paused active loop moved the boundaries back to 55.868042 / 62.061584
seconds: −7.999992 beats each, with an unchanged 7.999992-beat width.
Both test processes then exited normally.

The operator's post-command screenshot shows `LOOP SIZE` in the Beat Jump
indicator, replacing the pre-command setting of 16. The probe did not send
a separate selector, but the native forward action itself changed djay's
visible selection. Persistence across reconnect or restart was not tested.

### Live fallback startup checks

On the existing OSC destination, the startup-cache build initially received
playhead traffic and MIDI flags but reported `mode=unknown size=unknown blocked`.
When the active loop was turned off, djay reported loop mode off and selected
size 4, despite the prior active width of 8. The mismatched fixed jump size of
8 was corrected by selecting 4 and receiving CC 85=127. Changing LOOP back to
8 selected 8 and received CC 86=127.

A fresh probe then received CC 86=127 at connection. The operator toggled an
eight-beat loop on and off without changing its size. djay reported active,
then off and `loop/beats=8`; the probe logged `READY 8: matching startup MIDI
observation and OSC` with **zero MIDI transmissions**. No fallback MOVE was
needed. This verifies matching state reuse, not automatic readiness on a
late connection without loop observations. Both fallback processes exited
normally. No OSC settings or Standard mappings were changed.
