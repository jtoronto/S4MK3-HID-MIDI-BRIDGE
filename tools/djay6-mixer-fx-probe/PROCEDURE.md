# Mixer FX virtual probe

This software-only probe simulates button edges with typed commands; it does
not connect to the S4 or intercept its buttons. `press` sends nothing; an
unused `release` sends one global selection. `on a` through `on d` while
held sends one selection for that deck; the subsequent release sends nothing.
Several `on` commands in one hold select only those decks. This is not a
production mapping or proof of physical gesture handling.

Installed `MidiModelMetadata.plist` declares `mixer.filterFXSelect` and
`turntable.filterFXSelect` as button actions with an Effect Name parameter.
Shipped Pioneer DDJ-800 mapping uses the global parameters
`FilterFXTapeEcho` and `FilterFXFilter`; the probe applies those same values
to per-deck selectors as a hypothesis, not a demonstrated contract.
Plain Filter and Tape Echo may behave differently or be rejected by Djay.

## Offline preparation

From the repository root:

```sh
bash tools/djay6-mixer-fx-probe/build.sh
dist/djay6-mixer-fx-probe/djay6-mixer-fx-probe --self-test
dist/djay6-mixer-fx-probe/djay6-mixer-fx-probe --help
plutil -lint 'dist/djay6-mixer-fx-probe/Mixer FX Probe.djayMidiMapping'
```

The build refuses to replace an existing output directory. Supply a fresh
directory as its argument for another copy. These commands do not open MIDI.

## Attended software-only trial

Do not start until the operator is watching. Stop the production bridge,
disconnect the S4, and use paused practice decks with audio muted. Note the
Djay version and initial effect on each of decks A-D. Do not run the probe
against a performance session.

1. From the repository root start
   `dist/djay6-mixer-fx-probe/djay6-mixer-fx-probe --live`.
2. In a second terminal run
   `open -a 'djay Pro' 'dist/djay6-mixer-fx-probe/Mixer FX Probe.djayMidiMapping'`.
   Enable the **S4 MK3 Mixer FX Probe** MIDI input and its imported mapping.
3. Make all four decks' Mixer FX visible. For readback, inspect and record
   each deck's actual displayed Mixer FX name before and after every step;
   if the interface cannot expose all four independently, mark the result
   inconclusive rather than inferring it from the command or LEDs. This probe
   has no feedback receiver. A separate, already verified readback of each
   deck's `effects.filter.type` may supplement, not replace, the UI record.
4. Enter `press filter`. Confirm `NO MIDI` and check that none of A-D
   changed. Enter `release`; record the `TX` and each deck's displayed effect.
   Repeat with `press echo`, `release`. Each tap should select the named
   effect globally; verify all decks, not merely deck A.
5. Establish distinguishable deck states using Djay's UI, recording all four.
   Enter `press echo`, inspect all decks, then `on b`, inspect all decks,
   then `release` and inspect all decks again. Expected: no change on press,
   only B selects Tape Echo on `on b`, and no further change on release.
   Repeat with Filter on a different target and fresh known initial states.
   Optionally try each other deck and multiple targets during one hold.
6. Record rejections, no change, unexpected global changes, or ambiguous
   readback as such. `NO MIDI` is local routing evidence and `TX` means only
   CoreMIDI accepted the send; neither proves Djay applied the selection.
7. Enter `quit`, remove only this probe's imported mapping, and restore the
   original deck effects and audio settings.

All MIDI uses channel 1 note-on/off pairs. Global Filter/Echo use notes 60/61;
per-deck A-D Filter uses 70-73 and Echo uses 74-77. The mappings' deck
selectors and effect identity still require the attended readback above.
