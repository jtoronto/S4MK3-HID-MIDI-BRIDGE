# S4 MK3 Bridge 0.6.0-beta.1 — djay 6 on Mac and Windows

You can now assign the five center FX buttons from the S4, browse your
favorite deck effects, and schedule a cue or a start with **REC**. Both
apps include separate djay 5 and djay 6 mappings. If you still use djay 5,
choose that profile to keep the familiar controls.

**Upgrading from 0.4.0-beta.1?** Install a new mapping. The old one won’t
provide all the feedback the djay 6 profile needs. Keep custom mappings
under their existing names.

## Get started

1. Quit the old bridge, including any separate development app. Install
   the package for your computer and open the bridge’s settings.
2. **Before starting the bridge**, check **Settings → Bridge**. Both apps
   default to djay 6 and remember saved choices. Choose **Traktor Kontrol
   S4 MK3 Bridge 0.6.0-beta.1** for djay 6 or **Djay 5 — Full controller +
   LED feedback** for djay 5.
3. Start the bridge. On Windows, wait for **Bridge: ready** before opening
   djay. Use **Install Djay mapping…**. Save a new copy and accept the import.
   In djay’s MIDI settings select **Traktor Kontrol S4 MK3 Bridge
   0.6.0-beta.1** for the correct device.

| Platform | MIDI device for djay 6 | MIDI device for djay 5 |
| --- | --- | --- |
| Apple Silicon Mac | Traktor Kontrol S4 MK3 Bridge (djay 6) | S4 MK3 MIDI Full |
| Windows 11 x64 | Traktor S4 MK3 Bridge (BLOOP) | Traktor S4 MK3 Bridge (BLOOP) |

**Windows testers:** Even if you tried an earlier build of this beta,
reimport the mapping if it used **S4 MK3 Bridge BLOOP**. The new device
has a different name. Keep the old file and save the new one alongside it.

**Restarting the bridge with djay open?** On Windows, the full controller
profile now listens for MIDI feedback earlier so the S4 is less likely to
miss the initial PLAY and FX light updates. This applies to both Direct HID
and NI Bridge. If the lights still don’t match, leave the bridge running
and reopen djay once **Bridge: ready** appears.

The bridge checks installed mappings for missing controls and feedback.
It can’t see which mapping you selected inside djay. On Windows, **Install**
now opens Save As instead of keeping a hidden copy. **Export** saves without
opening djay.

**Want the screen menus?** Use NI Bridge on either platform or Direct HID
with screens enabled on Mac. Windows Direct HID uses saved assignments
without the screen menus. You can switch modes while stopped.

## Make the center buttons your own

Hold **Shift** and press **FILTER** or **FX 1–4** in the mixer. Turn
**MOVE** to browse 15 Mixer FX, four Instant FX slots or **Unassigned**.
Press **LOOP** to confirm or **MOVE** to cancel. Assignments are saved.

| Assign a button | Change a deck or global setting |
| --- | --- |
| ![Filter is assigned. Bandpass is highlighted but not yet saved.](../../images/s4-djay6-fx-assignment.png) | ![Settings showing deck C Stems EQ, Filter Resonance and Deck FX Selection](../../images/s4-djay6-settings.png) |

The default layout starts with **FILTER → Filter**, **FX 1 → Echo FX**
and **FX 2 → Instant FX 1**. FX 3 and FX 4 are yours to assign.

- **Mixer FX:** Tap a button to select that effect on all decks. To select
  it for one deck, hold the button and tap that channel’s **ON**. Press
  **ON** on its own to switch the effect on or off.
- **Instant FX:** Hold **Shift** and tap channel **ON** to arm decks.
  Orange shows the targets while Shift is down. Release Shift, then tap
  **FX 2** to start Instant FX 1. **Tap it again to stop.** Unlike djay 5,
  letting go doesn’t stop it. With Shift up, orange on a channel means
  an Instant FX is active.

## Adjust the sound from the decks

Press **A+C** together on the left or **B+D** on the right. Turn **MOVE**
to browse, press **LOOP** to choose and press **MOVE** to go back.

| Global filter resonance | Deck FX browsing |
| --- | --- |
| ![Resonance editor with Low, Medium and High reference marks](../../images/s4-djay6-resonance-edit-100.png) | ![Deck FX Selection with Favorites highlighted](../../images/s4-djay6-settings-deck-fx.png) |

- **Stems EQ** changes the selected deck’s EQ mode. Use this instead of
  the djay 5 FILTER-then-ON gesture.
- **Filter Resonance** changes the sound of the filter across decks.
  Turn slowly for fine adjustments, then press **LOOP** to apply.
- **Deck FX Selection → Favorites** limits Shift + parameter knob browsing
  on both top strips to your favorites. The choice survives a restart.
- A deck now belongs to one top FX strip at a time. Press its other target
  button to transfer it. Several decks can still share a strip.

**Start with your outputs low.** The djay 6 profile applies physical FX
knob positions once feedback arrives. When you switch targets later,
pickup protects against sudden changes by default. The optional
**Apply FX knobs when changing target decks** setting applies the knobs
immediately and can match effect switches when the existing decks agree.

## Cues, loops and the end of a track

- **HOTCUE:** Press again on the Hot Cue page to switch between regular
  Hot Cues and Magic Cue Points.
  **Known issue:** The button should light **white** for regular Hot Cues
  and **cyan** for Magic Cue Points. Inconsistent Magic Cue feedback from
  djay 6 can leave it showing the wrong color. Check the active bank in
  djay before clearing a cue.
- **REC:** With another deck playing, hold REC and press **PLAY** or a
  Hot Cue pad to schedule playback. Djay handles the timing. Use the
  onscreen recorder for a set. **Shift+pad still clears a cue.**
- **MOVE:** Press, turn and press again to choose a jump length. Try
  **PHRASE** or **LOOP SIZE** to jump by a phrase or follow the loop selector.
- **Jog rings:** A cyan, orange and magenta cycle warns that the selected
  track is ending. Change the colors or turn it off under **LEDs**.
  Active brightness and idle backlight now cover colored and white lamps.

| Next loop: 8 beats | Active loop: 4 beats |
| --- | --- |
| ![Inactive eight-beat loop, Phrase jump](../../images/s4-djay6-phrase-inactive-8.png) | ![Active four-beat loop in green, Loop Size jump](../../images/s4-djay6-loop-size-active-4.png) |

To preview the next length, enable [optional OSC feedback](../../user-guide.md#show-the-next-loop-length-with-osc)
in the bridge and send OSC from djay to `127.0.0.1:19100`. On Windows,
check **Sending to** and click **Restart** in djay’s OSC section if it
still lists the old port. Turn LOOP one step and back with looping off.
Leave experimental startup refresh off during a set: interrupted feedback
can leave the loop length changed.

## Which download?

- **Mac:** Choose the `macOS-Apple-Silicon.dmg` or the matching ZIP.
  The app is ad-hoc signed, not notarized. This isn’t an Intel build.
- **Windows:** Choose `win-x64-Setup.exe` or extract the entire `win-x64.zip`.
  Both are unsigned. You still need Windows MIDI Services **Basic Loopback**,
  and NI Bridge needs the NI service. The `source.tar.gz` is for developers.
- **Before a set:** Check PLAY, headphone CUE, loop length and the FX targets
  with the speakers down. Turn TT off or stop the bridge before quitting djay.

[Mac setup](../../user-guide.md#macos-setup) · [Windows prerequisites and setup](../../user-guide.md#windows-setup) · [Full controller guide](../../user-guide.md)
