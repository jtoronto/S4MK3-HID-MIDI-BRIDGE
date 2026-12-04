# djay 6 session 1: partial software-only feedback observations

**Late-listener follow-up:** Process socket inspection showed UDP 54741 and
57719 owned by djay, not 19101. The saved datagrams identify 57719 as the OSC
source port. Separate loopback trials sent the argument-free
`/djay/request/dumpAll` from listener port 19100 to 57719 and to 54741.
In each trial the observer counted 24 distinct periodic addresses before and
after the request, without a deck A filter or loop address. The intervals
were two seconds per side for 57719 and three seconds for 54741. These were
socket candidates, not established request listeners. Do not rely on a
startup snapshot based on this build and configuration.

Date: 2026-12-01. macOS, djay Pro 6.0 (build 72351). This is a partial
experiment, not acceptance of the full session runbook.

## Setup and limits

The S4 bridge process was not running in the process inspection. No physical
controller was used and no playback was initiated. Decks A and B were initially
empty; two tracks were loaded and remained paused for the observations.
Initially OSC was already enabled and sending to `127.0.0.1:19100`. Therefore
the first recorder was not a listener-first startup baseline. The djay receive
port was not independently verified. The recorder sent `dumpAll` to
`127.0.0.1:19101`; a successful send does not prove djay received or handled it.

Raw logs are local and private because OSC may contain track metadata. The
first capture contains 17,446 datagrams and the late capture 1,541; neither
reported recorder errors. The temporary virtual MIDI helper's offline self-test
passed and djay showed its endpoint connected. Its generated mapping was not
imported, no comparison commands were sent, and no MIDI feedback conclusion
can be drawn. Production mappings were not edited.

## Observations

- With A visibly on Filter, B was changed from Echo FX to Reverb FX, Gate FX,
  and Filter. The OSC capture contains
  `/djay/mixer/turntable2/filter/type` with OSC string values `Reverb FX`,
  `Gate FX`, and `Filter`, respectively. A remained visibly on Filter.
  The marked changes are individual observations, not proof of every effect
  identifier or of behavior on deck A.
- With loops visibly off, B's selected length moved from 8 through 4, 2, 1,
  1/2, 1/4, and 1/8. The capture contains those six string values at
  `/djay/turntable2/loop/beats`. A's selected length moved from 8 through
  4, 2, and 1, then to 2; the capture contains those string values at
  `/djay/turntable1/loop/beats`. The UI clicks advanced more than the intended
  single step, so intermediate values come from captured transitions rather
  than separate visual confirmations. B remained visibly at 1/8 during the
  A change. The requested 4/8/16 sequence, active-loop transition, and
  beat-jump isolation were not completed.
- For a fresh late listener, the first recorder was stopped; B was changed
  from Filter and 1/8 to Echo FX and 1/4 with no listener. At listener
  startup, A visibly showed Filter and 2, B Echo FX and 1/4, both paused
  and loops off. Before the dump, the fresh capture received 18,288 messages
  over approximately 15 seconds; after the dump it received 18,696 over
  approximately 15.5 seconds. Both intervals contained only the same 24
  periodic meter and playback time/bar/beat/phase addresses across four
  decks. Neither contained filter type, selected loop length, loaded, playing,
  loop-active, resonance, or regular-FX type/active messages. Thus these
  fields were not recovered in this trial; this does not establish that djay
  processed the dump request or that those fields can never be recovered.
  B's type and loop length were edited while the listener was absent; the
  other fields were not deliberately touched during the late-listener trial.

The initial capture did not test filter sweep, resonance, an A selector change,
or the virtual MIDI comparison. The late-listener test did not include
post-dump individual field touches. No claims are made about hardware, audio,
Windows, or motor behavior.

## Closeout

Both OSC recorder processes and the virtual MIDI helper exited successfully.
Decks A and B were returned to empty, with visible loop lengths 8 and 8,
filter labels Filter and Echo FX, and centered filter knobs. OSC remained
enabled and sending to `127.0.0.1:19100`, as observed before the session; its
settings were not changed. The temporary mapping was generated but not
imported. The library selection changed during track loading. The generated
mapping file remains in the system temporary directory and the raw logs remain
in the private session directory; neither is part of the repository.

## Follow-up: selector, sweep, resonance, and active loop

Later on the same date, a new private OSC capture recorded 24,612 datagrams
with no reported recorder error. The same two decks were loaded paused, and
the separate `Djay Session1 MIDI Comparison` virtual endpoint was started.
No OSC setting was changed.

- With B visibly on Echo FX, A changed from Filter to Reverb FX.
  `/djay/mixer/turntable1/filter/type` emitted OSC string `Reverb FX`;
  B's visible type did not change. On restoration, the same A address emitted
  string `Filter`.
- Holding B on Echo FX, its filter knob was moved from center to the left
  extreme, then to the right extreme and reset to center. The corresponding
  `/djay/mixer/turntable2/filter/position` float reports included `-1`, `1`,
  and `0`, respectively, plus intermediate values during the drags. A's type
  was not changed during these gestures.
