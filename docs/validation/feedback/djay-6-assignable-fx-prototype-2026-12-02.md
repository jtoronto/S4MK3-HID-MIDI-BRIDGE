# Djay 6 assignable FX prototype

Experimental Apple Silicon standalone profile. This is separate from the
fixed Djay 6 profile and the default Djay 5 profile. Stop the regular bridge
and arrange an attended screen test before starting it.

```sh
dist/djay6-assignable-prototype/s4mk3-hid-midi-bridge \
  --midi full --djay6-assignable --screen-control-stdin --jog-config \
  dist/djay6-assignable-prototype/jog-no-assist.json --seconds 300
```

After the bridge reports ready, enter `S4_SCREEN_CONTROL 1 ON` and verify
actual content on both panels. If the displays stay dark, see the
[fixed-profile handoff observations](djay-6-s4-prototype-2026-12-02.md).
Select only the matching `Djay 6 Assignable FX.djayMidiMapping` for the
`S4Djay6Assign` endpoint. Do not overwrite either older mapping.

1. Hold either Shift and press FILTER or FX1–FX4. The menu opens on that
   side and shows the **current** assignment separately from the highlight.
2. Turn **MOVE** to scroll. Press **MOVE** to cancel; reopen and check that
   the assignment did not change. Press **LOOP** to confirm a new choice.
   None of these menu actions should fire an effect, change the jump
   setting, or engage a loop on that side.
3. Assign FX3 to Echo FX and verify a tap recalls it globally. Then hold
   FX3, press a mixer strip ON, and verify only that deck changes and that
   releasing FX3 does not apply the effect globally.
4. Assign FX4 to Instant FX 2. Hold Shift and press a strip ON to arm it,
   then release Shift and verify two FX4 presses toggle slot 2 on and off
   on that deck only. Release by itself must not toggle it.
5. Stop with `S4_BRIDGE_CONTROL 2 STOP` (or Ctrl-C). Switch off any Instant
   FX still active in djay before ending the test.

The menu offers Filter, Echo FX, Instant FX slots 1–4, and Unassigned.
Defaults are FILTER → Filter, FX1 → Echo FX, FX2 → Instant FX 1;
FX3 and FX4 start unassigned. Assignments are session-only and reset
on process restart. See the attended hardware results below for the scope
of verification.

## Offline verification

- Strict Clippy and 785 offline tests passed; the live virtual MIDI test
  was excluded. The translator test exercised MOVE scroll, cancel winning
  over simultaneous confirm, and a confirmed assignment taking effect on
  the next press. Menu input emitted no MIDI in those scenarios.
- The packaged arm64 CLI exported a valid plist for `S4Djay6Assign`
  with unique input addresses and all four Instant FX slots per deck.
  The default Djay 5 and fixed Djay 6 exports matched their pre-change
  files byte for byte.
- The offline CLI render is included as `djay6-fx-assignment.ppm` in the
  package. It shows the existing `FILTER` assignment separately from the
  highlighted `INSTANT FX 1` choice.

## Attended hardware checks

The results in this section are for the standalone engine, not the
menu-bar app wrapper.

- The packaged profile received djay MIDI feedback on `S4Djay6Assign`;
  delayed screen enable acknowledged `active`. The operator confirmed
  left Shift + FX3 opened the menu on the left with `CURRENT: UNASSIGNED`,
  MOVE rotation changed only the highlight, and MOVE press canceled without
  an observed change in djay.
- The operator confirmed that selecting `ECHO FX` and pressing LOOP
  saved FX3's assignment. Reopening showed `CURRENT: ECHO FX`; the
  confirmation did not fire an effect or change loop or jump settings.
- In the second attended run, the operator confirmed that tapping FX3
  recalled its reassigned Echo FX globally. Holding FX3 and pressing
  strip 1 ON changed only Deck A, with no global recall on release.
- The operator assigned FX4 to Instant FX 2, armed Deck A with Shift +
  strip 1 ON, and confirmed that two unshifted FX4 taps toggled slot 2
  on and off on Deck A only. Releasing FX4 did not toggle the effect.
  The input log corroborated the physical FX3 chord and FX4 sequence.
- Left-side menu operation and the Deck A route were tested; right-side
  navigation and other deck targets were not physically exercised.
- The first run exited normally at its time limit. The second run
  acknowledged managed STOP request 2 and exited with status 0. No bridge
  process remained. The dedicated mapping was verified byte-for-byte
  and left installed; no existing mapping was overwritten.

## macOS menu-bar trial

Open **S4 MK3 Bridge FX Trial** from the local Apple Silicon package
after quitting any other bridge instance. In **Settings → Bridge**,
select **Direct HID** and **Djay 6 — Assignable FX (Trial)** while stopped.
Leave screens enabled; the trial requests them after the bridge reports
ready. Start the bridge, then select the installed **Djay 6 Assignable FX**
mapping for `S4Djay6Assign` in djay. If the mapping is absent, use
**Install Djay mapping…** in the trial app; it will not overwrite an
existing file. The trial uses separate app preferences and keeps FX
assignments only until the bridge stops.

The app wrapper was verified offline with 96 Swift tests, including a
child process that checks the profile flag and delayed screen request.
The locally ad-hoc-signed app, ZIP, DMG, and bundled mapping identities
were checked. The packaged app was not started on hardware.
