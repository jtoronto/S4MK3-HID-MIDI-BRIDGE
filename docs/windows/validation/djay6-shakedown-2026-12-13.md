# Windows djay 6 shakedown follow-up — 2026-12-13

This checks the Windows development tree based on `5e2a2a9`, including
uncommitted work. It is not a release or physical display acceptance.

## Why the loop length was missing

On Kensuke, djay 6.0.2438.0 had OSC enabled. Its **Port** field read `19100`
but its **Sending to** line read `127.0.0.1:10000`. The running NI Bridge
engine owned `127.0.0.1:19100` with both OSC and startup refresh enabled.
Windows MCP and a loopback-only TShark capture filtered to djay's source
ports showed 92 datagrams to port 10000 in three seconds.

Clicking **Restart** under **djay → Settings → Advanced → OSC** changed the
status and destination to `127.0.0.1:19100` without restarting the bridge.
The next three-second capture had 91 datagrams to 19100.

With capture running on the loopback adapter (`udp dst port 19100`), changing
Deck A's inactive length from 4 to 8 beats and back in djay produced two
`/djay/turntable1/loop/beats` messages, OSC type `,s`, values `8` and `4`.
These match the existing parser. The 17-second sample contained 538 packets.
Deck B was also changed from 16 to 8 and back to 16. This verifies the
destination and payload, not the pixels on the S4, a cold-start refresh, or
whether djay retains the destination across relaunch.

## Settings and mapping checks

The native Windows QA build redirected only the preference root so it could
run beside the existing app without sharing its lock or starting a second
engine. The original engine stayed connected.

- Fresh settings showed djay 6. Switching to 5 and back to 6 reported the
  compatible mapping for each. Altering a required action in the **QA
  reference**, not an installed file, produced the incompatibility warning.
  A non-XML mapping for a different controller initially masked the mismatch;
  the corrected check reports a known mismatch unless it finds a compatible
  copy. It does not establish which configuration djay selected.
- **Install Djay mapping** opened a native save dialog at
  `Music\djay\MIDI Mappings`, suggesting `S4 MK3 Bridge Windows djay 6 (2).djayMidiMapping`.
  Cancel created no mapping. **Export mapping** wrote the chosen temporary
  file, SHA-256 `f29ac960db7b755dca2cbf0f807442105f1926d84842b7f360fcb9abfccadfc4`,
  identical to the bundled djay 6 mapping. The two installed S4 files retained
  their hashes. The final import into djay was not exercised to avoid changing
  the user's active mapping.
- The host suite passed 155/155 after the fixes. Real Rust generator checks
  matched both packaged mappings, accepted custom Jog settings and preserved
  existing files. Rust tests, Clippy, all-target build, packaging checks and
  archive verification passed. The normal build reused the shakedown engine
  (SHA-256 `4200c254e24bd23fbf4070bc2b661075936b7403b2238f0104255f9fa88fb531`).
  All 241 entries in its Windows manifest were checked before handoff.

## Checkout boundary

The 155-test result is for the development tree, not a clean checkout of
`5e2a2a9`. Running `S4Bridge.Tests` against that commit alone gave 99/145:
46 cases failed while reading `track_end_enabled` from the bundled LED
defaults. Adding just the inventory and its tests gave 102/148, with the
same 46 failures. The existing Windows port supplies the missing preference
fields. Use the full development tree for the host and package.
