# djay 6 cue and Mixer FX probe — attended evidence

## Deck A Magic Cue Points

The operator confirmed the isolated mapping was selected with a populated
binding table. The operator observed Magic Cue Points off, then on after
the probe sent one note 60 on/off on the modeled second HOTCUE press.
The Deck A root output `turntable1.magicCuePointsActive` reported channel 1
CC 32 value 127 at connection and after the
command. On subsequent operator-confirmed UI transitions on → off → on
with no intervening sends, the probe reported 127 for each transition.
No zero was observed for the confirmed off state.

The mapped toggle worked in this trial, but this output configuration did
not distinguish the two states. Do not use it as a white/cyan LED oracle
without further verification. No S4 was exercised.

A follow-up scan found factory CDJ HID bindings for `toggleMagicCuePoints`.
These support the toggle action but do not establish how to map a reliable
generic MIDI on/off output for it.

### djay 6.0.1 retest

On macOS with djay Pro 6.0.1 (build 72410) installed, the operator selected
the unchanged virtual probe mapping and used the UI on paused Deck A:
off → on → off, then on and left on. The entire capture contained one
CC 32 value of `0` and no `127`. The initial `0` could be a connection
snapshot; it cannot be attributed to a particular click. CC 33 also
reported its initial zero. The probe sent no MIDI commands.

Expected: channel 1 CC 32 should report `127` when Magic Cue Points is
enabled and `0` when disabled. Observed: the output did not report the
confirmed on state, so this unchanged mapping still cannot drive the
white/cyan indicator. The monitor exited normally and only the temporary
mapping was archived. No Standard mapping or S4 hardware was touched.
Local log: `~/Documents/djay601-magic-49v6rylr/cue-601.log`.

### djay 6.0.1 side-by-side pad-mode and cue-bank test

On paused Deck A, the isolated `D6 Pad Probe` reproduced the factory-style
pad-mode Note outputs on channel 5. Stems selection changed Hot Cue note 1
from 127 to 1 and Stems note 4 from 1 to 127; Hot Cue selection reversed
both. The operator saw no visible page change on the Stems command.
Both inputs worked at the reported hardware-mode level even though the
configuration editor showed only the Magic Cue toggle row.

With Hot Cue restored, the operator clicked Magic Cue Points on, then
attempted to turn it off. The operator later clarified that Magic Cue Points
came back on and required a second click to turn it off. No pad-mode Note
was emitted in the captured window. The Deck A root
output `turntable1.magicCuePointsActive` (channel 1 CC 32) and the
`toggleMagicCuePoints` embedded output (channel 1 CC 34) both reported:

| UI observation | CC 32 raw bytes | CC 34 raw bytes |
| --- | --- | --- |
| Initial off | `B0 20 00` | `B0 22 00` |
| Click on | `B0 20 7F` | `B0 22 7F` |
| First off attempt; UI came back on | `B0 20 7F` | `B0 22 7F` |

The second `127` is not evidence of incorrect feedback for a settled off
state. No final off transition was captured before the monitor exited.
This test verifies hardware pad-mode feedback and both Magic Cue on outputs,
but not a full white/cyan state cycle. The probe sent no Magic Cue command;
the cause of the UI returning to on is unknown. The operator reported turning
Magic Cue Points off again. The probe exited normally, and only the matching
test mapping was archived. Standard and hardware were untouched.
Local evidence: `~/Documents/djay6-pad-trial-dbouxelz/pad.log` and the
adjacent `installed-retained.djayMidiMapping`.

In a receive-only retest with the same mapping, the operator reported that
enable needed two clicks to stay on, but disable worked on the first click
and stayed off. Both CCs started at zero; the subsequent capture contained
two pairs of `B0 20 7F` / `B0 22 7F` and no return to zero, including after
the confirmed settled off state. No MIDI commands were sent and no pad-mode
change was reported. This reproduces failure to report the settled off state,
independent of the earlier UI bounce. The probe exited normally; the
unchanged mapping was archived. Evidence: `~/Documents/djay6-pad-retest-j3n_msb1/pad.log`.

### December 4 UTC: Settings and mapped MIDI follow-up

On macOS, djay Pro 6.0.1 (build 72410), paused Deck A, with MIDI Out
enabled for the isolated D6 Pad Probe:

| Toggle path | Confirmed on (hex) | Confirmed off (hex) |
| --- | --- | --- |
| Settings → Magic Cue Points | `B0 20 7F`, `B0 22 7F` | `B0 20 00`, `B0 22 00` |
| Mapped `turntable1.toggleMagicCuePoints` | `B0 20 7F`, `B0 22 7F` | `B0 20 00`, `B0 22 00` |

