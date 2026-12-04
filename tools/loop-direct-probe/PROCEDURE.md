# Direct loop-size skip probe

This isolated Deck A probe tests Djay's menu actions `skipBackwardLoop` and
`skipForwardLoop` directly. It does not select a beat-jump size, depend on
OSC, or change the existing LOOP/MOVE spike or production mapping. The action
names appear in the installed Djay MIDI mapping menu; their acceptance and
behavior with loop active and inactive are not established by offline tests.

## Offline preparation

From the repository root:

```sh
bash tools/loop-direct-probe/build.sh
dist/loop-direct-probe/loop-direct-probe --self-test
dist/loop-direct-probe/loop-direct-probe --help
plutil -lint 'dist/loop-direct-probe/Direct Loop Skip Probe.djayMidiMapping'
```

The build refuses an existing output directory. To build another copy, supply
a new path: `bash tools/loop-direct-probe/build.sh /path/to/new-directory`.
These commands do not open MIDI, HID, or a network socket.

## Attended software-only trial

Do not run this trial until the operator is watching. Stop the production
bridge, disconnect the S4, and load a paused practice track well away from
either end. Record Djay version and deck settings. In a terminal:

```sh
dist/loop-direct-probe/loop-direct-probe --live
```

In another terminal, import the isolated mapping:

```sh
open -a 'djay Pro' 'dist/loop-direct-probe/Direct Loop Skip Probe.djayMidiMapping'
```

Select and enable the **S4 MK3 Direct Loop Skip Probe** MIDI input in Djay.
With loop off, set a known loop size in Djay, record the paused playhead
position and grid, then enter `forward` and inspect the resulting position.
Re-cue and repeat with `back`. Repeat for several loop sizes, including a
fractional size. With a loop active, record both loop boundaries before and
after each direction, and compare the playhead and loop movement separately.
Change the loop size in Djay and repeat. Use a fresh baseline for each action.

Each command sends a single channel 1 note-on/off pair: backward note 60,
forward note 61. `TX` only confirms CoreMIDI accepted the send; it does not
prove mapping acceptance or movement. Record actual results, including no
movement or disagreement. There is no feedback, gating, OSC measurement, or
retry; missing observations must not be treated as zero or success. In
particular, whether direct loop actions work when a loop is inactive or move
an active loop rather than the playhead is an open question.

Enter `quit`, remove only this probe's imported mapping, and restore the
original deck settings. Do not modify the production or old spike mapping.
