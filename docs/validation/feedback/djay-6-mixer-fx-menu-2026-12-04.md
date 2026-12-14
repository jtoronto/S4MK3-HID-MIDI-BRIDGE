# Djay 6 Mixer FX menu and MIDI readback

Attended macOS test on djay Pro 6.0.1 (72410), using a temporary virtual
MIDI mapping. No S4 HID, screen, motor, or OSC traffic was used. The
local evening of December 3 was December 4 UTC in the capture log.

The two supplied menu screenshots establish all 15 entries in order.
The user selected them in that order on paused Deck A. The four-beat
loop positive control asserted and cleared before the effect sweep.

| Djay menu entry | First sweep: selected-effect MIDI match |
|---|---|
| Filter | `FilterFXFilter` (initial selection at attachment) |
| Vocalpass | `FilterFXUnmixerInstrumentalFilter` (follow-up) |
| Bandpass | `FilterFXBandpassreject` |
| Echo FX | `FilterFXFilterEcho` |
| Reverb FX | `FilterFXFilterReverb` |
| Gate FX | `FilterFXFilterGate` |
| Noise FX | `FilterFXNoiseAlternative` |
| Crush FX | `FilterFXBitcrusher` |
| Macro Drift | `FilterFXMacroHydrantLanding` |
| Macro Pulse | `FilterFXMacroRiserStutter` |
| Macro Freeze | `FilterFXMacroCooldownJetStream` |
| Echo | `FilterFXEcho` (follow-up) |
| Reverb | `FilterFXReverb` (follow-up) |
| Alarm | `FilterFXAlarm` (follow-up; `FilterFXFilterAlarm` stayed false) |
| Neural Mix | `FilterFXUnmixer` (follow-up) |

Each UI selection change emitted the full set of Deck A match flags.
The four decks all reported enabled state at attachment. This establishes
MIDI readback, not direct recall of every named action, cold-start behavior,
or physical S4 LED acceptance.
