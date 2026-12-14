import CoreMIDI
import Foundation

private func require(_ condition: @autoclosure () -> Bool, _ failure: String) throws {
    if !condition() { throw SpikeError.message("self-test: \(failure)") }
}

private extension Array where Element == Effect {
    var wire: [Wire] {
        flatMap { effect in
            switch effect {
            case let .tx(first, second): return [first] + (second.map { [$0] } ?? [])
            case let .move(message, _, _, _): return [message]
            case .log: return []
            }
        }
    }
    var refused: Bool { contains { if case let .log(s) = $0 { return s.hasPrefix("REFUSE MOVE") }; return false } }
}

private func ready(_ size: Size, active: Bool = false) -> Gate {
    var gate = Gate()
    _ = gate.mode(active, now: 1)
    _ = gate.loopSize(size, at: 2, now: 2)
    _ = gate.midi([Wire(0xb0, size.cc, 127)], at: 3, now: 3)
    return gate
}

func selfTest() throws {
    let defaultPort = try livePort([])
    let overridePort = try livePort(["--port", "19100"])
    try require(defaultPort == 19182 && overridePort == 19100, "live port default and override")
    let plus = Wire(0xb0, 2, 65), minus = Wire(0xb0, 2, 63)
    let half = Wire(0xb0, 82, 127), quarter = Wire(0xb0, 81, 127)
    let eight = Wire(0xb0, 86, 127)
    let eightOff = Wire(0xb0, 86, 0)
    let eightSelector = [Wire(0x90, 70, 127), Wire(0x80, 70, 0)]
    do {
        var gate = Gate()
        let snapshot = Size.allCases.map { Wire(0xb0, $0.cc, $0 == .eight ? 127 : 0) }
        _ = gate.midi(snapshot, at: 1, now: 1)
        _ = gate.loopSize(.eight, at: 2, now: 2)
        try require(gate.move(.plus, now: 3).refused, "MIDI and size cannot infer missing mode")
        try require(gate.mode(false, now: 4).wire.isEmpty, "matching startup skips redundant selector")
        try require(gate.move(.plus, now: 5).wire == [plus], "matching startup permits MOVE")
    }
    do {
        var gate = Gate()
        _ = gate.midi([eight], at: 1, now: 1)
        _ = gate.mode(true, now: 2)
        try require(gate.move(.plus, now: 3).refused, "MIDI and mode cannot infer missing size")
        _ = gate.loopSize(nil, at: 4, now: 4)
        try require(gate.move(.plus, now: 5).refused, "nil size remains unknown")
        try require(gate.loopSize(.eight, at: 6, now: 6).wire.isEmpty, "size-last startup uses observation")
        try require(gate.move(.plus, now: 7).wire == [plus], "active-mode matching startup permits MOVE")
    }
    do {
        var gate = Gate()
        _ = gate.midi([eight], at: 2, now: 2)
        _ = gate.midi([eightOff], at: 1, now: 3)
        _ = gate.mode(false, now: 4)
        _ = gate.mode(nil, now: 5)
        try require(gate.loopSize(.eight, at: 6, now: 6).wire.isEmpty,
                    "nil mode cannot initiate selection")
        try require(gate.move(.plus, now: 7).refused, "nil mode remains unknown")
        try require(gate.mode(false, now: 8).wire.isEmpty, "older callback cannot replace newer observation")
        try require(gate.move(.plus, now: 9).wire == [plus], "newest matching observation remains usable")
    }
    for batch in [[], [quarter], [eight, quarter], [eight, eightOff], [eightOff, eight]] {
        var gate = Gate()
        _ = gate.midi(batch, at: 1, now: 1)
        _ = gate.mode(false, now: 2)
        try require(gate.loopSize(.eight, at: 3, now: 3).wire == eightSelector,
                    "missing, mismatched or conflicting startup MIDI requires selector")
        gate.sentBarrier(4)
        try require(gate.move(.plus, now: 5).refused, "unconfirmed selector blocks MOVE")
        try require(gate.tick(3 + window).wire.isEmpty, "missing feedback times out without MOVE")
    }
    for second in [[eightOff], [quarter]] {
        var gate = Gate()
        _ = gate.midi([eight], at: 1, now: 1)
        _ = gate.midi(second, at: 2, now: 2)
        _ = gate.mode(false, now: 3)
        try require(gate.loopSize(.eight, at: 4, now: 4).wire == eightSelector,
                    "negative of known target or conflicting positive clears observation")
    }
    do {
        var gate = Gate()
        _ = gate.midi([eight], at: 1, now: 1)
        _ = gate.reset(5)
        _ = gate.midi([eight], at: 5, now: 6)
        _ = gate.mode(false, now: 7)
        try require(gate.loopSize(.eight, at: 8, now: 8).wire == eightSelector,
                    "reset clears cache and rejects callback at reset barrier")
        gate.sentBarrier(9)
        _ = gate.midi([eight], at: 4, now: 10)
        try require(gate.move(.plus, now: 11).refused, "pre-reset callback cannot confirm post-reset selector")
        _ = gate.midi([eight], at: 12, now: 12)
        try require(gate.move(.plus, now: 13).wire == [plus], "fresh post-send flag confirms selector")
    }
    do {
        var gate = Gate()
        _ = gate.reset(5)
        _ = gate.midi([eight], at: 6, now: 6)
        _ = gate.mode(false, now: 7)
        try require(gate.loopSize(.eight, at: 8, now: 8).wire.isEmpty,
                    "new post-reset observation can establish startup readiness")
        try require(gate.move(.plus, now: 9).wire == [plus], "post-reset matching evidence works")
    }
    do {
        var gate = Gate()
        _ = gate.midi([eight], at: 1, now: 1)
        _ = gate.mode(false, now: 2)
        _ = gate.loopSize(.eight, at: 3, now: 3)
        try require(gate.sync(4).wire == eightSelector, "sync does not reuse cached MIDI")
        gate.sentBarrier(5)
        try require(gate.move(.plus, now: 6).refused, "sync waits for post-send MIDI")
        _ = gate.midi([eight], at: 5, now: 7)
        try require(gate.move(.plus, now: 8).refused, "sync rejects a flag at the send barrier")
        _ = gate.midi([eight], at: 9, now: 9)
        try require(gate.move(.plus, now: 10).wire == [plus], "sync accepts a fresh post-send flag")
    }
    do {
        var gate = ready(.quarter)
        _ = gate.loop(.plus, now: 10)
        _ = gate.move(.plus, now: 11)
        _ = gate.midi([Wire(0xb0, 81, 0), half], at: 12, now: 12)
        try require(gate.loopSize(.half, at: 13, now: 13).wire == [Wire(0x90, 66, 127), Wire(0x80, 66, 0)],
                    "queued LOOP selects even with matching cached MIDI")
        gate.sentBarrier(14)
        try require(gate.midi([half], at: 14, now: 15).wire.isEmpty, "queued MOVE rejects pre-barrier flag")
        try require(gate.midi([half, Wire(0xb0, 82, 0)], at: 16, now: 16).wire.isEmpty,
                    "contradictory target flags do not confirm queued MOVE")
        try require(gate.midi([half], at: 17, now: 17).wire == [plus], "fresh post-send flag releases queued MOVE")
    }
    func waitLoop() -> Gate {
        var gate = ready(.quarter)
        _ = gate.loop(.plus, now: 10)
        _ = gate.move(.plus, now: 11)
        return gate
    }
    func waitMIDI() -> Gate {
        var gate = waitLoop()
        _ = gate.loopSize(.half, at: 12, now: 12)
        gate.sentBarrier(13)
        return gate
    }
    do {
        var gate = ready(.quarter)
        try require(gate.move(.minus, now: 4).wire == [minus], "ready off-mode fractional MOVE")
        try require(gate.loop(.plus, now: 10).wire == [Wire(0xb0, 1, 65)], "LOOP emits only a detent")
        try require(gate.move(.plus, now: 11).wire.isEmpty, "pending LOOP cannot use old skip size")
        let second = gate.move(.minus, now: 12)
        try require(second.wire.isEmpty && second.refused, "one-entry buffer refuses the second MOVE")
        let selected = gate.loopSize(.half, at: 13, now: 13)
        try require(selected.wire == [Wire(0x90, 66, 127), Wire(0x80, 66, 0)], "1/2 routes to absolute selector only")
        try require(gate.midi([half], at: 14, now: 14).wire == [plus], "matching flag releases original direction")
        try require(gate.midi([half], at: 15, now: 15).wire.isEmpty, "duplicate MIDI never replays MOVE")
    }
    do {
        var gate = waitLoop()
        let preBarrier = gate.loopSize(.half, at: 10, now: 12)
        let old = gate.loopSize(.quarter, at: 13, now: 13)
        let early = gate.midi([half], at: 14, now: 14)
        try require((preBarrier + old + early).wire.isEmpty, "pre-send or old OSC and pre-selector MIDI release nothing")
        try require(gate.loopSize(.half, at: 15, now: 15).wire == [Wire(0x90, 66, 127), Wire(0x80, 66, 0)],
                    "expected OSC still selectable after stale traffic")
        gate.sentBarrier(16)
        let preSend = gate.midi([half], at: 16, now: 17)
        let wrongChannel = gate.midi([Wire(0xb1, 82, 127)], at: 18, now: 18)
        let negative = gate.midi([Wire(0xb0, 82, 0)], at: 19, now: 19)
        try require((preSend + wrongChannel + negative).wire.isEmpty, "wrong epoch/channel/value cannot release MOVE")
        try require(gate.midi([half], at: 20, now: 20).wire == [plus], "only usable MIDI flag releases MOVE")
    }
    for stage in ["OSC", "MIDI"] {
        var gate = stage == "OSC" ? waitLoop() : waitMIDI()
        let until = 10 + window
        try require(gate.tick(until - 1).isEmpty, "\(stage) waits until its deadline")
        // Exercise expiry in the real feedback handler even if timer hasn't run yet.
        let expired = stage == "OSC"
            ? gate.loopSize(.half, at: until - 1, now: until)
            : gate.midi([half], at: until - 1, now: until)
        try require(expired.refused && !expired.wire.contains(plus), "\(stage) refuses at the exact original deadline")
        try require(gate.midi([half], at: until + 1, now: until + 1).wire.isEmpty, "\(stage) late MIDI cannot replay MOVE")
    }
    do {
        var gate = waitLoop()
        let mismatch = gate.loopSize(.two, at: 12, now: 12)
        try require(mismatch.refused && mismatch.wire == [Wire(0x90, 68, 127), Wire(0x80, 68, 0)],
                    "unexpected but supported OSC cancels MOVE and resyncs to observed size")
        try require(gate.midi([Wire(0xb0, 84, 127)], at: 13, now: 13).wire.isEmpty, "resync cannot revive canceled MOVE")
        try require(gate.move(.minus, now: 14).wire == [minus], "new MOVE may use resynced size")
    }
    for batch in [[quarter], [half, quarter]] {
        var gate = waitMIDI()
        let mismatch = gate.midi(batch, at: 14, now: 14)
        try require(mismatch.refused && mismatch.wire.isEmpty, "wrong/conflicting MIDI positive refuses MOVE")
        try require(gate.midi([half], at: 15, now: 15).wire.isEmpty, "no late recovery of refused MOVE")
    }
    do {
        var gate = waitMIDI()
        try require(gate.mode(true, now: 14).refused, "mode change cancels queued MOVE")
        try require(gate.midi([half], at: 15, now: 15).wire.isEmpty, "late flag cannot release in changed mode")
    }
    do {
        var gate = Gate()
        _ = gate.loopSize(.quarter, at: 2, now: 2)
        try require(gate.move(.plus, now: 3).refused, "unknown mode blocks")
        gate = ready(.quarter, active: true)
        let changed = gate.loopSize(.eighth, at: 4, now: 4)
        try require(changed.wire == [Wire(0x90, 64, 127), Wire(0x80, 64, 0)], "external 1/8 resync emits selector")
        try require(gate.move(.minus, now: 5).refused, "external resync never buffers a MOVE")
        _ = gate.midi([Wire(0xb0, 80, 127)], at: 6, now: 6)
        try require(gate.move(.minus, now: 7) == [.move(minus, deadline: nil, size: .eighth, active: true)],
                    "active mode uses native skipRotary after verified fractional resync")
        _ = gate.midi([Wire(0xb0, 80, 0)], at: 8, now: 8)
        try require(gate.move(.minus, now: 9).refused, "native skip drift invalidates readiness")
        _ = gate.loopSize(nil, at: 10, now: 10)
        try require(gate.sync(11).wire.isEmpty && gate.move(.plus, now: 12).refused, "unknown size blocks")
    }
    try testCoreMIDIReceiver()
    try testOSC()
    try testDisplacement()
    print("PASS: CoreMIDI event-list receiver, bounded LOOP/MOVE, stale/late inputs, timeout, mismatch, resync, fractional MIDI/OSC, grid displacement")
}

