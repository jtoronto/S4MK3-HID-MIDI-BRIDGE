# Windows djay 6 MIDI startup on Kensuke, 2026-12-14

The experimental Windows x64 bridge passed two Full Direct HID starts
with the S4 connected and the same djay 6 process running throughout.
Deck A was looping and B was paused. The mapping targeted
`Traktor S4 MK3 Bridge (BLOOP)`. See the [test procedure](../runbooks/midi-startup-probe.md).

## Receive-only comparison

With the controller disconnected, Current and Prepared received the expected
A/B and FX state in both rounds. The 500 ms delay also passed. With a
1,500 ms delay, djay opened both directions and 209 messages arrived, but
playback, loaded and FX state were still missing after five seconds.
Attaching late can miss the initial state even when traffic continues.

## Attended Full Direct HID trial

The experimental 0.6.0-beta.1 build 10 logged `S4_BLOOP_PREPARED 1`,
`BLOOP_CREATED` and `S4_BLOOP_ATTACHED 1` in that order on both starts.
The times below compare worker log timestamps, not physical LED latency.

| Start | MIDI_FEEDBACK_READY to S4_HID_OPEN | S4_HID_OPEN to first logged A/B state | Observed on S4 |
| --- | ---: | ---: | --- |
| First | 1,626 ms | 24 ms | A PLAY bright, B dim/off, FX as expected |
| After Stop and Start | 1,601 ms | 27 ms | Same PLAY and FX lights |

Both workers reported playback feedback received, both decks loaded and
Internal, THRU off, A playing and B paused. The operator confirmed the
lights on each start. FX was checked visually, not parameter by parameter.
TT stayed off. Both stops removed their respective loopback endpoints.
Before quitting the experiment, we restored the original NI Bridge mode
and verified that all five settings files written by Start matched their originals.

The operator reported no recurrence during additional testing. Those
starts were not counted or instrumented as part of the two runs above.
These two starts did not reproduce the earlier zero-message failure.
There was no comparison against the standard full bridge in this trial.
The cause of that failure and the effect on NI Bridge remain unverified.

Archive SHA-256:

- Receive-only probe: `4d928487fb5587dff743fb1787a373f5f9c64d29dfb9c4847b3bac906dea2c83`
- Prepared full bridge: `ef45f09ea74e5716b2a9f8318db57338cce3a456d2ee3cfd2cfc69188450471a`