CC 32 was the top-level `turntable1.magicCuePointsActive` output;
CC 34 was the toggle's embedded output. Each mapped toggle was Note 62
on/off on MIDI channel 1 (`90 3E 7F`, `80 3E 00`). The operator
confirmed both transitions stayed in the expected state. The below-pad
button was not retested; its earlier missing zero remains a separate
observation. The original on state was restored, the probe exited
normally, and the temporary mapping and capture were archived together
in `~/Documents/djay-magic-followup-ftmtyojm/`. No S4 traffic was sent.

### December 5 UTC: below-pad button retest

In an attended receive-only test on paused Deck A, MIDI Out was enabled for
the isolated D6 Pad Probe. The initial Magic Cue state was on. The operator
turned it off and back on using the on-screen button below the pads, and
confirmed that each state held and the Settings switch followed both changes.

| Observation | CC 32 raw bytes | CC 34 raw bytes |
| --- | --- | --- |
| Initial on snapshot | `B0 20 7F` | `B0 22 7F` |
| Below-pad button off | `B0 20 00` | `B0 22 00` |
| Below-pad button on | `B0 20 7F` | `B0 22 7F` |

The probe sent no MIDI commands and exited normally. This successful cycle
did not reproduce the earlier missing-off feedback; it does not explain or
invalidate that observation. The djay version was not independently checked
in this retest. The task-owned temporary capture is
`/tmp/djay6-magic-probe.gACLvo/capture.log`; it is not durable evidence.

### December 10 UTC: missing off feedback reproduced on Deck B

The operator's Dev 03 MIDI capture showed `B1 75 7F` when Magic Cue turned
on, but no `B1 75 00` when the bank returned to regular Hot Cues. An
isolated virtual MIDI probe then replayed the same Deck B toggle
(`91 4C 7F`, `81 4C 00`) with a second feedback route attached directly
to the toggle:

| Observation | Top-level CC 117 | Embedded CC 119 |
| --- | --- | --- |
| Mapping attachment | `B1 75 00` | `B1 77 00` |
| First toggle | `B1 75 7F` | `B1 77 7F` |
| Second toggle, regular Hot Cues confirmed by operator | No update | No update |

The second toggle switched the bank, but neither route reported off.
The probe exited normally and did not open the S4. This reproduces the
missing feedback outside the bridge; it does not establish that every
deck or toggle path is affected. Pad Note Offs are not bank-state
feedback. The production mapping and lamp logic were not changed.

## Deck A REC + pad 1, ordinary cues

With the operator confirming muted playback away from an existing practice
cue and Magic Cue Points off, one simulated REC + pad chord sent note 41
on/off, with REC released before pad release. Channel 1 CC 33 asserted 127
and later returned to zero. That confirms queued-state feedback and shows
the chord releases did not immediately clear it. It does not by itself
prove where the playhead landed or why the queued state cleared. The
operator saw djay wait, then jump to cue 1, confirming execution for
this ordinary cue.

With the operator confirming Magic Cue Points enabled and the deck ready,
the same REC + pad 1 chord again produced CC 33 values 127 then 0.
The operator confirmed that the playhead waited and jumped to the visible
Magic Cue section on pad 1. The destination is based on that observation,
not inferred from the MIDI feedback.

## Deck A REC + PLAY

With muted playback running, one simulated REC + PLAY chord sent note 44
on/off. The operator observed djay wait, then pause. This verifies scheduled
pause, not scheduled start, cancellation, or dedicated transport feedback.

## Named Mixer FX

The operator reported a populated test mapping after restarting djay and
confirmed Filter on decks A–D before the trial. The simulated Echo hold
sent nothing on press, sent note 75 for Deck B on the ON chord, and sent
nothing on release. The operator reported that Deck B remained on Filter.
The probe then sent note 61 as a separate global Tape Echo control; the
operator confirmed all four decks stayed on Filter. The operator also
reported that Tape Echo was not an option in the current Filter FX menu.
CoreMIDI accepted both sends and the isolated sender exited normally.
Neither result establishes whether named recall works with an available
effect. For the next trial, bundled Denon SC LIVE 2, SC LIVE 4, and Prime4
Control Surface presets use `FilterFXFilterEcho` for global named recall.
This is distinct from the original trial's `FilterFXTapeEcho`.

The corrected `S4EchoProbe` mapping used `FilterFXFilterEcho` for Echo FX and
`FilterFXFilter` for plain Filter. From all Filter, global Echo switched
all four decks to Echo FX. A Filter + Deck B ON chord changed B only.
After a global Filter reset, Echo + Deck B ON changed B only to Echo FX.
The operator confirmed each deck result. The log shows one deck-specific
note per chord and no MIDI on the chord's press or release. The separate
Next FX positive control was unnecessary. A final global Filter command
restored Filter on all four decks, as confirmed by the operator. The
probe exited normally. All trial senders were stopped. The three installed
probe mappings were checked against their packaged copies and then moved
out of djay's mappings folder into a private reversible archive
(`~/Documents/djay6-trial-mappings-1vj13tak`). Standard was not changed.
The operator confirmed restoration of Deck A's cue-bank, track, and audio
settings.