private func testCoreMIDIReceiver() throws {
    var events = MIDIEventList()
    let batch = withUnsafeMutablePointer(to: &events) { list in
        let packet = MIDIEventListInit(list, ._1_0)
        // MIDI 1.0 UMPs: previous size off, unrelated note, new size on.
        let words: [UInt32] = [0x20b0_5100, 0x2090_427f, 0x20b0_527f]
        _ = MIDIEventListAdd(list, MemoryLayout<MIDIEventList>.size, packet, 0, words.count, words)
        return receiveMIDI(list)
    }
    try require(batch == [Wire(0xb0, 81, 0), Wire(0xb0, 82, 127)],
                "CoreMIDI receiver must collect both feedback CCs in order and ignore the note")
}

private func testOSC() throws {
    func text(_ value: String) -> [UInt8] {
        let bytes = Array(value.utf8)
        return bytes + Array(repeating: 0, count: 4 - bytes.count % 4)
    }
    let other = text("/djay/turntable2/loop/beats") + text(",s") + text("16")
    let a = text("/djay/turntable1/loop/beats") + text(",s") + text("1/8")
    let position = text("/djay/turntable1/playback/time") + text(",f") + [0x42, 0xca, 0, 0]
    let bundle = text("#bundle") + Array(repeating: 0, count: 8) +
        [other, a, position].flatMap { [0, 0, 0, UInt8($0.count)] + $0 }
    let results = try observations(bundle[...])
    try require(results == [.size(.eighth), .number(.time, 101)], "OSC bundle routes only Deck A")
    do {
        _ = try observations(bundle.dropLast())
    } catch {
        return
    }
    throw SpikeError.message("self-test: truncated bundle was accepted")
}

private func testDisplacement() throws {
    var measurements = Measurements(samples: [.gridBPM: .init(value: 77.5, at: 1),
                                               .time: .init(value: 100, at: 2),
                                               .inTime: .init(value: 90, at: 2)])
    measurements.baseline = measurements.samples
    measurements.samples[.time] = .init(value: 112.387098, at: 3)
    let deltas = measurements.delta()
    try require(deltas[0].contains("+12.387098s +16.000002 beats"), "beat delta uses Djay grid BPM")
    try require(deltas[1].contains("unavailable") && deltas[2].contains("unavailable"), "missing or unchanged-age samples are not zero")
}
