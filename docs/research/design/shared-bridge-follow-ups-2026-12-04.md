# Shared bridge follow-ups

December 4, 2026. Separate from the Djay 6 feature plan. These items apply
to shared full-controller behavior, not to a new profile or controller mode.

## 1. Lamp brightness and LED settings

The operator independently tried the **Active lamp brightness** and
**Inactive lamp brightness** controls and saw no apparent change. The
original reporter likely tried the same controls, but that is unconfirmed.
Treat the lack of visible change as an observed symptom, not as proof of
which part of the settings-to-hardware path is at fault.

The macOS app exposes two pairs of brightness controls. The fixed-color
lamp settings primarily affect Play, Shift, active REV/FLX, and active EXT.
The renderer converts their 0–127 scale into four lit steps (zero is off).
The palette settings select a step directly (0–3) for most colored buttons,
pads, and rings; some white lamps and idle states also use that path. On the
palette scale, 0 is the lowest lit level, not off. Inactive Display can mask
some idle settings, and unknown feedback stays dark on software-state lamps.

Mixed Quantize State affects only the Quantize lamp. The current renderer
lights it bright when all four deck states are known and on, dark when any
state is unknown, and uses this preference otherwise—including when all four
are off. The label doesn't describe that last case.

- Isolate the symptom using extreme settings on the same lamps: use held
  and released Shift as a local-state control, then check Play with known
  djay state. Verify the preferences were applied and trace the saved
  values through the worker to the emitted report bytes. Compare those
  bytes with physical brightness in an attended check. Check both Direct
  HID and NI-Bridge where supported.
- If the bytes change but hardware brightness doesn't, investigate hardware
  behavior before changing renderer logic. If the issue is just scope or
  quantization, fix the settings UI rather than presenting 127 distinct levels.
- Prefer one understandable active/idle brightness pair if hardware checks
  support it. Retain separate controls only where they serve a clear purpose.
  Decide whether Quantize needs its own idle policy or can use Inactive Display.
  Preserve existing saved settings until a migration is defined.

## 2. Apply physical FX knobs at startup and on retarget

Today the bridge applies the initial channel fader/EQ snapshot once it
receives mapping feedback. FX deliberately use pickup instead: the runtime
waits for the physical knob to cross djay's value, and generated FX controls
also request native pickup. Changing just the warning won't remove the sweep.

- At startup, after mapping readiness and a valid physical snapshot, apply
  each strip's three parameter knobs and dry/wet to its assigned decks.
  When takeover is enabled, adding a deck applies the strip's cached
  positions only to that deck. Dry/wet must reach all three slots per deck. Never send a
  guessed value for an unsampled knob; do not resend unchanged positions
  on ordinary reports or overwrite later mouse edits with a periodic sync.
- Verify a write path that really applies the snapshot without being caught
  by bridge or djay pickup. If that requires a mapping revision, keep old
  mappings intact and surface the requirement through the install warning.
  Keep shifted effect browsing separate from parameter writes. Each deck
  can belong to only one strip; pressing the other FX button transfers
  just that deck and follows the receiving strip's pickup or takeover policy.
- Test both launch orders, djay starting with wet at zero, all three wet
  slots, multi-deck groups on both strips, exclusive transfers between strips,
  and adding a deck while an effect is active. Confirm actual djay values
  and warning clearance by feedback.
  An immediate wet change on retarget can be audible; document that behavior.

### December 5, 2026: Deck A MIDI-only probe

With Deck A paused and muted, an isolated virtual MIDI mapping tested
one-shot writes from the same reported parameter baseline, 127. No S4
traffic was used.

| Trial | Sent (hex) | djay readback (hex) |
| --- | --- | --- |
| Slot 1 parameter, pickup enabled | `B0 20 64` | `B0 20 64` |
| Slot 1 parameter, pickup flag omitted | `B0 28 64` | `B0 20 64` |
| Dry/wet fan-out, pickup flag omitted | `B0 2B 60`, `B0 2C 60`, `B0 2D 60` | `B0 23 60`, `B0 24 60`, `B0 25 60` |

Both parameter writes reached 100. All three dry/wet slots moved from
127 to 96 with one MIDI message per slot. This confirms the direct
write path, not that removing pickup is necessary. The probe did not
test cold startup, retargeting, or other decks.

The operator confirmed switching back to the usual mapping. The
capture shows all three wet values restored to 127; the last parameter
readback was 64, one MIDI step above the initial 63.

## 3. Warn when the selected profile has no matching mapping

Use a read-only check of the macOS djay MIDI Mappings folder. Parse mapping
plists, match the selected profile's `endpointName`, and inspect essential
bindings for the current export. Don't rely on filenames or version fields
alone: the local exports include different revisions with identical version
fields, and custom filenames are supported.

- Refresh the check at startup, profile change, and after installation.
  Distinguish missing, older/incomplete, present, and unable to verify.
  Warn without blocking startup; offer **Install Djay mapping…** and tell
  the user which endpoint to select in djay. Never replace custom mappings.
- File presence is not evidence that djay selected that copy. Say
  “compatible mapping found,” not “active mapping confirmed.” Test renamed
  exports, old and new copies coexisting, missing/malformed files, and
  profile switches independently of controller mode.
