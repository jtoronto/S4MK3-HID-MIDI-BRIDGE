# Djay session1 MIDI comparison

This is an isolated, exploratory comparison, not the S4 bridge mapping.
Do not run the live tool or import its mapping until you are ready to perform
the attended experiment. The offline commands below do not open MIDI ports.

## Prepare offline

From the repository root:

```sh
dist/djay-session1/djay-session1-midi --self-test
dist/djay-session1/djay-session1-midi --generate-mapping
```

The second command prints a fresh path in the system temporary directory.
Save that exact path: it is the mapping for this run. The tool uses exclusive
creation and will not overwrite an existing file. Generation does not install
or import it. The source is `tools/djay-session1/midi.rs`.

## Attended comparison

1. Preserve your existing Djay controller mappings. Start a terminal log:

   ```sh
   set -o pipefail
   dist/djay-session1/djay-session1-midi --live 2>&1 | tee /tmp/djay-session1-midi.log
   ```

   This creates only a virtual MIDI source and destination, both named
   `Djay Session1 MIDI Comparison`; it does not open the controller or connect
   to existing ports. Use a different log path if that file already contains
   evidence you want to keep: `tee` overwrites its output file.
2. In Djay's MIDI device settings, import the temporary `.djayMidiMapping`
   printed above and select it for the matching virtual endpoint. Confirm the
   matching MIDI input and output are enabled if Djay presents those options.
   Do not replace or edit your normal mapping.
3. Load suitable tracks on decks A and B. Observe the filter FX selection in
   Djay and run the matrix below, recording each visible change and any MIDI
   feedback. Type each command followed by Return in the live tool.
4. Type `quit` and press Return. A nonzero exit or a reported queue overflow
   means the capture is incomplete. Save the terminal log and the generated
   mapping alongside the corresponding OSC log.
5. In Djay, remove only the imported session1 mapping, restore the previously
   selected mapping if needed, and verify its selection. Quit the tool if it is
   still running. Delete only the temporary mapping and log files from this run
   when no longer needed; never delete or overwrite your normal mapping.

## Matrix

Run these separately while watching the selected filter FX for the stated
target. Reset to a known visible selection between comparisons as needed.

| Target | Next | Previous | Plain filter |
| --- | --- | --- | --- |
| Mixer/global | `mixer next` | `mixer previous` | `mixer plain` |
| Deck A / turntable1 | `a next` | `a previous` | `a plain` |
| Deck B / turntable2 | `b next` | `b previous` | `b plain` |

Each command sends a note-on with velocity 127 followed by the same note-on
with velocity 0, on MIDI channel 1. Mixer notes are 0-2, A notes 3-5, and B
notes 6-8, in the order shown. Mixer plain uses `mixer.filterFXSelect` with
`actionParameter=FilterFXFilter`; A and B plain use their respective
`filterFXSelectFilter` actions. Mixer commands are global candidates, not
independently deck-addressed.

The two exploratory output entries request
`turntable1.effects.filter.isDefaultFilter` and
`turntable2.effects.filter.isDefaultFilter` on channel 1 CC 32 and 33.
All received bytes are logged, including messages outside those addresses.
Absence of feedback does not establish absence of a state change.

## Correlation and limits

`RECV unix_ns` is sampled in the MIDI callback; `midir_timestamp` is the
separate backend timestamp and is not Unix time. Each `SEND` line reports
`unix_ns` immediately before and after the MIDI send call and its raw bytes.
These Unix epoch nanoseconds use the same realtime clock basis as the OSC log's
`unix_ns`, so compare those fields directly; clock adjustments can still affect
wall-clock differences. Callback and send timestamps do not measure when Djay
internally processed an event.

The next/previous action names are preset-derived candidates, not confirmed by
Djay 6.0 metadata. The output state paths and their MIDI feedback delivery are
also exploratory: generating a valid plist does not prove Djay accepts those
bindings, emits those outputs, or performs any action. The offline self-test
checks serialization, routing, and queue saturation without opening MIDI; it
does not test Djay, virtual ports, physical controls, or audio.
