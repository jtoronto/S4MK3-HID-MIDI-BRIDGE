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
  ON LEDs indicate the arm state under Shift. FX2 presses toggle slot
  1 on the armed decks; release does not switch the effect off in djay.
  Test the off toggle before changing the armed decks. No armed deck
  means no effect.
- Press HOTCUE twice from a different pad page: enter Hot Cue, then
  toggle banks. Check the visible pads, not a bank LED. Hold REC and
  press a cue or PLAY to schedule it. Test with disposable cues;
  Shift+pad still clears. REC alone must not trigger recording.
- Check MOVE labels `128`, `PHRASE`, and `LOOP SIZE`. With a confirmed
  setting, Shift+MOVE should restore it after its one-beat move; without
  a confirmed setting, it uses the current size without changing it.
- Change LOOP length with looping off. With OSC, the addressed S4
  display should update with just the length (for example `8` on a dark
  tile). Green indicates an active loop. With no OSC or no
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
  respectively, `128 / OFF`, `PHRASE / 8` on a dark tile, and
  `LOOP SIZE / 4` on a green tile.
- These are software and renderer checks. No physical S4, live djay,
  controller LEDs, or attended screen output was exercised by this build.

## Attended startup checks

- At 19:42 UTC, Direct HID and the `S4Djay6FX` CoreMIDI endpoint reported
  ready with OSC disabled and both platter modes off. Screen interface 4
  could not be claimed while `NIHardwareAgent` was running.
- At 19:44 UTC, after the operator quit the agent, the retry again reported
  HID and MIDI ready and did not repeat the screen claim error. The operator
  reported both panels completely dark, including their backlights. This is a failed visual check,
  not evidence that any particular screen transfer succeeded. Both bridge
  runs were stopped. Mapping attachment and new gestures remain unverified.
- A delayed enable after HID readiness returned `S4_SCREEN_STATUS 1 active`,
  but both backlights stayed off. Managed STOP exited successfully and no
  prototype process remained. The run had zero MIDI feedback messages; it
  did not establish djay attachment. Next check: controller power cycle
  with the prototype stopped.
- The operator confirmed both backlights lit during standalone startup
  after the power cycle. This establishes that both panels can light;
  it does not establish that the bridge can take over the displays.
- In the post-power-cycle run with OSC disabled, the bridge started with
  screens inactive. After HID readiness, `S4_SCREEN_CONTROL 1 ON` returned
  `active`, and the operator confirmed both panels showed bridge content.
  This passes visual handoff in that sequence; it does not isolate why
  the earlier attempts stayed dark.
- The operator reported no LOOP response and an empty MIDI mapping table.
  The packaged mapping passed `plutil -lint` and declares `S4Djay6FX`.
  No prototype mapping was found by name in djay's MIDI Mappings folder.
  The bounded run exited normally with zero input events, emitted MIDI
  messages, and feedback messages. The empty table and missing mapping
  need to be addressed before another functional check; the counters do
  not establish that a physical LOOP press reached the bridge.
- With the prototype stopped, the packaged mapping was installed as a
  new file in djay's MIDI Mappings folder and verified byte-for-byte.
  No existing mapping was overwritten. djay attachment remains unverified
  until the next attended run.
- After installation, the next run reported MIDI feedback received and
  acknowledged the delayed screen enable. With OSC off, the operator
  confirmed a physical LOOP press produced green `8` and a second press
  returned the tile to dark `OFF`. This verifies mapping attachment,
  physical input, and the active/inactive MIDI display path on the tested deck.
- In the same OSC-off run, the operator confirmed that changing djay's
  Beat Jump setting to 128 beats, Phrase, and Loop Size displayed all three
  matching labels on the physical S4.
- In the same run, FX1 recalled Echo FX globally. Holding FILTER
  and pressing the Deck A mixer ON button had no observed effect in
  djay. All four ON LEDs were dark. The profile only lights an ON LED
  while Shift is held and that channel is armed; ordinary darkness
  does not indicate whether the input was received. The HID log shows
  FILTER held across a `mixer_ch3_fx_select` press; the prototype routes
  that input to Deck C, not Deck A. A separate `mixer_ch1_fx_select`
  press was recorded with FILTER up. Deck A chord response and MIDI
  delivery for the channel 3 chord remain unverified.
- A passive CoreMIDI capture verified the channel 1 retry. FX1 sent
  global Echo `94 4b 7f` / `84 4b 00`. Holding FILTER and pressing
  strip 1 ON sent only Deck A Filter `90 4a 7f` / `80 4a 00`, with
  no global Filter pulse on release. The operator confirmed only Deck A
  changed to Filter.
- The Instant FX check incorrectly expected a momentary effect. The
  operator clarified that `instantFx1` is a toggle. The capture showed
  Deck A note 16 on and note 16 off on FX2 release even after the arm
  transferred to B; the next FX2 press and release went to Deck B.
  Deck A staying on was not a missing release or a failed note-routing
  check. A second press while A is armed should toggle it off; that
  physical check was not made. The prototype and passive monitor exited.
- With localhost OSC enabled, the operator saw dark `OFF` with djay's
  inactive loop length initially set to 8. Turning the physical LOOP
  encoder changed the selection to 16, and `16` appeared on the S4.
  This verifies a live inactive-length update without assuming a startup
  snapshot. Deck A's JUMP tile stayed on `PHRASE`, and Deck B's
  display did not change. Independence with JUMP set to `LOOP SIZE`
  was not checked in that run.
- On the same run the operator confirmed that SAMPLE → HOTCUE entered
  Hot Cue mode, the next HOTCUE press switched banks, and REC held across
  pad 3 queued the visible cue. Physical button edges corroborate the
  sequence. REC+PLAY, cancellation, and Shift+pad clear were not tested.
  The run exited normally at its time limit and released UDP 19100.
- In the final OSC run, the operator confirmed that changing the inactive
  loop length left JUMP on `LOOP SIZE` and Deck B unchanged. REC+PLAY
  scheduled playback on Deck A with Deck B already playing; the operator
  did not observe a scheduled start before Deck B was playing.
- The FX2 retry showed no effect or arm light. The HID log showed FX2
  and strip 1 ON presses, but no Shift edges during that sequence.
  All decks start disarmed, so this was not a valid two-press toggle
  check on an armed deck. The toggle behavior remains unchanged.
- In the armed retry, the operator confirmed strip 1 ON lit green with
  Shift held and that two FX2 taps toggled slot 1 on and off. The input
  log confirms Shift + strip 1 ON followed by two unshifted FX2 presses.
  Managed STOP exited normally; no prototype or MIDI monitor process
  remained, and UDP 19100 was free. The dedicated Djay 6 mapping remains
  installed alongside the existing mappings.
