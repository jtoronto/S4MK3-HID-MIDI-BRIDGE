# djay 6 profiles and controls — design draft

December 2, 2026. This records the design discussion and its verification
limits. It is not an implementation or release plan.

## Profiles and compatibility

- Freeze the existing control layout as **Djay 5**. Keep its current MIDI
  device identity and installed mapping name so existing users do not need
  to reimport it. Prefix new layouts with **Djay 6**, with a descriptive
  suffix such as **Djay 6 — Mixer FX**. These are profile labels, not minimum
  or maximum djay versions.
- If different layouts need different mappings, prefer one stable virtual
  MIDI device per profile so users can switch from the bridge rather than
  reselect a mapping in djay. The macOS probe verified that djay reattached
  each mapping through A → B → A before and after restarting djay. Only one
  endpoint was present at a time. The immediate first note after restart
  was inconclusive; a delayed retry worked. Switch profiles with the bridge
  stopped in the first prototype, and do not equate endpoint creation with
  djay readiness.

## LOOP/MOVE and screen feedback

- Keep the existing physical controls. With Beat Jump set to **Loop Size**,
  djay already makes MOVE follow LOOP; a fixed Beat Jump value preserves
  independent sizing. The user verified both the physical playhead jump with
  looping off and movement of an active loop. Neither a separate mapping nor
  OSC is required for the controls.
- The **MOVE** tile shows djay's actual Beat Jump setting: a number, **Phrase**,
  or **Loop Size**. Do not replace **Loop Size** with the current loop length.
  MIDI feedback for 128, Phrase, and Loop Size was verified; the candidate
  flags for 1/32 and 1/16 did not assert.
- The **LOOP** tile shows the active length from MIDI, or the selected
  inactive length when OSC reports it (for example, `8` on a dark tile).
  Green indicates an active loop. With no
  inactive length observed, show `Off` rather than guess. A late OSC listener
  has not reliably received initial loop state; missing display feedback must
  not block MOVE.
- A preference to start in **Loop Size** remains optional. Preserve djay's
  current selection by default; automatic restoration on profile switch has
  not been decided.

## Mixer FX and Instant FX layout

The four numbered FX buttons and **Filter** are five assignable buttons.
Each can recall a named Mixer FX or fire an Instant FX slot. Users can mix
both types and reassign buttons during use. Filter is not a hardwired reset.

| Gesture | Behavior |
|---|---|
| Tap a Mixer FX button | Assign its effect to all decks, replacing existing per-deck assignments. This does not move filter knobs. |
| Hold a Mixer FX button and tap a deck's ON | Assign the held effect to that deck only. The initial press must not apply it globally, and releasing a used chord must not apply it globally either. |
| Shift + deck ON | Toggle that deck's Instant FX arm state without changing its Mixer FX or filter position. |
| Press an Instant FX button | Toggle its configured slot on the decks armed at press time. Release does not stop the effect. MIDI note-off still goes to the original press targets even if arming changes. No armed decks means no effect, not all decks. |
| Shift + any of the five FX buttons | Open that button's assignment menu on the Shift side, without firing an effect. Turn MOVE to scroll, press LOOP to confirm, or press MOVE to cancel. The menu shows the current assignment separately from the highlighted choice. The new binding applies on its next press; it does not change a deck's current effect or retarget an effect already held. |

In normal use each deck's ON LED shows the color of that deck's assigned
Mixer FX. While Shift is held, ON LEDs show Instant FX arm states instead.
A Mixer FX button is dim at rest and bright when globally selected. An
Instant FX button should indicate confirmed effect activity, not merely
whether a deck is armed or the button is held.

The assignment menu offers **Mixer FX → effect name** and **Instant FX →
Slot 1, Slot 2, …**. Use a verified list of Mixer FX names. Keep user-defined
Instant FX slots numbered unless reliable names become available. Put the
displaced Stems EQ toggle in the screen menu initially; leave a faster
shortcut open if needed. Exact menu navigation, LED colors for arm states,
and global selection indication after per-deck overrides remain open.
Resonance is a candidate menu setting, not part of the first FX gesture
prototype.

## Magic Cue Points and Pre-triggering

- Pressing **HOTCUE** from another pad page enters Hotcue mode. Pressing it
  when Hotcue mode is already selected toggles ordinary cues and Magic Cue
  Points; no timed double-tap. Keep the existing eight pad bindings and
  pad colors. The user verified that changing the bank in djay already
  updates the physical S4 pads and their cue targets.
