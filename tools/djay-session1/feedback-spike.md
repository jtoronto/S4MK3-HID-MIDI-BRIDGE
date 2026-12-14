# Filter FX and loop feedback spike

Standalone experiment. Requires `jq` and the session 1 recorder format; not
linked into the bridge. From the repository root, replay a capture:

```sh
jq -nc -f tools/djay-session1/feedback-spike.jq "$HOME/Documents/djay-session1.QM1dCY/listener-first.jsonl"
```

For live observation, start the existing recorder with a new private JSONL
path; follow that file from another terminal:

```sh
tail -n +1 -f "$LOG" | jq --unbuffered -nc -f tools/djay-session1/feedback-spike.jq
```

Set `LOG` to the recorder's actual path. Stop following with Ctrl-C and type
`quit` in the recorder. The projection itself never sends OSC or MIDI.
Only changed deck rows are printed. `null` means not observed; `last_observed`
is not a claim that djay is connected or that a value survived track replacement.
Start/reset events clear all fields. No startup refresh, stale-data policy,
control gesture, or hardware display design is assumed.
