# Mixer FX Echo virtual probe

This isolated software-only probe simulates button edges by typed commands.
It neither reads the S4 nor changes production mappings. The virtual source
and mapping are named `S4EchoProbe` (11 ASCII characters). The `--live`
command disables stdout buffering so output also appears promptly when piped.

The installed Denon SC LIVE 4, SC LIVE 2, and Prime4 Control Surface mappings
bind `mixer.filterFXSelect` with `FilterFXFilterEcho`. This is the candidate
for the UI's Echo FX. `FilterFXFilter` is the plain Filter candidate. Both
global selections and the application of these parameters to per-deck
`turntableN.filterFXSelect` require live verification. The user reported the
older, different `FilterFXTapeEcho` did nothing globally or per deck.

`next a` is a separate positive control using
`turntable1.filterFXSelectNext`, not a fallback for the named effect. A prior
session observed A change from Filter to Vocalpass on A next, but duplicate
endpoints limited attribution (see
`docs/validation/feedback/djay-6-session1-2026-12-01.md`). It does not prove
the new mapping works. The next selection is not guaranteed to be Echo FX.

## Offline build

From the repository root:

```sh
bash -n tools/djay6-mixer-fx-echo-probe/build.sh
bash tools/djay6-mixer-fx-echo-probe/build.sh
dist/djay6-mixer-fx-echo-probe/djay6-mixer-fx-echo-probe --self-test
plutil -lint 'dist/djay6-mixer-fx-echo-probe/Mixer FX Echo Probe.djayMidiMapping'
```

The build refuses an existing output directory; supply a fresh output path as
its argument for another copy. Offline commands do not open MIDI or Djay.

## Attended software-only trial

Do not start until the operator is watching. Stop the production bridge,
disconnect the S4, mute audio, and use paused practice decks. Record the Djay
version and each deck's visible Mixer FX. Preserve existing mappings.

1. Start `dist/djay6-mixer-fx-echo-probe/djay6-mixer-fx-echo-probe --live`.
   In another terminal run
   `open -a 'djay Pro' 'dist/djay6-mixer-fx-echo-probe/Mixer FX Echo Probe.djayMidiMapping'`.
   Enable the `S4EchoProbe` MIDI input and select its imported mapping. Do
   not start another instance with the same endpoint name.
2. Display and record each deck's actual Mixer FX name before and after each
   action. The probe has no feedback receiver. If independent A-D readback
   is unavailable, mark global or isolation conclusions inconclusive; do not
   infer them from logs, button presses, or LEDs.
3. With known baseline states, type `press filter`, inspect all decks, then
   `release` and record all four. Repeat with `press echo`, `release`.
   Press should produce `NO MIDI`; release should send the global selection.
   Compare all displayed names, including whether Echo FX appears.
4. Establish different known deck states in Djay. Type `press echo`, inspect
   all decks; type `on b`, inspect all decks; then `release`, inspect again.
   Expected: no MIDI on press or release, and only B selects Echo FX on
   `on b`. Repeat with `press filter` and another deck, from known states.
   Each `on` in a hold targets only the named deck; a used release never
   sends a global selection.
5. If direct selection fails, release any held effect, record Deck A's current
   visible FX, then type `next a` and record A and the other decks again.
   This independently sends the previously observed A next action. A visible
   change supports that the input and this control work; it does not validate
   named selection. No change leaves routing, mapping, and action acceptance
   unresolved. Reset states in the UI before any further comparison.
6. Record no change, unexpected global changes, and ambiguous results.
   `TX` confirms only CoreMIDI accepted a send, not a Djay action. Type
   `quit`, remove only this probe's imported mapping, and restore the
   previous deck effects and audio settings.

MIDI uses channel 1 note-on/off pairs: global Filter/Echo 60/61; Filter
A-D 70-73; Echo A-D 74-77; Deck A next 90.
