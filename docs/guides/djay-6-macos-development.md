# Djay 6 macOS development build

> This page is for the earlier, separate **Djay 6 Dev** app.
> For **0.6.0-beta.1** use the [regular Mac and Windows setup](../user-guide.md#choose-your-djay-profile).

This Apple Silicon build is for evaluating the verified Djay 6 workflows,
not a release. It uses its own app and preferences. Quit any other bridge
before opening it. The existing Djay 5 profile remains the default.

Open **S4 MK3 Bridge Djay 6 Dev** from the development installer. The
app stores its settings separately in
`~/Library/Application Support/S4 MK3 Bridge Djay 6 Dev/`.

1. In **Settings → Bridge**, select **Traktor Kontrol S4 MK3 Bridge**
   followed by the bridge version while stopped. Choose **Direct HID** with
   the S4 screens enabled, or **NI Bridge** with NIHardwareService running
   and Traktor closed. Then start the bridge. Both modes use the same djay
   mapping and saved FX settings.
   If NI Bridge can’t reach NIHardwareAgent, choose **Restart Native
   Instruments screen driver** from the S4 menu, then try **Start bridge**
   again.
2. Use **Install Djay mapping…** to export this build’s updated mapping.
   In djay, select **Traktor Kontrol S4 MK3 Bridge** followed by the bridge
   version under the **Traktor Kontrol S4 MK3 Bridge (djay 6)** MIDI device.
   The configuration name is embedded in the export; renaming the file
   does not change what djay 6 shows. The MIDI device name stays the same
   across bridge releases. Trial exports point to `S4Djay6Assign` and won't
   match the new device, so export a fresh copy. Keep your existing mappings
   for use with older builds. The djay 5 device is unchanged.
3. Hold **Shift** and press an FX button. The screen separates the current
   assignment from the highlight. Turn **MOVE** to scroll, press **LOOP**
   to confirm, or press **MOVE** to cancel. Confirmed choices are saved
   across bridge restarts; arming is not. Between Unassigned and the four
   Instant FX slots, the menu follows djay’s order: Filter, Vocalpass,
   Bandpass, Echo FX, Reverb FX, Gate FX, Noise FX, Crush FX, Macro Drift,
   Macro Pulse, Macro Freeze, Echo, Reverb, Alarm, and Neural Mix.
   All 15 were identified by [live MIDI feedback on Deck A](../validation/feedback/djay-6-mixer-fx-menu-2026-12-04.md).
   Direct MIDI recall has not been exercised for every effect.
   If you replace a selected Mixer FX slot with another Mixer FX, the
   bridge recalls the new effect on the decks that still have that slot
   selected when the save succeeds. The LEDs wait for djay’s feedback.
4. Tap a Mixer FX button for global recall. Hold it and press a strip’s
   **ON** for that deck only. For Instant FX, **Shift + ON** arms a deck
   and a press of the assigned FX button toggles the effect. Release does
   not toggle it. Mixer FX colors belong to the physical button, not
   the effect: FILTER is cyan, and FX1–FX4 are red, green, yellow, and
   blue. Orange overrides the slot color for Instant FX assignments;
   it identifies the assignment, not an active effect. Hold either
   Shift to see the four deck targets: orange is armed, dim white is
   disarmed.

   Without Shift, ON toggles that deck’s Mixer FX. Its light shows the
   confirmed Mixer FX slot color, bright when enabled and dim when
   disabled. A Mixer FX selector is bright when all four decks confirm
   that slot. Deck lights stay dark until both selection and enable state
   are known. The expanded build needs its new bundled mapping: export
   under a new filename instead of replacing your existing mapping, then
   select the new copy for the djay 6 MIDI device. The MIDI-only probe verified
   Filter and Echo selection and enabled state, without OSC.
5. Press **HOTCUE** while already on that page to switch cue banks. Hold
   **REC** and press a cue pad or **PLAY** to pre-trigger. Scheduled start
   was observed with another deck playing. On the Hot Cue page, the
   **HOTCUE** button lights white for ordinary cues and cyan for Magic Cue
   Points. Until djay reports the current deck's bank, the button keeps
   its normal deck color. Re-export and select the updated mapping to get
   bank feedback; no per-control MIDI settings need editing.

   **Known feedback limitation:** The lamp shows the last state djay
   reported. It can stay cyan after switching back to ordinary Hot Cues
   if djay does not send the off update. Check the cue bank in djay rather
   than relying on the lamp alone. If Magic Cue Points is already enabled
   when the bridge starts, **HOTCUE** may show white instead of cyan. While
   on the Hot Cue page, press **HOTCUE** twice to switch away and back; this
   restored the cyan indication in the live test.
6. **LOOP** and **MOVE** work over MIDI. To show the selected inactive
   loop length, enable **Show inactive loop length via OSC** while
   stopped and configure djay to send to `127.0.0.1` on the same port
   (default `19100`). The inactive tile reads `OFF` until a length is
   received; the active tile turns green using MIDI feedback.

### Jog-ring warnings

With the updated mapping selected for the djay 6 MIDI device, the jog ring
flashes when djay reports that the focused track is approaching its end.
The warning can appear even when djay shows no warning on screen. Open
**Settings → LEDs → Jog rings** to turn it off or customize the three
colors. The defaults are cyan, orange, and magenta, changing every 250 ms.
While the warning is active it takes priority over loop flashing; when
djay clears it, the ring returns to the loop flash or normal deck color.
Export an updated mapping under a new filename rather than overwriting
your existing mapping.

### Controller Settings prototype

Hold **A+C** or **B+D** together to open Settings on that side. A single
deck button switches decks on release so the chord does not switch decks.
Turn **MOVE** to navigate, press **LOOP** to select, and press **MOVE** to
go back. **Stems EQ** toggles the named deck; the display waits for djay
feedback.

Select **Filter Resonance** directly under the **Global** heading, with no
separate Global menu. Turn MOVE slowly for fine adjustments or quickly to
cover more of the range. Press LOOP to apply or MOVE to cancel. A brief
green **SAVED** beside the value confirms that the bridge sent the edit;
the gauge still shows the last value djay reported.
The 30%, 50%, and 80% ticks are references, not
presets or limits. The gauge shows the last value djay reported; changing
the preset directly in djay may not update it until mapping reattachment.

An active Instant FX lights that deck’s **ON** button orange. When the
last active Instant FX stops, ON shows the Mixer FX slot color again.
Holding Shift still shows arming instead.

In the macOS app's **LEDs** settings, **Active brightness** and **Idle
backlight** control white and colored buttons together. Disabled Mixer FX
ON buttons keep their slot color at the idle level. Level 0 is the
dimmest lit level, not Off. Colored idle buttons use one step below the
slider setting, with a minimum of 0. Apply to save and restart the bridge.

### Browse favorite deck effects

Open the controller’s **Settings → Global → Deck FX Selection**. Turn MOVE to
choose **All** (the default) or **Favorites**, then press LOOP to save. This
setting applies to Shift + FX parameter knobs on both strips and survives a
bridge restart. It does not change unshifted knobs or Shift + effect buttons.

In Favorites mode, each assigned deck and slot follows its own confirmed
selection. Turn clockwise from a non-favorite to select the first favorite.
At the last favorite, further clockwise turns do not wrap; the next
counterclockwise step goes to the previous favorite. The mapping supports the
first 64 favorites. Larger turns request one adjacent favorite at a time.

**Known limitation:** Switching back to **All** changes what the bridge
sends, but djay may keep browsing Favorites in a slot that last loaded an
effect from Favorites. To restore full-list scrolling, load a non-favorite
from djay's **Audio** tab in each affected slot. Clicking the tab without
loading an effect is not enough. No automatic MIDI switch back to Audio has
been verified.

Export a fresh versioned mapping under a new filename and select
it for the djay 6 MIDI device. Older mappings lack the
favorite-selection and readback routes; use **All** with those mappings.
If upgrading from the first Favorites demo, re-export its mapping too:
the older export can recognize the first-favorite binding without selecting it.

### FX knob sync

At startup, the assignable Djay 6 profile applies each FX strip's sampled
knob positions once after djay feedback arrives. The three parameter knobs
go to every assigned deck, and dry/wet goes to all three slots on each.

Adding or transferring a deck to an FX strip uses pickup by default. Enable
**Apply FX knobs when changing target decks** in **Bridge operation** to
apply the physical positions immediately to the newly added deck only. This can
audibly change an active effect. Try it with audio muted first.

With takeover on, a deck joining a strip also matches which of its three
effect slots are enabled. Each slot is matched only when all decks already
on the strip agree and djay has confirmed the joining deck's state for that
slot. An empty strip leaves the joining deck's slot states unchanged.

For either sync behavior, use **Install Djay mapping…** to export a fresh
versioned mapping under a new filename, then select it for the djay 6
MIDI device. Older exports that lack the one-shot sync bindings support
only ordinary pickup on their matching devices. Keep your existing
mapping for rollback.

### Run a local demo from source

From the repository root on an Apple Silicon Mac with the development
toolchain, run:

```bash
demo_dir="$(mktemp -d "${TMPDIR:-/tmp}/s4-djay6-demo.XXXXXX")"
S4_BRIDGE_DJAY6_DEV=1 S4_BRIDGE_APP_ONLY=1 S4_BRIDGE_OUTPUT_DIR="$demo_dir" \
  bash macos/build-app.sh &&
  open "$demo_dir/S4 MK3 Bridge Djay 6 Dev.app"
```

Quit the previous dev app before opening the demo. The script uses `xcrun`
to compile the Swift frontend and builds the Rust worker, but skips the
ZIP and DMG. The demo uses your existing Djay 6 dev preferences and
doesn't replace your installed app or djay mapping.

For a first S4 check, try both chords in both button orders, a single
deck switch, Stems EQ on the named deck, resonance apply and cancel, and
overlapping Instant FX. In **NI Bridge**, screens, platter output, and jog
rings remain owned by NIHardwareService; use the NI jog tension setting,
not Direct HID motor tuning. The combined profile still needs an attended
NI Bridge hardware check.

The OSC listener is optional. A disabled or unavailable listener does not
prevent ordinary LOOP/MOVE or the other MIDI controls from working. The
development build does not add unverified scheduled-action cancellation
behavior.

With OSC enabled, **Refresh loop lengths at startup (Experimental)** is
off by default. It tries one MIDI increase and a feedback-gated decrease
per deck during startup, only when playback and looping are confirmed off
and no loop length has arrived. Decks are handled one at a time. No mapping
reinstall is needed. Enable it only for practice: if feedback is missing,
ambiguous, or interrupted, the bridge stops that attempt without guessing
at a reverse command. **Check the loop length before playing**; it may
have changed. A one-deck MIDI round trip from 8 to 16 and back was verified
live; this automatic startup sequence has not been tested on hardware.

If an assignment save fails, the prior assignment stays in use. Check
**Diagnostics** for `DJAY6_FX_CONFIG_SAVE_FAILED`. If a saved file is
invalid at startup, the bridge reports the error and leaves the file intact.

See the [fixed-profile hardware results](../validation/feedback/djay-6-s4-prototype-2026-12-02.md)
and [assignable FX hardware results](../validation/feedback/djay-6-assignable-fx-prototype-2026-12-02.md)
for the tested paths and their limits. Those checks used the standalone
prototypes. The integrated development app has been verified offline,
not in a new hardware session.
