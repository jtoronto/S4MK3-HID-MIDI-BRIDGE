# Djay 6 physical S4 prototype

December 2, 2026. Experimental macOS CoreMIDI profile, not a release.
Use the standalone binary and matching Djay 6 mapping together. The
default profile and its matching mapping remain Djay 5.

## Attended setup

Stop the regular bridge and competing diagnostics. Keep playback stopped
and audio muted during setup. Do not switch profiles while the bridge is
running. From the repository root:

```sh
dist/djay6-s4-prototype/s4mk3-hid-midi-bridge \
  --midi full --djay6 --screens --until-stopped
```

Import `dist/djay6-s4-prototype/Djay 6 Mixer FX.djayMidiMapping` once and
select it for `S4Djay6FX`, not the existing Djay 5 endpoint. Give djay
time to attach and verify a harmless input before operating. To test
OSC, start with `--djay6-osc-port 19100` as well and use djay’s
localhost OSC destination. No snapshot is assumed. Do not enable
platter motors for this test.

## What to check

- Tap Filter or FX1 to select plain Filter or Echo FX across the decks.
  Hold either and press one deck’s ON: only that deck should change,
  and release must not apply it globally. FX3/4 are inactive in this
  test layout. If both recall buttons are held, Echo takes priority and
  neither release becomes a tap.
- Shift+ON arms a deck for Instant FX; all decks start disarmed. The
  ON LEDs indicate the arm state under Shift. Hold FX2 for slot 1 and
  release it after changing the arm set; only the original targets
  should receive release. No armed deck means no effect.
- Press HOTCUE twice from a different pad page: enter Hot Cue, then
  toggle banks. Check the visible pads, not a bank LED. Hold REC and
  press a cue or PLAY to schedule it. Test with disposable cues;
  Shift+pad still clears. REC alone must not trigger recording.
- Check MOVE labels `128`, `PHRASE`, and `LOOP SIZE`. With a confirmed
  setting, Shift+MOVE should restore it after its one-beat move; without
  a confirmed setting, it uses the current size without changing it.
- Change LOOP length with looping off. With OSC, the addressed S4
  display should update (for example `8 . OFF`). With no OSC or no
  observed size, expect `OFF`. Active length still uses MIDI; neither
  LOOP nor MOVE depends on OSC.

End with Ctrl-C, remove only the prototype mapping if no longer
needed, and restore djay’s settings. The assignment editor, per-deck
FX assignment LEDs, Magic Cue bank LED and physical acceptance are not
part of the verified build evidence.

## Build verification

- The standalone Apple Silicon executable exported the Djay 6 mapping for
  `S4Djay6FX`; `plutil -lint` passed. Its default mapping was byte-identical
  to the pre-change export (SHA-256
  `367f2d4111454066c185b2f8cee6e29c99d024f525419f5a3d15eb2b6f6b15c2`).
- The offline Rust run passed 776 tests with the live virtual-MIDI test
  excluded. After the preview CLI argument fix, strict Clippy, formatting,
  and both existing screen CLI tests passed again.
- The packaged executable's `--djay6 --generate-screen-previews` exported
  57 rasters, including `djay6-128-inactive-unknown.ppm`,
  `djay6-phrase-inactive-8.ppm`, and `djay6-loop-size-active-4.ppm`.
  The default export retains 54 images. The three new rasters show,
  respectively, `128 / OFF`, `PHRASE / 8 . OFF`, and `LOOP SIZE / 4`.
- These are software and renderer checks. No physical S4, live djay,
  controller LEDs, or attended screen output was exercised by this build.
