# djay 6 virtual MIDI mapping reattachment

Attended macOS trial. Both virtual devices reattached to their own mappings
before and after restarting djay, without manual reselection. No S4 hardware
or Standard mapping changes.

## Test setup

The disposable `S4AttachA` and `S4AttachB` endpoints send identical
channel 1 note 60 on/off pulses. Their mappings target only Deck A:
A selects Filter (`FilterFXFilter`); B selects Echo FX
(`FilterFXFilterEcho`). The packaged self-test passed, and the installed
A mapping matched its packaged plist. A successful MIDI send is not
evidence that djay applied the mapping: the test uses the displayed effect
on all four decks as the readback.

## Observations

- **Initial A:** two sends are logged. The operator said Deck A was set to
  Echo FX too late for the first send, so discard that attempt as a baseline
  test. After the second send, the operator confirmed Deck A switched
  from Echo FX to Filter and decks B–D stayed unchanged.
- **Initial B:** the operator confirmed the note switched Deck A from
  Filter to Echo FX while B–D stayed unchanged.
- **A → B → A:** A reattached without reselecting its mapping. The
  operator confirmed Deck A changed from Echo FX to Filter and B–D
  stayed unchanged.
- **B reconnect:** B reattached without reselecting its mapping. The
  operator confirmed Deck A switched from Filter to Echo FX and B–D
  stayed unchanged.
- **djay restart, first A attempt:** confirmed a new djay process (PID
  98088 → 30636). The probe logged one note, but the operator reported
  no or uncertain change. The note was queued immediately after starting
  A, so this attempt does not distinguish device-discovery timing from
  failure to restore the mapping. On a delayed retry with the same device
  still connected and MIDI Configuration closed, the operator confirmed
  Deck A switched from Echo FX to Filter and B–D stayed unchanged.
- **djay restart, B:** without reopening MIDI Configuration, the operator
  confirmed that B switched Deck A back to Echo FX and left B–D unchanged.
- **djay restart, final A reconnect:** with MIDI Configuration still closed,
  the operator confirmed Deck A returned to Filter and B–D stayed unchanged.

Only one probe endpoint was present at a time. The trial verifies eventual
reattachment, not that the first message immediately after connection will
be delivered. The discovery interval and the cause of the inconclusive first
post-restart send were not established.

The final probe exited normally. Both installed probe mappings matched their
packaged fixtures and were moved to `archived/` in the local evidence
directory. Deck A ended on Filter; the other decks were unchanged.

Raw evidence: `~/Documents/djay-reattach-dpgw930t/`.