- `toggleMagicCuePoints` worked on Deck A in the virtual MIDI trial. The
  proposed white/cyan bank indicator is **not a blocker**: the tested
  `magicCuePointsActive` outputs on 6.0.1 did not clear after a confirmed
  off transition, even though separate hardware pad-mode feedback worked.
  The issue was reported to Algoriddim. Defer the bank-specific LED rather
  than infer state from a button press.
- In **Djay 6**, hold **REC** and press a hotcue pad or **PLAY** to queue that
  cue or Play/Pause in djay. REC alone sends nothing; releasing REC must not
  cancel a scheduled action. Keep **Shift + pad** as clear and keep the
  existing `recordSample` binding in **Djay 5**.
- The Deck A probe confirmed `scheduleCuePoint1` schedules the visible cue
  in both banks and reports queued/cleared state over MIDI.
  `playPauseScheduled` verified scheduled pause. Scheduled start,
  cancellation, ordinary PLAY regression, and physical gesture/LED
  acceptance remain open. Leave scheduled loops, stems, and section
  chains out of the first pass.

## What to prove next

The first physical macOS prototype includes both LOOP/MOVE screen updates.
The feedback sources have already been exercised live; acceptance is about
the rendered S4 tiles and independence from OSC, not repeating those probes:

- **MOVE:** select `128`, `Phrase`, and `Loop Size` in djay and check that
  the addressed deck's tile shows each MIDI-reported setting. In `Loop Size`
  mode, turn LOOP and verify that MOVE still says `Loop Size`, not the
  changing length. A setting with no verified flag stays unknown.
- **LOOP:** with looping off and OSC enabled, change the selected length in
  djay and confirm that only the addressed deck updates (for example, from
  `4` to `8` on a dark tile). Engage a loop and check the active length from
  MIDI; exit and show the selected inactive length only when known.
- **No OSC:** check a fresh start before a length is reported, and a run
  with OSC disabled. The inactive LOOP tile shows `Off`; MOVE's MIDI labels
  and ordinary LOOP/MOVE controls still work. Do not require an OSC
  snapshot to start using the controls.

- The corrected probe verified global Echo FX and Filter recall and
  Deck B-only recall in both directions. A used chord emitted no global
  command on release. Expand testing to the physical gestures and other
  deck routes; do not infer support for every effect from Echo FX and Filter.
- Then test Shift+ON arming, empty target sets, two presses to toggle the
  effect on and off on the same armed deck, and MIDI note-off ownership
  after rearming. Verify LED and screen behavior separately from command
  delivery.

Evidence: [djay 6 OSC/MIDI session](../../validation/feedback/djay-6-session1-2026-12-01.md),
[LOOP/MOVE spike](../../validation/feedback/loop-move-spike-2026-12-02.md), and
[mapping reattachment trial](../../validation/feedback/djay-6-mapping-reattachment-2026-12-02.md).

## Prepared macOS probes

These standalone probes use typed commands in place of S4 input. They
passed offline checks and were exercised in attended djay trials; see the
[cue and Mixer FX validation notes](../../validation/feedback/djay-6-cue-fx-trial-2026-12-02.md)
for the observed results and limits.

1. [Magic Cue Points and REC procedure](../../../tools/djay6-cue-probe/PROCEDURE.md).
   The local package at `dist/djay6-cue-probe/` includes the binary and its
   isolated mapping. Check the cue-bank toggle and MIDI feedback first, then
   pre-trigger a single cue and test scheduled Play/Pause. The white/cyan
   output is a diagnostic readout, not an S4 LED write.
2. [Named Mixer FX and deck chord procedure](../../../tools/djay6-mixer-fx-echo-probe/PROCEDURE.md).
   Use the corrected local package at `dist/djay6-mixer-fx-echo-probe/`.
   It selects Echo FX (`FilterFXFilterEcho`), not the legacy Tape Echo
   parameter that did not work in the first trial. Read back the actual
   effect on each deck; a successful MIDI send is not proof of recall.

Test one temporary mapping at a time. Preserve the Djay 5 mapping and
restore test settings when finished. Physical gesture and LED acceptance,
profile switching, and Instant FX arming remain separate tests.
