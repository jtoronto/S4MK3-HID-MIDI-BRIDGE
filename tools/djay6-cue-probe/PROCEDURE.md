# Djay 6 Magic Cue and scheduled cue probe

This is an isolated, virtual-MIDI-only Deck A experiment, not a bridge,
controller mapping replacement, or implementation of physical controls.
Only visible cue pad 1/9 and Play are modeled. It does not select a cue bank,
read physical buttons, provide hardware LEDs, or determine when Djay will
execute a scheduled action. The first `hotcue` selects the modeled mode;
another `hotcue` sends the Magic Cue toggle. `other` leaves the mode.
Normal pad 1 retains `cueOrJumpIfAlreadySet1`; Shift+pad sends
`clearCuePoint1`, including when REC is held. REC is only a momentary
modifier: it sends nothing on either edge. REC+pad sends
`scheduleCuePoint1`; REC+play sends `playPauseScheduled`. Each release
belongs to its original press even if modifiers change.

The Magic Cue oracle starts unknown. Only received channel 1 CC 32 feedback
prints WHITE for zero or CYAN for nonzero; sending a toggle does not assert
state. CC 33 reports scheduled-cue state. Neither a generated output entry nor
the absence of feedback proves Djay will accept or emit it; no startup refresh
is promised. Play's declared action has no dedicated scheduled-play state here.

## Offline build and checks

From the repository root:

```sh
bash tools/djay6-cue-probe/build.sh
dist/djay6-cue-probe/djay6-cue-probe --self-test
dist/djay6-cue-probe/djay6-cue-probe --help
plutil -lint 'dist/djay6-cue-probe/Djay 6 Cue Probe.djayMidiMapping'
```

The build refuses an existing output directory; preserve it before rebuilding.
These commands do not open MIDI or run Djay.

## Attended software-only experiment

Run only when the operator is watching. Stop the production bridge, disconnect
the S4, and use a practice track with disposable cue points. Record the Djay
version and initial Magic Cue and cue-pad state. Clear cue 1 only if acceptable:
the Shift test is destructive to that cue.

1. Start `dist/djay6-cue-probe/djay6-cue-probe --live` in a terminal. It
   creates a virtual MIDI source and destination named `Djay 6 Cue Probe`.
2. Import `dist/djay6-cue-probe/Djay 6 Cue Probe.djayMidiMapping` into Djay;
   enable its matching virtual MIDI input and output. Preserve the normal
   mapping; do not replace it. Load a practice track on Deck A.
3. Enter `hotcue`, then `hotcue`. Observe Djay's Magic Cue state and any
   WHITE/CYAN feedback. Repeat the second `hotcue` and record both results.
   No feedback means unknown, not white or cyan.
4. With cue pad 1 visible, enter `pad1 down`, `pad1 up`; observe ordinary
   cue/set behavior. Establish a known cue and playback/quantization baseline.
   Enter `rec down`, `pad1 down`, `rec up`, `pad1 up`; observe whether and
   when cue 1 is pre-triggered, and record CC 33 and visible indication.
5. Establish a fresh playback baseline. Enter `rec down`, `play down`,
   `rec up`, `play up`; observe whether and when scheduled play/pause occurs.
   Entering `rec down`, `rec up` alone must show no TX.
6. To test clearing the disposable cue, enter `shift down`, `pad1 down`,
   `shift up`, `pad1 up`; inspect cue 1. This intentionally clears it if Djay
   accepts the mapping.
7. Enter `quit`; remove only this probe's imported mapping, restore the normal
   mapping and deck settings, and reconnect the controller when appropriate.

The installed `MidiModelMetadata.plist` declares `toggleMagicCuePoints` as a
toggle referencing `magicCuePointsActive`; `scheduleCuePoint1` is a button
action labeled Pre-Trigger Cue 1 / 9 and references
`cuePointPadIsScheduled1` for blinking; `playPauseScheduled` is a toggle
labeled Pre-Trigger Play / Pause. These are declarations, not proof of actual
execution, scheduling rules, output delivery, or LED behavior. Record actual
observations, including missing feedback and failures. TX only means CoreMIDI
accepted a send.