- Mixer settings showed a single Filter resonance preference, initially High.
  It was changed to Low, then Medium, and restored to High while B's filter
  was centered. No nonperiodic OSC messages were recorded during the marked
  resonance intervals. This is an observation of the global settings UI and
  this capture, not proof of the setting's per-deck audio effect or of the
  absence of feedback under other conditions.
- With B's selected loop at 2 and off, A's off-state selection changed to 16:
  `/djay/turntable1/loop/beats` emitted OSC string `16`. Activating A's loop
  visibly highlighted it and produced `/djay/turntable1/loop/active` float `1`;
  exiting produced float `0` and another loop-beats string `16`. Loop in and
  out time floats also changed on activation. B remained visibly at 2 and
  off; no B loop-state message was emitted during the A activation and exit.
- With A's loop off and still visibly 16, its beat-jump length was changed
  from 8 to 4. B remained visibly at 2. No nonperiodic OSC message was
  captured between the beat-jump marker and the next marker; in particular,
  there was no A loop-beats change in that interval. Beat-jump length was
  then restored to 8, and both loop lengths to 8.

### Receive-port visibility and MIDI blocker

The Advanced settings OSC section exposed only IP address `127.0.0.1`,
port `19100`, and status explicitly saying it was **sending** to that
address and port. No separate configured receive-port field was visible in
that page or its accessibility tree. The user separately reported a socket
inventory in which djay had ports 54741 and 57719 bound, outgoing OSC used
57719, and nothing was bound at 19101. That inventory was not independently
repeated in this follow-up. In particular, the earlier dump test cannot be
treated as proof that djay received a dump request.

The isolated virtual MIDI endpoint appeared connected. Its configuration
dropdown offered Edit Configurations; the resulting configuration sheet had
an empty list and a disabled Options control, with no import control visible.
At that point the temporary mapping had not been imported, so mixer/A/B MIDI
commands and MIDI RX feedback had not been tested. The subsequent document
open and comparison are recorded below.

At follow-up closeout, both probes exited successfully; decks A and B were
empty, loops were off with lengths 8 and 8, beat-jump lengths showed 8,
filter labels were Filter and Echo FX with centered knobs, and the resonance
preference had been restored to High. OSC continued sending to its original
destination. The temporary mapping remained unimported; private capture logs
remain outside the repository.

## Follow-up: isolated MIDI document-open comparison

The generated mapping's default macOS document handler was djay Pro. Its
`endpointName` was `Djay Session1 MIDI Comparison`. Before installation the
endpoint inventory showed none with that name; after starting the helper it
showed one source and one destination. Opening the mapping with `open -a`
presented djay's install confirmation. After confirmation and reconnection,
djay's configuration window showed the generated configuration selected and
nine intended mixer, deck 1, and deck 2 actions.

**Important capture limitation:** a second instance of the same helper was
inadvertently started before the command matrix. Thus two identically named
virtual sources and two destinations existed during the matrix, contrary to
the intended unique-endpoint condition. Only one helper was sent commands;
both received feedback. Both helper processes also wrote to the same log path,
so that file is interleaved and cannot establish a clean per-endpoint record.
The command helper's terminal output and the separate OSC capture establish
the observations below, but the duplicate endpoints limit attribution and
make this unsuitable as a clean single-endpoint acceptance test.

| MIDI command | Observed result |
| --- | --- |
| A next | A Filter to Vocalpass; OSC A type string `Vocalpass`. |
| A previous | A Vocalpass to Filter; OSC A type string `Filter`. |
| A plain | From Vocalpass, OSC A type string `Filter`. |
| B next | B Echo FX to Reverb FX; OSC B type string `Reverb FX`. |
| B previous | B Reverb FX to Echo FX; OSC B type string `Echo FX`. |
| B plain | From Echo FX, OSC B type string `Filter`. |
| Mixer next | From both A and B on Filter, OSC type reports changed to `Vocalpass` on all four decks. |
| Mixer previous | OSC type reports returned to `Filter` on all four decks. |
| Mixer plain | After another mixer next, OSC type reports returned to `Filter` on all four decks. |

The mapped default-filter outputs produced MIDI channel 1 CC 32 for A and
CC 33 for B: values `127` for Filter and `0` for the observed nondefault
types. For example, A next produced CC 32 value `0`, and A previous and A
plain each produced CC 32 value `127`; B plain produced CC 33 value `127`.
Both CCs changed with mixer next and previous/plain. This feedback is a
default-versus-nondefault indication, not a unique named-effect identifier.
The rapid mixer commands had overlapping OSC report bursts, so their precise
per-packet ordering should not be treated as independent confirmation of
intermediate state beyond the timestamped commands and reported values.

The two duplicate helper instances were stopped; one exited normally and the
other was terminated after identifying it as the duplicate task-owned helper.
For cleanup, a single endpoint pair was started and verified, and only the
generated configuration `djay-session1-85906-1796155139079995000` was deleted
through djay's configuration sheet. The sheet was then empty and the endpoint
configuration reverted to its original default. The cleanup helper exited
normally. Decks were returned empty, with A Filter, B Echo FX, and the other
two filter types Filter. OSC settings were not changed. The OSC recorder
exited successfully and port 19100 was verified free immediately afterward.
Private raw captures remain outside the repository.
