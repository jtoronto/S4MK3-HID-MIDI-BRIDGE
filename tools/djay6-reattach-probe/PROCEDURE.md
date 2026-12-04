# djay mapping reattachment probe

This attended software-only experiment checks whether djay reattaches the
correct mapping when two virtual MIDI devices appear in turn. `S4AttachA`
and `S4AttachB` each send the same channel 1 note 60 on/off on `send`.
A's mapping selects Deck A Filter; B's selects Deck A Echo FX. The probe
does not receive feedback. Deck B per-deck selection of these parameters was
previously observed; Deck A and reattachment remain to be tested.

## Offline preparation

From the repository root:

```sh
bash -n tools/djay6-reattach-probe/build.sh
bash tools/djay6-reattach-probe/build.sh
dist/djay6-reattach-probe/djay6-reattach-probe --self-test
plutil -lint dist/djay6-reattach-probe/*.djayMidiMapping
```

The build refuses an existing output directory; pass a fresh output path as
its argument for another build. None of these commands opens MIDI or djay.

## Attended trial

Do not start until the operator is watching. Stop the production bridge,
disconnect the controller, mute audio and leave decks paused. Record the djay
version, existing mapping selections, and visible Deck A-D Mixer FX. Preserve
all existing mappings. The oracle is the actual Mixer FX name displayed for
each deck in djay, not probe output or assumed state. If independent deck
readback is unavailable, record the result as inconclusive.

Run commands from the repository root; type `quit` in the active probe terminal
and wait for it to exit before starting the next device. Never run both at
once. The probe refuses a concurrent instance and checks for either endpoint.

1. Start `dist/djay6-reattach-probe/djay6-reattach-probe --live a`.
   Import `dist/djay6-reattach-probe/S4AttachA.djayMidiMapping` into djay,
   enable input `S4AttachA`, and select its matching mapping. In djay set
   Deck A visibly to Echo FX; record all deck names. Type `send`. Record all
   deck names: A should change to Filter and B-D should remain unchanged.
2. Quit A and start `dist/djay6-reattach-probe/djay6-reattach-probe --live b`.
   Import `dist/djay6-reattach-probe/S4AttachB.djayMidiMapping`, enable
   `S4AttachB`, and select its matching mapping. Set A visibly to Filter;
   record all decks. Type `send`: A should change to Echo FX, B-D unchanged.
   These initial selections establish the two device-to-mapping bindings.
3. Quit B and start A again. **Do not reselect or reimport either mapping
   from this point onward.** Set A visibly to Echo FX, record all decks,
   type `send`, and record all decks. Expected: A Filter, B-D unchanged.
4. Quit A; start B. Set A visibly to Filter, record all decks, type `send`,
   and record all decks. Expected: A Echo FX, B-D unchanged. Quit B; start
   A; set A visibly to Echo FX, record, type `send`, and record. Expected:
   A Filter, B-D unchanged. This is the A -> B -> A reattachment sequence.
5. Quit A and quit djay. Restart djay, then start A, without reselecting any
   mapping. Set A visibly to Echo FX, record all decks, type `send`, and
   record. Expected: A Filter only. Quit A, start B, set A visibly to
   Filter, record, type `send`, and record. Expected: A Echo FX only. Quit
   B, start A, set A visibly to Echo FX, record, type `send`, and record.
   Expected: A Filter only. If djay requires reselecting, do not do so;
   record the failure or ambiguity instead.
6. Quit the probe. Remove only the two imported probe mappings, restore
   prior mapping selections, deck FX and audio settings, and reconnect the
   controller only after the trial. Record unexpected changes, no response,
   and any missing UI oracle. `TX` means CoreMIDI accepted the event list;
   it does not prove djay acted or selected the intended mapping.
