# Session 1: djay 6 Filter FX, inactive loop length, late listener

Attended macOS experiment, not a validation result. No controller required.
Use paused practice tracks, no performance in progress, S4 disconnected and
production bridge stopped. Do not use the normal S4 mapping for this session.
Record original OSC settings, deck state, resonance and effect selections so
they can be restored. Raw OSC logs may contain track metadata; keep them local.

## Listener-first reference

From the repository root in Terminal:

```sh
RUN=$(mktemp -d "$HOME/Documents/djay-session1.XXXXXX")
printf 'Evidence: %s\n' "$RUN"
dist/djay-session1/osc "$RUN/listener-first.jsonl"
```

With the listener ready, open djay Pro > Settings > Advanced. Set OSC target
to `127.0.0.1`, destination port **19100**, djay receive port **19101**, and
start OSC sending. If another tool owns the settings or port, stop rather
than disrupting it. Record version/build, deck labels and initial UI values
with `mark TEXT` in the recorder terminal. Type `dump` for a reference
snapshot. If there is no traffic, check the direction of the ports before
interpreting anything as missing.

## Filter FX

1. Mark each gesture **before** performing it, and mark what the UI showed
   afterward (e.g. `mark B type before=Filter target=Echo`).
2. Leave A on plain Filter; change B alone to two distinct named Filter FX,
   then return to plain Filter. Repeat a change on A with B untouched.
3. On B hold the type fixed and sweep left, center, right, center. Then hold
   position fixed and change only resonance to two distinguishable values.
   Record whether the UI changes globally or per deck. Do not assume a
   numeric identifier means a particular effect until it repeats.
4. Follow [isolated MIDI comparison](../../../tools/djay-session1/MIDI.md)
   in a second terminal. Repeat the selector changes via the temporary
   mapping. Keep both logs. A sent MIDI command is not returned feedback.

## Loop length while off

Pause A and B; both loops OFF. Give B a distinct length (e.g. 2 beats).
Mark and select A lengths 4, 8, 16 in sequence. Activate then exit A's
16-beat loop. Change **beat-jump**, not loop length; record both visible
values. Check `/djay/turntable1/loop/beats` against A each time and check B
did not follow. An active-loop-only transition does not establish off-state
feedback.

## True late start

Leave A and B with different lengths and filter types. Record their exact
visible values. Type `quit` in the OSC terminal. With djay still sending but
no listener present, change B's loop length and Filter FX. Write down these
two new values. Do not touch a control again until after the following:

```sh
dist/djay-session1/osc "$RUN/late-start.jsonl"
```

Observe an undisturbed five-second interval; type `mark before dump`, then
`dump`. Observe another five seconds. Mark the expected UI values. Only
then touch one field at a time if needed to distinguish change-only reports.
A new log/process avoids mistaking cached values for recovered state.
`reset` is a recorder-local operation, not a djay or MIDI refresh.

## Record the decision and restore

For each of loaded, playing, selected loop length, loop active, filter type,
sweep, resonance and regular FX type/active, record: **deck | visible value |
OSC address/type/value | MIDI RX if observed | before dump / after dump /
touch only / not observed**. Retain the marker or timestamp. Distinguish
no change on a control deck from an explicit state report; distinguish
missing from zero. Classify the untapped late-start fields separately from
those edited during the test. Do not infer motor authorization or Windows
startup behavior from this experiment.

Type `quit`, stop the temporary MIDI helper per its instructions, restore
original OSC settings and deck controls, and remove only the temporary
test mapping if installed. Keep the evidence directory for comparison.
