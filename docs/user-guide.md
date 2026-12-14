# S4 MK3 Bridge user guide

Use this guide to DJ with the S4 MK3, understand the custom mappings, and
recognize what its lights and screens are telling you.

This guide covers **0.6.0-beta.1**. If you’re upgrading, start with
[Choose your djay profile](#choose-your-djay-profile). The djay 6 profile
changes what **FILTER**, channel **ON**, **HOTCUE** and **REC** do.
Older downloads may not offer that profile. See [what changed](releases/notes/release-0.6.0-beta.1.md).

## Contents

- [One-time setup](#one-time-setup)
  - [Choose your djay profile](#choose-your-djay-profile)
  - [macOS setup](#macos-setup)
  - [Windows setup](#windows-setup)
- [Start and finish a set](#start-and-finish-a-set)
- [Deck focus and transport](#deck-focus-and-transport)
- [Browse, preview and load](#browse-preview-and-load)
- [Loops and beat jumps](#loops-and-beat-jumps)
  - [Show the next loop length with OSC](#show-the-next-loop-length-with-osc)
- [Mixing, cueing and Neural Mix EQ](#mixing-cueing-and-neural-mix-eq)
- [Controller Settings in djay 6](#controller-settings-in-djay-6)
- [Manual FX strips](#manual-fx-strips)
  - [Browse your favorite effects](#browse-your-favorite-effects)
- [Mixer Instant FX](#mixer-instant-fx)
  - [Assign and play effects in djay 6](#assign-and-play-effects-in-djay-6)
- [Pads and sample banks](#pads-and-sample-banks)
  - [Magic Cue Points and pre-triggering](#magic-cue-points-and-pre-triggering)
- [Jog wheels and feel](#jog-wheels-and-feel)
  - [Testing motorized playback](#testing-motorized-playback)
- [Screens and feedback](#screens-and-feedback)
- [Settings: what needs saving or a new mapping?](#settings-what-needs-saving-or-a-new-mapping)
- [Troubleshooting](#troubleshooting)
- [Intentional differences and limits](#intentional-differences-and-limits)

## One-time setup

You need Djay Pro with Djay PRO access for custom MIDI mappings, and the
powered S4 MK3 connected by USB. Use one bridge instance at a time. The bridge
handles controls, not audio: in Djay, select the S4's audio interface and
route **Main** to your speakers and **Pre-cue** to your headphones.

### Choose your djay profile

Stop the bridge before choosing a profile in **Settings → Bridge**. Match
the profile to your version of djay. **Controller mode** (Mac) or **Bridge
mode** (Windows) is a separate choice about the platters and screens.

The choices are the same in **Profile** on Mac and **Djay profile** on
Windows. New installations default to **djay 6**. If you saved a profile,
the bridge keeps it.

| Version | Profile on either computer | Mac MIDI device | Windows MIDI device |
| --- | --- | --- | --- |
| djay 6 | **Traktor Kontrol S4 MK3 Bridge 0.6.0-beta.1** | **Traktor Kontrol S4 MK3 Bridge (djay 6)** | **Traktor S4 MK3 Bridge (BLOOP)** |
| djay 5 | **Djay 5 — Full controller + LED feedback** | **S4 MK3 MIDI Full** | **Traktor S4 MK3 Bridge (BLOOP)** |

**Upgrading to djay 6?** Install a fresh mapping from the app on that
computer. In djay’s MIDI settings choose **Traktor Kontrol S4 MK3 Bridge
0.6.0-beta.1** under the device above. The version is inside the mapping:
renaming an older file won’t update it. Keep your old mapping under its
original name so you can switch back. If you used a separate Mac development
app, quit it first; the regular app uses its own preferences.

**Bridge → Djay mapping** checks files on disk, not which one djay is
using. A warning won’t block Start. If a file is missing or incompatible,
install a new copy. Even with a compatible file, check the selection in djay.

### macOS setup

1. On an Apple Silicon Mac, [install the app](../README.md#download-and-install)
   and open it. Quit any older bridge instance first.
2. Choose the [profile above](#choose-your-djay-profile) and turn off
   **Stop after a fixed duration** for normal DJ use.
3. Choose a bridge mode while stopped and click **Start bridge**. Follow the
   screen instructions below if you want to use the displays.
4. Choose **Install Djay mapping...**, save under a new filename and complete
   Djay's import. Preserve your existing custom mappings.
5. In djay’s MIDI settings, enable the device for your profile and select
   the versioned configuration for djay 6 or **S4 MK3 Bridge** for djay 5.
   Djay may append a number after repeated imports.
6. Stop and start the bridge after selecting a different mapping. Confirm
   controls and headphone cue before using the speakers.

### Windows setup

Use **Windows 11 25H2 or later on an x64 PC**. Both bridge modes require
Windows MIDI Services with **Basic Loopback (BLOOP)**. If Basic Loopback is
unavailable:

1. Close all MIDI apps. Follow Microsoft's
   [Preview 14 installation instructions](https://github.com/microsoft/MIDI/releases/tag/inbox-preview-14),
   including removal of older preview components where directed.
2. Install the tested
   [Preview 14 x64 Transports installer](https://github.com/microsoft/MIDI/releases/download/inbox-preview-14/Windows.MIDI.Services.Transports.1.0.52-preview.14-x64.exe).
3. Reopen the bridge and check Basic Loopback again. The bridge does not
   install it or switch to another MIDI connection automatically.

LoopBe1, loopMIDI and a separate connection-creation utility are not required.
The bridge creates **Traktor S4 MK3 Bridge (BLOOP)** when it starts and removes its
connection after it stops.

**Upgrading on Windows?** If your mapping was for **S4 MK3 Bridge BLOOP**,
install a fresh copy for the renamed device, even if the mapping version
already matches. This applies to both profiles. Keep your old files.

For **NI Bridge**, install Traktor first to provide the controller driver
and **NIHardwareService**. Close Traktor while using Djay, but leave
NIHardwareService running. An audio driver alone does not establish that the
service is installed; the standalone driver's service support has not been
verified. **Direct HID** does not require NIHardwareService. For external
audio through DVS, install the **S4 MK3 ASIO audio driver** as well.

On the project's **Releases** page, choose a Windows x64 download:

- **Setup.exe:** Run the supplied `...-win-x64-Setup.exe` to install for
  your Windows user, then open **S4 MK3 Bridge** from Start. The installer
  does not install Djay, NI software or Windows MIDI Services.
- **ZIP:** Extract the entire archive into a folder and open `S4Bridge.exe`.
  Keep its files together.

Both formats use the same preferences on that PC; the ZIP does not carry
settings to another computer. To update, stop and quit the bridge first.
To remove the installed app, use **Settings > Apps > Installed apps**; to
remove a portable copy, stop and quit it before deleting its folder.
Neither removal deletes your preferences or Djay mappings.

Set up and start the bridge:

1. Connect and power the S4. Close Djay, Traktor and any other bridge instance.
   In **Bridge**, choose **Direct HID** or **NI Bridge** while stopped.
   Select **full** for Direct HID; NI Bridge uses full. Set **Djay profile**
   to match your version of djay.
2. Start the bridge and wait for **Bridge: ready**. Starting the bridge
   creates **Traktor S4 MK3 Bridge (BLOOP)**.
3. Choose **Install Djay mapping...**, save under a new filename and
   complete the import in djay. Select the matching configuration under
   **Traktor S4 MK3 Bridge (BLOOP)**. Both profiles use that same device.
4. Check PLAY, headphone CUE and FX lights against djay. If you restart
   the bridge with djay open, both full controller modes listen for these
   updates as soon as the MIDI port appears. **Bridge: ready**
   confirms the connection, not that djay has sent feedback. If initial
   feedback is missing, save the diagnostics, then fully quit and reopen
   Djay while the bridge remains ready. Do not rely on switching mappings
   to refresh it.
5. In NI Bridge, check **Screens: active** and the actual displays. Confirm
   controls and headphone cue before using the speakers.

**Install** opens the saved file for import. **Export mapping...** just saves
it. If the suggested name is already taken in **Music → djay → MIDI
Mappings**, the bridge suggests a numbered copy. Existing files aren’t replaced.

![Windows Save As suggesting a second copy of the djay 6 mapping in MIDI Mappings](images/windows-mapping-save.png)

### Choose a mode and set up screens

Stop the bridge before changing modes. Availability varies by app version.

| Mode | macOS | Windows |
| --- | --- | --- |
| **Direct HID** | Optional screens and adjustable motor settings. Enable **S4 screens** in Settings > Screens. | Adjustable motor settings; screens are not available. |
| **NI Bridge** | Screens and platters use the NI service together. Leave it running; there is no separate screen toggle. | Screens and platters use the NI service together. Leave it running; there is no separate screen toggle. |

In **NI Bridge**, check that the screens are active and showing the expected
page. In **Jog**, **NI jog wheel tension** adjusts both wheels live; Direct
HID's tension and motor settings are separate. Windows NI Bridge requires the
service described in [Windows setup](#windows-setup).

If Djay offers only a blank S4 configuration, restart Djay with the bridge
already running, then select the imported mapping.

### macOS Direct HID screen handover

If NI's background screen driver is running, the app offers **Enable screens**,
**Continue without screens**, or **Cancel**. Enable screens temporarily stops
that driver. Optional automatic stopping and restoration are in the Screens
tab. Close Traktor, Maschine and Komplete Kontrol before handing over their
shared service; the bridge will not close those applications for you.

Continue without screens still runs controls, LEDs and saved tension. To enable
screens later, choose **Enable screens - stop NI driver** in the menu or
Screens tab. A red status icon can mean screens are blocked while controls
continue working. Use these recovery controls rather than stopping the driver
manually.
See the [screen-driver guide](guides/screen-driver-handover.md).

## Start and finish a set

### Before playing

1. Power/connect the S4 and open the bridge app.
2. Put the channel-volume faders at your intended starting positions,
   normally down for tracks you are cueing.
3. Start the full-controller bridge, then open Djay and select the matching
   mapping. On Windows, wait for **Bridge: ready** before opening Djay.
4. Check Djay's channel volumes and EQ. After mapping feedback arrives, the
   bridge applies the physical volume and high/mid/low EQ positions once.
   Do not assume that synchronization has happened before the mapping connects.
5. Check gain, filter, tempo and crossfader position separately: they are not
   included in that startup push. Crossfader assignment switches and curve
   have their own startup synchronization.
6. Cue a track through headphones, confirm the selected deck, then bring its
   channel volume into the mix.

**With djay 6, check the two top FX strips before starting.** Once feedback
arrives, the bridge applies their physical knob positions once to their
assigned decks, including dry/wet for all three slots. Start with outputs low.
Later mouse edits stay in place until you move the corresponding control.
See [FX pickup and takeover](#pick-up-a-software-value-without-a-jump).
See [startup and pickup details](guides/controls-state-sync.md).

### When finished

**Turn TT off or Stop bridge before quitting Djay.** The bridge can retain
Djay's last reported playing state after Djay closes.

Pause playback or lower your outputs, then use **Stop bridge** or
**Quit S4 MK3 Bridge**. Stopping the bridge does not pause Djay.
Closing the settings window alone leaves the app running in the macOS menu
bar or Windows system tray. On Windows, **Stop** keeps the app open;
**Quit** or the tray's **Quit S4 MK3 Bridge** stops it and exits.

In **macOS Direct HID**, stopping the bridge restores a driver the app stopped
if automatic restoration is enabled. Turning screens off alone does not
restore it during a running session. To return to Traktor, use **Restart
Native Instruments screen driver** if needed and accept **Stop bridge &
restore NI driver** if prompted. Open Traktor after restoration; restart it
if it was already open.

In **NI Bridge**, stop the bridge before returning to Traktor; leave the NI
service running. On Windows the last screen image may remain after Stop. If
release is unconfirmed, check Diagnostics rather than assuming the screens
have been released. Windows does not use the macOS stop/restore procedure.

## Deck focus and transport

| Physical side | Available decks | Djay deck numbers |
| --- | --- | --- |
| Left | A or C | 1 or 3 |
| Right | B or D | 2 or 4 |

Choose A/C or B/D before loading or working a deck. Its transport, pads,
encoders and wheel follow that focus. The four mixer channels remain assigned
to their own decks; changing the left focus to C does not turn A's channel
fader into C's.

| Control | What it does |
| --- | --- |
| PLAY | Djay play/pause |
| Deck CUE | Djay's cue/jump action, dependent on whether the deck is playing or paused |
| Shift+CUE | Jump to the beginning of the song, not the saved cue point |
| SYNC | Sync the selected deck |
| Shift+SYNC | Cycle the tempo-fader range for **all decks** |
| MASTER | Choose that deck as Djay's sync master |
| REV, held | Reverse while held; release ends reverse |
| FLUX | Toggle Djay Slip independently |
| QUANT | Send a quantize toggle to all four decks |

REV does not automatically switch Slip on or restore an earlier Slip state.
Use FLUX explicitly when you want Slip. Shift+SYNC is a global range change,
not Traktor's per-deck tempo-fader lock.
QUANT toggles each deck; it does not force already-mixed quantize states into
one uniform state.

FLX and REV are dim red when off and bright red when active. They stay dark
until Djay reports their state. Their backlights use the palette brightness
setting, like JOG. Shift is dim white and brightens while held.

## Browse, preview and load

1. Select the destination deck with A/C or B/D.
2. Turn that side's **BROWSER** to browse the library.
3. Hold **Preview** to audition the selected track.
4. While still holding Preview, turn BROWSER to scrub the preview:
   clockwise forward, counterclockwise backward. **Shift is not required.**
5. Release Preview to stop auditioning.
6. Press BROWSER to load the selection into the deck chosen on that side.

Other library controls:

| Gesture | Action |
| --- | --- |
| Shift+BROWSER turn | Next/previous library source instead of track browsing |
| Shift+BROWSER press | Library Back |
| Star button | Djay's **Switch Library Table** action |
| Playlist button | Mark/unmark the selected song; not a rating or Queue toggle |
| Library View | Toggle library visibility |

Switch Library Table changes which library table you work in; changing source
is the separate Shift+BROWSER gesture. If Preview and Shift are both held,
**Preview wins** and BROWSER still scrubs.

If Preview was already playing or becomes out of sync after a mouse edit,
stop it in Djay before trying another hold.

## Loops and beat jumps

Each deck keeps its own LOOP and MOVE lengths in djay. They’re independent
unless you select **LOOP SIZE** for MOVE in djay 6.

### Set a loop

1. Turn **LOOP** to choose the loop length in Djay.
2. Press LOOP to activate it; press again to leave it.
3. While active, turning LOOP changes its size.
4. Shift+LOOP turn moves the loop region. Shift+LOOP press uses **Reloop**
   to reactivate a stored loop range.

On the S4, green means the loop is running. A number on a dark background
is the selected length for the next loop. **OFF** means looping is off and
the bridge hasn’t received an inactive length.

### Show the next loop length with OSC

In **djay 6**, OSC lets the S4 display a length before you start a loop.
Loop controls, active loop feedback and beat jumps work without it. You
need working screens: on Windows choose **NI Bridge**.

1. While stopped, open **Settings → Bridge**. Enable **Show inactive loop
   length via OSC** on Mac or **Receive inactive loop length via OSC** on
   Windows. Leave the port at `19100` unless you need another one.
2. Save and start the bridge. In **djay → Settings → Advanced → OSC**, enable
   OSC and set the destination to `127.0.0.1` and the same port.
3. Check **Sending to**, not just the Port box. If it still shows the old
   destination, click **Restart** in djay’s OSC section.
4. With looping off, turn **LOOP** one step and back on each deck. Djay
   may not send a length until you change it.

| Port entered, but still sending to 10000 | After Restart: sending to 19100 |
| --- | --- |
| ![Windows djay OSC settings showing port 19100 and an active destination of 10000](images/djay-windows-osc-before.png) | ![The status now reads Sending to 127.0.0.1:19100](images/djay-windows-osc-after.png) |

| Selected: 8 beats, loop off | Active: 4 beats, green tile |
| --- | --- |
| ![PHRASE jump and inactive 8-beat loop](images/s4-djay6-phrase-inactive-8.png) | ![LOOP SIZE jump and active green 4-beat loop](images/s4-djay6-loop-size-active-4.png) |

Leave **Refresh loop lengths at startup (Experimental)** off for a set.
On paused decks with looping off, it can briefly increase the length to get
feedback, then reverse the change. If feedback is interrupted, the length
may stay changed. Check it before playing.

### Choose a jump length and move

1. Press **MOVE** to enter jump-size selection for this deck.
2. Turn MOVE to choose the jump length. The value changes immediately in Djay.
   The deck selector pulses; the screen shows **SELECT**.
3. Press MOVE again to leave selection.
4. Turn MOVE to jump by that length. With an active loop, beat jump moves the
   loop region by the jump length.

Selection stays active across deck switches until you exit it or restart the
bridge. Restarting clears selection mode, not Djay's jump length.

For example, choose an 8-beat jump, then turn MOVE normally for 8-beat moves.
Hold Shift while turning MOVE for 1-beat adjustments, including while SELECT
is active. The bridge restores the **last confirmed** jump length afterward.

Djay 6 also reports **128**, **PHRASE** and **LOOP SIZE**. Choose **LOOP
SIZE** if you want jumps to follow the loop length. Other jump lengths
stay independent.

If JUMP is `?`, confirm a size before relying on **Shift+MOVE**. In djay 6,
it jumps by djay’s current size instead of changing a value it can’t restore.
In djay 5, it selects one beat but can’t restore the unknown size.
Manual loop-in/out is not mapped.

## Mixing, cueing and Neural Mix EQ

Channel volume, gain, high/mid/low EQ and filter control the corresponding
Djay channel. Use the **small channel headphone/CUE button** for pre-cue,
not the deck's large transport CUE button. Master, booth, headphone level and
headphone mix remain hardware-local controls.

### Why Djay shows a crossfader warning

Each channel's crossfader assignment switch lets you choose a side or **THRU**.
With **THRU**, moving the crossfader won't fade that channel out. Its channel
fader still controls its volume.

Djay may show a warning triangle when you select THRU. Click the triangle
to see what changed. This warning is expected; it doesn't mean the bridge
or mapping is broken.

![Yellow warning triangle above Djay's FX panel after selecting THRU](images/djay-crossfader-thru-indicator.png)

In **Crossfader assignment changed**, choose **Keep** to keep the assignments
you set on the S4. Choose **Restore** only if you want Djay to reset the
assignments for **all decks**, not just the channel you changed.

![Djay asking whether to restore the default assignment for all decks, with Keep and Restore buttons](images/djay-crossfader-thru-warning.png)

### Change a channel's EQ mode

**Djay 6:** select the deck and use **Stems EQ** in
[Controller Settings](#controller-settings-in-djay-6). With no S4 screens,
change the EQ mode in djay. The mixer **FILTER** button is now assignable.

**Djay 5:**

1. Press the mixer **Filter** button. It flashes cyan, waiting for a deck.
2. Press that channel's **ON** button to toggle its normal/Neural Mix EQ mode.
3. To cancel without changing a deck, press Filter again.

This does not change the armed Instant FX decks. Outside this selection workflow,
channel ON independently arms/disarms that deck for Instant FX; it is not a
channel mute button.
Filter doesn't reset the software filter.

ON is white for normal EQ and cyan for Neural Mix EQ, brighter on each armed
Instant FX deck. An active Instant FX temporarily takes over its color.
Dark/unknown feedback is not proof the deck is muted.

### External audio through a deck

Djay can mix an S4 audio input through a deck in **DVS THRU** mode.

#### Required Djay DVS setup

**Turn on DVS before using EXT.** The bridge cannot enable it for you.
On Windows, install the **S4 MK3 ASIO audio driver** before enabling DVS.

1. Open Djay **Settings > DVS** and check **Enable Digital Vinyl Control**.
2. Under **Input Sources**, select **Traktor Kontrol S4 MK3** for each deck
   you want to use with an external source, using the stereo pairs below.
3. Click **Apply** after changing the assignments. Leave DVS enabled, even
   when playing normal tracks in **Internal / INT** mode.

For all four channels, configure:

| S4 input | Available source types | USB input channels |
| --- | --- | --- |
| A | PHONO / LINE | 1-2 |
| B | PHONO / LINE | 3-4 |
| C | LINE / MIC C | 5-6 |
| D | LINE / MIC D | 7-8 |

![Djay DVS settings with Enable Digital Vinyl Control checked and S4 inputs 1-2, 3-4, 5-6 and 7-8 assigned to Decks 1-4](images/djay-dvs-settings.png)

These are audio input channels, not MIDI channels. Selecting another source
type on the same S4 input does not give it a separate USB pair.

For input D, including the front MIC D socket:

1. Select the appropriate S4 input type with **Shift+EXT**: LINE for rear
   input D or MIC D for the front microphone. Keep listening levels down
   while selecting or connecting a source.
2. Start the full-controller bridge with its matching mapping selected in
   Djay, after completing the DVS setup above.
3. Press **EXT 4** without Shift to switch Deck 4 from Internal to **Thru**.
   You can also select Thru in Deck 4's **DVS control-mode
   menu beside Play**. This is different from the crossfader's THRU assignment.
4. Set channel level and cue/mix normally. If the same input is also selected
   as Djay's global Microphone, leave that microphone route off to avoid
   mixing it through a second path.
5. Once Djay reports THRU, press **EXT 4** again to choose **Internal / INT**
   and return to normal track playback, or choose Internal in the same menu.

**EXT 1-4 always address decks 1-4**, regardless of A/C, B/D or FX selection.
Each press switches between Thru and Internal using Djay's reported mode.
If that mode is unknown, the button does nothing. Check the matching mapping,
then release EXT before trying again.

Holding **either Shift** leaves EXT for hardware input-type selection.
The EXT lamp lights only when Djay reports THRU; it doesn't confirm that DVS
is enabled or audio is arriving. If you hear nothing, check **Enable Digital
Vinyl Control** and the deck's input assignment in **Settings > DVS**.

Check levels, cueing and FX before using an external source live. Full mixer
behavior across all inputs, phono behavior and four simultaneous external
sources haven't all been verified.

## Controller Settings in djay 6

For the left side, press **A+C** together. For the right, press **B+D**.
The menu opens for the deck already selected on that side. When the menu
is available, a single deck button switches decks on release so you can
press the pair without accidentally switching decks.

Turn **MOVE** to highlight a row, press **LOOP** to select or confirm,
and press **MOVE** to cancel or go back. Use the controls beside the menu.
These are the same controls you’ll use to [assign mixer effects](#assign-and-play-effects-in-djay-6).

| Deck and global settings | Editing filter resonance |
| --- | --- |
| ![Deck C Settings with Stems EQ on and Global controls below](images/s4-djay6-settings.png) | ![Filter Resonance editor showing a proposed 100 percent value](images/s4-djay6-resonance-edit-100.png) |

- **Stems EQ** switches the named deck between normal EQ and Neural Mix EQ.
  Check the name at the top before pressing **LOOP**.
- **Filter Resonance** applies across decks. Turn slowly for small changes
  or quickly for a bigger adjustment. The marks at 30%, 50% and 80% are
  guides. **SAVED** means the edit was sent; the gauge follows djay’s
  reply. Changing a preset in djay may leave the previous reading on the S4.
- **Deck FX Selection** chooses [All or Favorites](#browse-your-favorite-effects)
  for both top strips.

Use **NI Bridge** on either platform or **Direct HID** with screens enabled
on Mac. Wait for the displays to come up. In Windows Direct HID you can use
saved assignments but can’t open these menus. To edit them, stop the bridge,
switch to NI Bridge, make your choices, then stop before switching back.

## Manual FX strips

The two top FX strips each control three manual effect slots per assigned deck.
They are **control targets**, not Traktor-style shared FX audio buses.

1. Press a channel's **FX1** button to add its deck to the left FX strip, or
   **FX2** to add it to the right strip. Press the same button again to
   remove it. A strip can control several decks together or be unassigned.
2. Use strip buttons **1-3** for individual effects.
3. Hold Shift on the strip's physical side and turn parameter knob 1, 2 or 3
   clockwise for next effects or counterclockwise for previous effects in that
   slot. Movement is relative, not an absolute position in the effect list.
   Shift + an effect button still chooses its next effect as a shortcut.
4. Release Shift to adjust parameters with knobs 1-3. After browsing, move
   through the software parameter's pickup position before it responds.
5. Use the shared dry/wet knob for their wet/dry amounts.

Larger turns browse several effects. These knobs have end stops: release
Shift, reposition, then hold Shift again to continue browsing.
Repositioning does not select effects, but crossing the software parameter
value picks it up and resumes parameter adjustment. Dry/wet remains a wet/dry
control even with Shift held.

Defaults are A for the left strip and B for the right. Changing A/C or B/D
deck focus does not automatically change these targets.
Each deck can be assigned to only one FX strip. Pressing its other FX
button moves that deck directly to the new strip without moving any other deck.

### Browse your favorite effects

With djay 6, open [Controller Settings](#controller-settings-in-djay-6),
choose **Deck FX Selection**, turn **MOVE** to **Favorites** and press
**LOOP**. Both strips remember this choice after a restart.

![The Deck FX Selection menu with Favorites highlighted](images/s4-djay6-settings-deck-fx.png)

Hold the strip-side **Shift** and turn a parameter knob. Each deck and
slot follows its own selection. Clockwise from a non-favorite selects the
first favorite. Steps stop at the ends rather than wrapping. The bridge
addresses the first 64 favorites, one adjacent choice at a time.

Choose **All** to return to the full list. If a slot keeps browsing only
Favorites, load a non-favorite from djay’s **Audio** tab in that slot.
Opening the tab alone isn’t enough.

### Pick up a software value without a jump

After startup, retargeting or an external software edit, a physical FX knob
can disagree with Djay. Its movement is held until it reaches or crosses
the software position.

- A blinking effect button means its parameter knob needs pickup.
- A blinking strip ON means dry/wet needs pickup.
- Move toward and through the value shown in Djay until the blink stops.
- Dry/wet reaches three software slots per assigned deck; each picks up independently. Its
  warning clears when all three have been picked up.
- An `FX SYNC` screen header identifies the affected deck and controls.
  A `?` there means feedback is missing, not a confirmed mismatch.

After pickup, ordinary knob movement does not flash a new warning while
Djay returns the updated values. A mouse edit in Djay or a different FX
target can require pickup again.

**Djay 6:** Startup sync is separate from pickup. When you add or transfer
a deck, pickup is the default. To have that deck match the knobs immediately,
enable **Apply FX knobs when changing target decks** in **Settings → Bridge**
while stopped. Try this with the sound down: it can change active effects.

With this option on, a joining deck also matches the on/off state of each
effect slot when the other decks on that strip agree and djay has reported
the joining deck’s state. A split vote or an empty strip leaves that slot
alone. On Windows, startup sync and takeover wait for playback and djay 6
FX feedback; **ready** alone doesn’t establish either.

The strip's main **ON is not a reliable whole-bank bypass**: it duplicates
slot 1. Use the individual effect buttons or Djay's UI
when you need to turn the other slots off.

## Mixer Instant FX

The five center buttons are separate from the two top FX strips.
**Check your profile:** djay 6 toggles Instant FX; djay 5 uses a hold.

### Assign and play effects in djay 6

Out of the box, **FILTER** selects Filter, **FX 1** selects Echo FX and
**FX 2** toggles Instant FX 1. **FX 3** and **FX 4** are unassigned.

1. Hold **Shift** on the side whose screen you want to use. Press **FILTER**
   or one of the four center FX buttons.
2. Turn **MOVE** to browse 15 Mixer FX, four Instant FX slots or **Unassigned**.
   The top row shows the current assignment. The orange highlight is your
   proposed change.
3. Press **LOOP** to save or **MOVE** to cancel. Assignments survive a
   restart. Replacing a Mixer FX with another can immediately change the
   effect on decks using that button.

![Assign FX: Filter is still assigned and Bandpass is highlighted for confirmation](images/s4-djay6-fx-assignment.png)

**Mixer FX — select an effect, then switch it on.** Tap its button to
select it on all four decks. For just one deck, hold the button, press
that channel’s **ON**, then release the button. Press **ON** on its own
to turn the selected effect on or off for that deck.

**Instant FX — choose targets, then toggle.** All decks start disarmed.
Hold **Shift** and press the channel **ON** for each deck you want.
While holding Shift, orange means armed and dim white means disarmed.
Release Shift, then tap the assigned Instant FX button once to start the
effect and again to stop it. **Releasing the button doesn’t stop it.**
Turn the effect off before changing targets.

**Example:** To use Instant FX 1 on decks A and B with the default layout,
hold Shift, tap A’s and B’s channel ON buttons, release Shift, then tap
the center **FX 2**. Tap **FX 2** again to end it.

**Reading the lights:** An orange center button is assigned to Instant FX;
it doesn’t tell you the effect is running. With Shift released, an orange
channel ON means an Instant FX is active on that deck. Otherwise ON shows
the selected Mixer FX button’s color, bright for enabled and dim for off.
FILTER is cyan; FX 1–4 are red, green, yellow and blue. A Mixer FX button
brightens when all four decks confirm that selection. A dark channel ON can
mean missing feedback, not a muted channel.

### Hold an effect in djay 5

1. Press each channel **ON** without Filter selection armed to arm that deck.
   Press again to disarm it. Several decks can be armed together.
2. Hold a mixer FX button 1-4 to apply its assigned Djay Instant FX to all armed
   decks at once.
3. Release to end the effect on every deck where that press began.

Only A starts armed. For A and B together, press B's ON; press A's ON too if
you want B alone. You can disarm all four decks: an FX press then does nothing
until you release it and make a new press with a deck armed.

Changing the armed decks during a hold affects the next FX press, not the
effect already held. Bridge Stop also releases every held effect. The central
FX button lights when Djay reports that effect active on any armed deck;
each channel's ON can still show an active effect after that deck is disarmed.
These are per-deck effects, not routing into a shared effect bus.

## Pads and sample banks

| Mode | Pads | Shift |
| --- | --- | --- |
| HOTCUE | Trigger/set hotcues 1-8 | Clear the corresponding hotcue |
| SAMPLES | Trigger sampler players | Stop their playback |
| STEMS | Pads 1-4 mute; pads 5-8 solo | Pads 1-4 exclusive solo; pads 5-8 stay ordinary solo |

A/C share sampler bank 1; B/D share bank 2. Selecting another deck on the same
physical side does not give you an independent new sample bank.

### Magic Cue Points and pre-triggering

With **djay 6**, press **HOTCUE** to return from another pad page. Press
it again on the Hot Cue page to switch between regular Hot Cues and Magic
Cue Points. The button should light **white** for regular Hot Cues and
**cyan** for Magic Cue Points. It shows the deck color until the bridge
knows which bank is active.

**Known issue: djay 6 sends inconsistent Magic Cue feedback.** The button
color may not match the active bank. For example, it can stay cyan after
you switch back to regular Hot Cues. Switching away and back may refresh
the light. **Check the active bank in djay before clearing a cue.**

To try a scheduled start, play a track on the other deck. Hold **REC** on
the side you want to start and press **PLAY**, or press a cue pad on the
Hot Cue page to schedule that cue. Djay handles timing. Release isn’t a
cancel command. Leave **Shift** up: **Shift+pad still clears the cue**.

**REC** alone doesn’t record a set. In djay 5 it calls **Record Sample**,
which has a known issue. Use djay’s onscreen recorder for your mix.

### Mute and solo stems

The STEMS columns are **Drums, Bass, Harmonic, Vocals**, in that order. The
lower four pads solo the same columns. Shift makes the upper row **ONLY**
so you can select one stem exclusively. On older bridge builds,
MUTE is a mode-selection alias for STEMS, not a whole-deck mute.

Neural Mix availability depends on the track and Djay support. The screen
reports actual mute/solo state; ON in a MUTE tile means that mute is active.

In current builds with the updated Djay mapping, **STEMS** still selects this
pad layer, but **either MUTE button** toggles Djay's global **Mute/Solo Echo
Out** setting without changing the pad mode. Both MUTE LEDs show bright white
when Djay reports the setting is on, dim white when it is off, and stay dark
until the state is known. Use a Djay mapping that supports Mute FX.

### Route Manual FX to stems

1. Select a deck, then press **STEMS** to open the mute/solo pads.
2. Press **STEMS** again to open **STEM FX**. The STEMS button turns purple.
3. Press pad **5, 6 or 7** to choose Manual FX slot 1, 2 or 3.
4. Press pads **1-4** to toggle the available stems for that slot, or pad
   **8** to route it to the whole deck. More than one stem can be on.
5. Press **STEMS** again to return to mute/solo.

![Stem FX on deck A, FX 2, with INST and VOX on](images/s4-stem-fx.png)

The screen and pads follow Djay's reported routing, including changes made in
Djay. Blank stems are unavailable; `?` means the route is not yet confirmed.
If the stem layout is unknown, route pads do not send commands. Install and
select the matching new mapping for these controls and their feedback.
Windows Direct HID provides the pads and LEDs without a screen.

In either three-stem layout the screen labels are **DRUM / HARM / VOX**.
If Djay is set to Drums / Bass / Melodic, **HARM** represents Bass and
**VOX** represents Melodic. Check Djay if you are unsure which layout is active.

## Jog wheels and feel

**JOG** toggles Vinyl: red enables top-touch scratching; blue keeps bend/nudge
behavior. Normal mode starts with Vinyl on, TT mode with Vinyl off. Each mode
remembers its last Vinyl choice during the session; separate startup options
are in Jog settings.

**TT** toggles motorized playback on each physical side. It starts off whenever
the bridge starts. Its lamp is red, bright when enabled and dim when disabled
(or dark if inactive lamps are set dark). See [motorized playback](#testing-motorized-playback).

Hold **Shift** and turn the jog to seek. In TT mode, hold Shift first, then
touch and turn the platter top; lifting your hand ends seeking even while the
wheel coasts. If you started a gesture before pressing Shift, release it first.
**GRID+jog** edits the beat grid instead of nudging.

### Change physical resistance

The Jog settings have different layouts for the two bridge modes:

- **NI Bridge:** **NI-managed platters** offers **NI jog wheel tension**.
  It adjusts both wheels live. Higher values increase rim resistance in JOG;
  it does not tune TT drive, braking or the Direct HID settings.
- **Direct HID:** **Jog wheel feel** provides Wheel tension, and
  **Motorized platters** provides TT force and response settings. Save and
  restart to apply these settings.

In **Direct HID > Jog > Jog wheel feel > Wheel tension**:

| Setting | Effect |
| --- | --- |
| Assist, -100 to -1 | Helps a wheel's movement while its metal top is touched |
| Neutral, 0 | No added tension |
| Brake, 1 to 100 | Resists movement, including after release |

Both wheels share the setting but respond independently. It isn't assigned to
a mixer fader or saved per deck. The app defaults to **-77**, toward Assist.
Use **Save preferences** for the next Start,
or **Save and restart** while running. No mapping export is needed.

### Change Djay's scratch/bend response

The Jog **Scratch and pitch bend mapping** section sets Djay's **Speed** and
**Reaction**. Defaults are **2.7% / 150%** for Scratch and **2.7% / 17%** for
pitch bend. **Touch-scratch direction** offers Normal or Reversed.

These change software response, not motor force. Save, use **Install Djay
mapping...**, then import and select the new mapping in Djay. Restarting alone
doesn't apply mapping changes. Haptic cue points aren't available.

### Backspin detection

In **Jog > Backspin**:

- **Detection** lets a sharp backward flick continue scratching after you lift
  your hand, following the wheel's real movement. It works during Scratch in
  Normal Vinyl mode and TT mode, including TT's low-speed Scratch with Vinyl off.
  Ordinary nudging, seeking and GRID don't trigger it.
- **Detection threshold** sets how sharp the flick must be. Raise it if
  ordinary scratches trigger backspins; lower it for easier detection. The
  default is **150000 counts/s^2**.
- **Extra scratch speed** adds speed during a detected backspin. The default
  is **5.2%**; **0%** keeps normal scratch travel. Keep normal Scratch speed
  matched to the mapping selected in Djay.
- **Motor assistance** in Direct HID helps the wheel during detected backspins in Normal
  mode only. It defaults on at **100% strength**. Lower the strength for less
  help, or use 0% or turn it off for none. TT uses its own playback assistance.

The screen shows **BACKSPIN** and the affected deck. After release, motor
assistance fades out within one second, but scratching can continue while the
wheel coasts. Retouching, stopping or reversing the wheel ends the backspin.
A top-touch backspin stays with its original deck if you change focus. A TT
Vinyl-off backspin cancels on a deck switch; otherwise Scratch can continue
until the wheel regains forward speed.

NI Bridge offers detection and extra scratch speed, but not backspin motor
assistance; those controls do not change NI platter force.

Apply changes with **Save and restart**, or save while stopped for the next
Start. No mapping export is needed. To compare motor strength, repeat the
same flick and release while keeping tension and Scratch speed increase fixed.
The controls don't change the running bridge until applied.

### Testing motorized playback

Motorized playback is experimental. Its feel differs from Traktor, and it
isn't fully verified for live use.

1. Install and select this app's matching mapping under a new filename. TT
   needs its Internal-mode feedback; keep your custom mappings intact.
2. Load a track and select **Internal / INT** in Djay, not THRU or DVS control.
3. Press **TT** on the desired side. Rotation follows playback on that side's
   selected deck. The default target is **33 RPM**.
4. Pause the deck or switch TT off to stop powered rotation. There is no
   automatic time limit.

**Turn TT off or Stop bridge before quitting Djay.** Closing Djay alone may
leave the last reported playing state active. Stop releases scratch holds
and clears motor force.

The detailed force, braking and nudge settings below apply to **Direct HID**.
In **NI Bridge**, NI manages TT drive and braking; these settings cannot tune
them. Use the NI tension control for JOG rim resistance instead.

With Vinyl off, slowing the wheel bends the track down and speeding it up
nudges it forward. Small deviations within **2.25 RPM** of target produce no
pitch bend. The wheel must first settle near target speed before bending works.

The **Switch to scratching below** setting sets when slow rotation changes from
pitch bend to Scratch. Its default is **1% of target speed**, or **0.33 RPM** at
33 RPM.
This is an adjustable handoff point, not a verified minimum playback speed in
Djay. An abrupt stop can enter Scratch sooner. Once Scratch starts, keeping
your hand on the top retains it through forward and reverse strokes. After
release, it returns to pitch bend as the wheel recovers forward speed, at
2.33 RPM with the default settings. A fast forward nudge doesn't automatically
switch to Scratch; enabling Vinyl lets top touch select Scratch directly.

On a paused, loaded Internal deck, turning the platter moves the track in
Scratch even with Vinyl off and without top touch. The motor stays neutral.
You can also touch and turn a newly loaded Internal track before pressing Play.

The motor continues helping forward movement while you brake, hold or reverse
the wheel, easing off near target speed. Tension and backspin assistance don't
add extra force in TT mode.

In **Jog > Motorized platters**, start with **Base force** to adjust the
baseline motor drive. The default is **7,000 force units**. Move toward Weak
for a gentler push or Strong for a stronger push; speed-based drive and
corrections are added on top, up to the maximum force.

**Pitch bend response** has separate Braking and Nudge controls:

- **Strength** changes how strongly the track slows down or speeds up for the
  same platter movement. Defaults are **10x braking** and **3x nudge**.
- **Shape** changes the response to small movements. Lower values emphasize
  them; higher values make them gentler. Defaults are **1 for braking** and
  **1.6 for nudge**.

Use **Vinyl at startup** to choose the Normal and TT startup states. Open
**Advanced settings** for target speed, the scratch handoff, maximum force
and detailed motor tuning. Close it to hide those controls without changing
their values. **Restore defaults** resets
the motorized platter controls, including response and advanced settings,
in the editor. It leaves wheel tension, backspin and mapping settings alone.

Save while stopped for the next Start, or use **Save and restart** while
running. These controls aren't live and don't need a new mapping.
Detailed motor tuning and limits are in the
[bridge function reference](reference/bridge-function-reference.md#current-source-motorized-playback-testing).

#### See what braking is doing

Open **Diagnostics > Live platter diagnostics** with the full-controller
profile. The readings work at any log-detail setting.

- **Measured speed** is physical RPM, including while paused or scratching.
  Negative values mean reverse rotation.
- **Bend output** is the pitch bend rate sent to Djay. Negative means slowing;
  zero means no net pitch bend. It isn't a measurement of audible playback speed.
- **Mode** shows Bend, Scratch, Paused scratch, Seek, Grid, TT Off, or a waiting
  or blocked state. Waiting can mean the wheel hasn't settled near target yet.
  Manual scratch means a newly loaded track is ready for top-touch movement.
  Zero bend output during Scratch is normal.

Stale or stopped readings aren't current measurements. If TT is lit but the
wheel won't turn, check the track is loaded, playing and Internal, then confirm
the matching mapping and restart the bridge.

## Screens and feedback

HOTCUE and SAMPLES show **JUMP / LOOP / KEY / RANGE**. STEMS shows the
mute/solo legend. The selected A/C or B/D deck supplies the corresponding screen.
There is no title, artwork, BPM, time or waveform display.

### Tempo fader pickup

When the physical tempo fader and Djay's fader disagree, a persistent mismatch
turns the detent LED red. Move the physical fader toward Djay's position to
pick it up without a jump. The detent LED is blue when both are centered.
Brief differences while Djay follows the fader do not trigger a warning.

![Tempo pickup at 44% of fader travel, with JUMP 8, LOOP OFF and KEY 9A](images/s4-tempo-pickup.png)

On the HOTCUE and SAMPLES screen, moving away from where the mismatch began
replaces RANGE with a light-red **PICKUP** tile. The arrow represents the
physical fader and points toward the target tick. The percentage is the
remaining fraction of full fader travel, not a BPM change. Returning to the
starting position restores RANGE, but the LED stays red if pickup is still
needed. Reaching the target clears both warnings. Djay controls pickup.
RANGE shows the configured range, not a temporary expansion applied by Djay.

Use the matching mapping if your current one predates tempo pickup feedback.
On Windows the LED works in both modes, but the display requires NI Bridge
with active screens. See the [screen reference](guides/screens.md#info-page-hotcue-and-samples).

| Indication | Read it as |
| --- | --- |
| Pulsing deck selector / SELECT | MOVE is choosing jump size, not a connection fault |
| LOOP OFF | Loop off; no inactive size received. [Set up OSC](#show-the-next-loop-length-with-osc) for a preview in djay 6 |
| KEY `--` | Djay reports no musical key |
| KEY `?` | Missing/unrecognized key feedback |
| FX SYNC / blinking FX control | A shared knob needs pickup, or its feedback is missing |
| BACKSPIN A/B/C/D | That wheel is in a detected backspin owned by the named deck |
| Red running status icon on macOS | Requested screens are blocked/failed; check the Screens tab |

Normal-mode rings advance during playback, follow scratching and freeze when
paused and untouched. Playback animation resumes from the same position after
a scratch. Set its speed with **LEDs > Jog rings > Chase revolution**; it
doesn't show the track's actual position. TT rings follow physical wheel
rotation. Loop flashing is available in Direct HID and in macOS NI Bridge,
but not Windows NI Bridge.

### Track-end warnings and brightness

In djay 6, the ring for the selected deck cycles through **cyan, orange
and magenta** when djay reports the track is near its end. This overrides
loop flashing, even if djay shows no onscreen warning. It isn’t a countdown.
In **Settings → LEDs**, change the three colors or turn off **Flash when a
track is ending**.

**Active brightness** and **Idle backlight** adjust white and colored lights
together. Level 0 is the dimmest lit level, not Off.

See the [screen reference](guides/screens.md) and [LED reference](guides/led-feedback.md)
for more detail.

## Settings: what needs saving or a new mapping?

For LED brightness options available in your build, see the
[LED settings guide](guides/led-feedback.md#change-preferences-afterward).

| Change | How to apply it |
| --- | --- |
| LED colors, brightness, meter appearance | Save preferences while stopped, or Save and restart while running; no mapping export |
| Direct HID jog tension | Same save/restart actions; no mapping export |
| NI Bridge jog tension | Adjust live in Jog; no mapping export |
| Jog scratch/bend Speed, Reaction or touch-scratch direction | Save, export with Install Djay mapping..., import and select that new mapping in Djay |
| Backspin detection, threshold, speed increase or motor assistance | Save preferences while stopped, or Save and restart while running; no mapping export |
| TT startup Vinyl, braking/nudge response, floor or motor tuning | Same save/restart actions; no mapping export |
| macOS Direct HID screens and NI handover | Screen controls save immediately; use their live actions |
| NI Bridge screens | Start or stop the bridge; no separate screen toggle |
| Djay 6 Mixer FX assignments and Deck FX Selection | Confirm with LOOP on the S4. No new mapping or restart needed |
| FX takeover or OSC | Change while stopped, save and start. No new mapping if you already have this version’s djay 6 mapping |
| A build with changed MIDI bindings/feedback | Install and select its matching mapping under a new filename; follow the platform startup steps above |

Mapping export uses the current Jog editor values. Saving or restarting alone
does not change Djay's selected mapping. Preserve custom maps when importing.

LED and Palette preferences can be imported/exported. These LED exports are
not a backup of every app preference or your custom Djay mapping.
Saved settings survive app updates. On macOS preferences are under
`~/Library/Application Support/S4 MK3 Bridge/`; on Windows they are under
`%LOCALAPPDATA%\S4 MK3 Bridge`. Normal setup does not require editing them.

## Troubleshooting

| Symptom | First action |
| --- | --- |
| No controls or LEDs | Check power/USB, running status and the [profile and MIDI device](#choose-your-djay-profile). Rule out a second bridge instance |
| FX button does nothing | In djay 6, check its assignment and hold Shift to check armed decks. FX 3 and FX 4 start unassigned |
| LOOP still shows OFF | Check [OSC’s active destination](#show-the-next-loop-length-with-osc), then change the inactive length once and back |
| Changed mapping or restarted/reconnected Djay | On macOS restart the bridge; on Windows, if feedback is missing, reopen Djay while the bridge is ready |
| Channel level/EQ did not match at startup | Confirm the matching mapping and feedback; on Windows reopen Djay while the bridge is ready, on macOS restart the bridge. Check the excluded controls separately |
| FX knob seems ignored or blinks | Check its target deck, then cross the software pickup value; missing feedback needs the matching mapping |
| Jumps are one beat after Shift+MOVE | Confirm JUMP feedback and the matching mapping before relying on size restoration |
| Preview stays playing | Stop Preview with the mouse to resynchronize the held workflow |
| Screens show logos, stay dark, or status is red | Check mode and screen status. On macOS Direct HID use the Screens handover controls; on Windows NI Bridge keep NIHardwareService running and check Diagnostics |
| Return to Traktor after a macOS Direct HID crash | Use Restart Native Instruments screen driver; accept Stop bridge & restore NI driver if prompted |
| macOS: bridge stopped unexpectedly | If the S4 menu says **Restarting bridge**, let it retry or choose **Stop bridge** to cancel. If it doesn’t recover, choose **Start bridge**. In builds with automatic recovery, a yellow S4 icon means there was an error this session; Settings shows the restart count beside Start/Stop. Use **Show last failed run in Finder** to find the log |
| USB was disconnected or the S4 MK3 was not found | Connect USB and the S4 power adapter, then choose **Start bridge**. On macOS, a **No S4 MK3 found** error skips automatic retries |
| Windows: Basic Loopback unavailable | Close MIDI apps and follow the Microsoft Preview 14 steps in [Windows setup](#windows-setup); reopen the bridge and check again |
| Windows: missing lights or feedback after Start | Wait for **Bridge: ready**, then fully quit and reopen djay. Check that the mapping for **Traktor S4 MK3 Bridge (BLOOP)** is selected |
| Windows: NI screens unavailable | Select NI Bridge while stopped, leave NIHardwareService running, then check **Screens: active**, the displays and Diagnostics. Direct HID has no screens on Windows. Do not stop the service or replace its display driver to bypass a failure |
| Windows: Stop is unconfirmed or Start stays disabled | Check Diagnostics. If connection removal failed, **Stop** retries cleanup. Do not remove unrelated MIDI ports or delete the bridge's ownership record |
| Windows: **NI recovery pending** | Use **Review NI recovery** in the tray and retain the error details. Do not clear the saved state or change the NI service to bypass it |

Brief input gaps suspend tension until fresh movement arrives. If the bridge
stops with an error, keep the diagnostics and report what was happening on
the controller when it stopped. On macOS builds with automatic logging,
**Show bridge logs in Finder** also finds earlier runs after you quit and reopen
the app. Review logs for private information before sharing them.

If Djay shows a key but the latest S4 build shows `?`, retain the track and
record the deck, title and Djay key before restarting. For a report, also
include app version, Windows or macOS version, Djay version and selected
mapping name.
Copy relevant Diagnostics output and check it for private information.

## Intentional differences and limits

- LOOP and MOVE have independent lengths unless you select **LOOP SIZE** in djay 6.
- Shift+SYNC changes global range; it does not lock one deck's tempo fader.
- REV and Slip are independent.
- Channel FX1/FX2 choose manual control targets, not shared audio buses.
- In djay 5, Filter then ON changes EQ mode. In djay 6 use **Stems EQ**
  in Controller Settings; **Shift+ON** targets Instant FX.
- MUTE is not a held modifier; current builds use it for the
  global Neural Mix echo setting instead of the older STEMS alias.
- The main FX ON and REC have the limitations described above.
- EXT switches fixed decks between THRU and Internal. DVS enable and input
  assignments remain manual; this isn't Traktor's factory input workflow.
- Djay may combine very rapid separate jump commands.

For every binding and lower-level detail, use the
[bridge function reference](reference/bridge-function-reference.md). The
[Traktor comparison](research/djay/traktor-djay-comparison.md) explains the factory
differences.
The [issue checklist](issues.md) tracks remaining work.
