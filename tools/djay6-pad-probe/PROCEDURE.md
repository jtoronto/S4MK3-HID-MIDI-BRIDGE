# Djay 6.0.1 pad feedback probe

Disposable virtual-MIDI Deck A experiment. It does not open the S4, control
the production bridge, or infer state from sent commands. Preserve existing
probe and normal mappings. Missing feedback is unknown, not an off state.

## Exact bindings

Channels here are one-based; plist `midiChannel` is zero-based.

| CLI | Input on channel 1 | Djay action |
| --- | --- | --- |
| `hotcue` | Note 60 on 127, off 0 | `turntable1.padModeHotCue` |
| `stems` | Note 61 on 127, off 0 | `turntable1.padModeUnmixer` |
| `magic` | Note 62 on 127, off 0 | `turntable1.toggleMagicCuePoints` |

Top-level output rows copied exactly from the installed djay 6.0.1 Numark
Party Mix III factory mapping: `controlType=control`, MIDI message type 1,
zero-based channel 4 (channel 5), min 1, max 127:

| State key | Note |
| --- | --- |
| `midiModel.turntable1.padModeIsHotCue` | 1 |
| `midiModel.turntable1.padModeIsUnmixer` | 4 |

For comparison the prior cue probe's top-level
`turntable1.magicCuePointsActive` output is channel 1 CC 32, min 0, max 127.
The Magic input also has a **candidate**, not verified, embedded output
dictionary `midiData=34, midiMessageType=3`, inheriting channel 1 from the
control. Factory mappings use this embedded-address form for other actions;
this does not establish that Magic emits it or that the channel is inherited.

RX logs show raw MIDI 1 status/data/value bytes in hexadecimal, UTC wall-clock
time, and CoreMIDI packet host timestamp. `94 01` and `94 04` are channel 5
note-ons; `84` note-offs may also appear. `B0 20` is CC 32, `B0 22` is CC 34.
Other received MIDI 1 messages are logged too. For non-MIDI-1 UMP, only the
first word and type are logged. Timestamps are observation times, not proof
of when Djay changed state. TX means CoreMIDI accepted the send, not that
Djay acted.

## Offline preparation

From the repository root:

```sh
bash tools/djay6-pad-probe/build.sh
dist/djay6-pad-probe/djay6-pad-probe --help
dist/djay6-pad-probe/djay6-pad-probe --self-test
plutil -lint 'dist/djay6-pad-probe/D6 Pad Probe.djayMidiMapping'
```

The build refuses to replace an existing output directory. These commands do
not open MIDI or run Djay. `--mapping PATH` also generates a mapping without
overwriting an existing file.

## Attended software-only test

Run only after the operator is watching. Stop the production bridge and
disconnect the S4. Use a practice track and record initial Deck A pad mode and
Magic state. The following commands are for the later attended test, not part
of offline preparation:

1. From the repository root run `dist/djay6-pad-probe/djay6-pad-probe --live`.
   It creates source and destination `D6 Pad Probe`.
2. Import `dist/djay6-pad-probe/D6 Pad Probe.djayMidiMapping` as a separate
   mapping in Djay 6.0.1, and enable its matching input and output. Do not
   replace the normal mapping.
3. Enter `hotcue`, then `stems`, then `hotcue`; after each, record visible mode
   and every RX line. Repeat and compare note 1 and note 4 values and edges.
4. Enter `magic` twice, recording each visible Magic state and all feedback,
   particularly CC 32 versus candidate CC 34. Also change mode and Magic in
   Djay directly and record whether feedback follows. Do not assume initial
   feedback will be sent.
5. Enter `quit`, remove only this probe's imported mapping, and restore the
   normal setup.

The mapping's presence, successful offline tests, and TX are not evidence
that Djay accepts the keys or emits any particular feedback.
