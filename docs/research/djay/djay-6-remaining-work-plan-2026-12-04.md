# Djay 6 remaining work plan

December 4, 2026. This is a plan, not implementation authorization or release
scope. Develop and accept the feature set in macOS Direct HID first. Preserve
the Djay 5 profile, endpoint, mappings, and controls. Do not start NI-Bridge
parity until the Direct HID feature set is settled.

## Design rule: profiles and controller modes are independent

- **Profile (Djay 5 / Djay 6):** selects the control layout, djay mapping
  and MIDI endpoint, and profile-specific settings and feedback behavior.
- **Controller mode (Direct HID / NI-Bridge):** selects how the bridge talks
  to the S4, including screen and motor ownership. It does not choose a djay
  profile.

Expose these as separate choices. Switching controller mode must preserve
the selected profile, its MIDI identity and mapping, and saved assignments.
Switching profiles must preserve the controller mode. Keep the existing
Djay 5 mapping and endpoint unchanged. Until a combination is supported,
make that limitation explicit rather than silently switching profiles.
Direct HID first is the implementation and test order, not a permanent
restriction on Djay 6.

## 1. On-controller Settings

- **Open:** A+C opens Settings on the left screen; B+D opens it on the right.
  Target the deck visible on that side when the menu opens. Show its letter
  so there is no ambiguity about which deck will change.
- **Navigate:** Reuse the assignment-menu convention: turn MOVE to highlight,
  press LOOP to select, and press MOVE to go back or close at the root.
  Route menu gestures locally; do not also move loops or change FX assignments.
- **Stems EQ:** Put the on/off toggle at the root for the targeted deck. Use
  the existing native EQ-mode action and MIDI feedback; show the confirmed
  state, not the last button press. Opening or closing Settings changes no
  software setting.
- **Filter Resonance:** Select it directly under the non-selectable **Global**
  heading on the Settings root to open the value editor.
  Use one continuous **0–127** MIDI value, shared by both sides. Show a
  horizontal bar filled to `value / 127`, with a position indicator and a
  whole-percent readout (`round(100 × value / 127)`). Label fixed ticks
  **Low**, **Med.**, and **High** at djay's measured preset values, not at
  evenly spaced positions. These are reference marks, not snap points or
  preset selectors. Receive-only mapping attachment captures with the
  corresponding djay presets selected measured **Low `38` (30%)**,
  **Med. `64` (50%)**, and **High `102` (80%)** on djay Pro 6.0.1.
  Keep the bar adjustable above High, all the way to 100%.
  Initialize the gauge from the first `mixer.filterResonance` MIDI output after mapping attachment;
  until then, show the value as unknown. Turn MOVE to edit a candidate, press
  LOOP to apply it, or press MOVE to back out without writing. Use the MIDI
  reply, not the sent value, to update the last reported value.
  The attended probe received `102` with **High** selected at attachment and
  `37` after reattaching with **Custom 37**. MIDI writes set Custom and return
  the numeric value; the number does not identify a named preset. Changes
  made in djay Settings did not emit an update in the probe. The display may
  therefore remain at the last reported value until a new report arrives.
  This is an accepted limitation, not an implementation blocker.

Acceptance: confirm both chords and normal single deck-switch gestures on the
S4; the chord must not switch decks as a side effect. Test both press/release
orders, predictable focus when another menu is open, cancel/back with no
settings change, and correct Stems EQ targeting on A–D. For resonance, confirm
initial display from an existing named preset and a Custom value, numeric
apply and readback from either side, and that opening or canceling writes
nothing. Check the 0%, 50% (`64`), and 100% readouts, the placement of
measured preset ticks, and that adjustment does not snap to them. Do not
require live readback of changes made in djay Settings.

## 2. Instant FX feedback

In normal use, an active Instant FX lights **only its affected deck ON
buttons orange**, using confirmed djay feedback. Return each ON light to
its Mixer FX slot color and enabled brightness after the last active
Instant FX on that deck stops. While Shift is held, keep the existing
Instant FX arming indication. The FX selector remains an assignment
indicator; do not convert it into an activity light.

Acceptance: test one and several armed decks, overlapping Instant FX,
deactivation, and Shift priority. An unarmed deck must not turn orange
merely because the selector was pressed.

## 3. Finish Direct HID validation

- Active Mixer FX reassignment has already been verified by the operator;
  do not reopen it as an outstanding smoke test.
- Treat the default-off startup loop-size OSC refresh as a separate
  experimental checkpoint. Keep passive startup as the default; validate
  guarded startup, restoration, and timeout behavior before broadening use.
- Keep Magic Cue bank LEDs gated on trustworthy feedback. Settings and the
  mapped MIDI toggle both reported on/off in the follow-up; the below-pad
  UI path has not had that clean result confirmed. Keep scheduled-action
  cancellation separate and unimplemented until verified.
- Before release consideration, run a focused cold-start/profile-switch
  check, right-side navigation, and remaining deck-specific recall coverage.

## 4. NI-Bridge parity, last

After Direct HID is accepted, carry over the settled feature behavior:
Settings chords and screens, Stems EQ and supported global settings,
Mixer/Instant FX gestures and LED feedback, cue workflows, and LOOP/MOVE.
Reuse shared routing/state where possible; keep NI-specific screen and
motor ownership intact. Validate on an attended run with the correct
endpoint/mapping, both screens, and both launch orders. Verify all four
profile/mode combinations, and confirm that switching modes with the bridge
stopped preserves the selected profile and its mapping without a reimport.
Do not assume that Direct HID acceptance establishes NI-Bridge parity.

### Jog-ring warning parity

- **Loop active:** Direct HID uses the firmware whole-ring flash. On
  December 9, 2026, the operator confirmed the NI ring-only flash and
  reported that Dev 02 passed the NI loop-flash check. Dev 02 uses the
  existing djay loop-active feedback and loop flash settings, with NI
  still the sole ring writer in NI mode. Offline tests also cover
  following the focused deck and restoring steady color on loop exit.
- **Track ending:** On December 9, 2026, an isolated custom mapping in
  djay Pro 6.0.1 reported Deck A's steady
  `turntable1.display.isApproachingEndOfSong` as MIDI note 118 with
  values `0`, `127`, then `0`. The operator saw no corresponding warning
  in djay's UI. Dev 03 bundles a steady output for each deck on
  `S4Djay6Assign` and uses the reported state to start and clear a
  configurable three-color warning in both macOS controller modes.
  The attended NI probe confirmed the preferred display pattern: enable
  whole-ring blink once and update the color every 250 ms. The
  steady-mode alternative only lit a dim segment.
  The operator reported that the integrated Dev 03 warning passed on
  the S4 in both macOS NI Bridge and Direct HID, and subsequently
  reported passes for a second deck, near-end loops, and track
  replacement. Near-end loops flashed green in that check. The bridge
  still prioritizes the track-end warning if djay reports both states
  active at once.

## 5. Pre-release checklist

- [ ] Rename the macOS profile currently labeled **Djay 6 — Assignable FX
  (Trial)** before release, and update the setup docs to use the final label.
  Keep the saved profile identifier and MIDI endpoint unchanged. The final
  display name is still open.
