import Foundation

let endpointName = "S4 MK3 Deck A LOOP-MOVE Spike"
let oscPort: UInt16 = 19182
let window: UInt64 = 350_000_000
let loopCC: UInt8 = 1
let moveCC: UInt8 = 2

// Deck A subset shared by catalog::jump_restore_binding and feedback::info.
enum Size: Int, CaseIterable {
    case eighth, quarter, half, one, two, four, eight, sixteen, thirtyTwo, sixtyFour

    var beats: Double { 0.125 * pow(2, Double(rawValue)) }
    var label: String { Self.labels[rawValue] }
    private static let labels = ["1/8", "1/4", "1/2", "1", "2", "4", "8", "16", "32", "64"]
    private var token: String {
        ["0125", "025", "05", "1", "2", "4", "8", "16", "32", "64"][rawValue]
    }
    var selector: String { "skipDuration\(token)Beat\(self == .one ? "" : "s")" }
    var flag: String { "skipping\(token)BeatInterval" }
    var note: UInt8 { 64 + UInt8(rawValue) }
    var cc: UInt8 { 80 + UInt8(rawValue) }

    init?(osc: String) {
        guard let match = Self.allCases.first(where: { $0.label == osc || Double(osc) == $0.beats })
        else { return nil }
        self = match
    }
}

enum Direction: String {
    case plus = "+", minus = "-"
    var delta: Int { self == .plus ? 1 : -1 }
    var value: UInt8 { UInt8(64 + delta) }
}

struct Wire: Equatable {
    let status: UInt8
    let data: UInt8
    let value: UInt8

    init(_ status: UInt8, _ data: UInt8, _ value: UInt8) {
        self.status = status
        self.data = data
        self.value = value
    }

    var hex: String { String(format: "%02x %02x %02x", status, data, value) }
    var ump: UInt32 { 0x2000_0000 | UInt32(status) << 16 | UInt32(data) << 8 | UInt32(value) }
    var sizeFlag: (Size, Bool)? {
        guard status == 0xb0, let size = Size(rawValue: Int(data) - 80),
              value == 0 || value == 127 else { return nil }
        return (size, value == 127)
    }

}

func mapping() throws -> Data {
    func binding(_ key: String, _ type: Int, _ data: UInt8) -> [String: Any] {
        ["keyPath": "turntable1.\(key)", "midiChannel": 0, "midiMessageType": type, "midiData": data]
    }
    var loop = binding("autoLoopDurationRotary", 3, loopCC)
    var move = binding("skipRotary", 3, moveCC)
    loop["controlType"] = "rotary-64"
    move["controlType"] = "rotary-64"
    let root: [String: Any] = [
        "name": endpointName, "endpointName": endpointName, "schemeVersion": 1, "version": 0,
        "controls": [loop, move] + Size.allCases.map { binding($0.selector, 1, $0.note) },
        "outputs": Size.allCases.map { size in
            var row = binding(size.flag, 3, size.cc)
            row["midiMinValue"] = 0
            row["midiMaxValue"] = 127
            return row
        }
    ]
    return try PropertyListSerialization.data(fromPropertyList: root, format: .xml, options: 0)
}

enum Effect: Equatable {
    case tx(Wire, Wire? = nil)
    case move(Wire, deadline: UInt64?, size: Size, active: Bool)
    case log(String)
}

struct Gate {
    private enum Phase {
        case blocked
        case loop(old: Size, expected: Size, after: UInt64, until: UInt64, queued: Direction?)
        case select(size: Size, after: UInt64, until: UInt64, queued: Direction?, acceptsQueue: Bool)
        case ready(Size)
    }

    private var phase = Phase.blocked
    private(set) var active: Bool?
    private(set) var size: Size?
    private var loopBarrier: UInt64?
    private var midiResetBarrier: UInt64?
    private var midiObservedAt: UInt64?
    private var observedJumpSize: Size?
    private var startup = true

    mutating func sentBarrier(_ at: UInt64) {
        // Feedback received during the send call is conservatively too early.
        switch phase {
        case let .loop(old, expected, _, until, queued):
            loopBarrier = at
            phase = .loop(old: old, expected: expected, after: at, until: until, queued: queued)
        case let .select(size, _, until, queued, acceptsQueue):
            phase = .select(size: size, after: at, until: until, queued: queued, acceptsQueue: acceptsQueue)
        default: break
        }
    }

    var status: String {
        let state: String
        switch phase {
        case .blocked: state = "blocked"
        case let .loop(_, expected, _, _, queued):
            state = "wait-loop(\(expected.label), queued=\(queued?.rawValue ?? "-none-"))"
        case let .select(target, _, _, queued, _):
            state = "wait-MIDI(\(target.label), queued=\(queued?.rawValue ?? "-none-"))"
        case let .ready(target): state = "ready(\(target.label))"
        }
        return "mode=\(active.map { $0 ? "active" : "off" } ?? "unknown") size=\(size?.label ?? "unknown") \(state)"
    }

    private mutating func cancel(_ reason: String) -> [Effect] {
        let queued: Direction?
        switch phase {
        case let .loop(_, _, _, _, move): queued = move
        case let .select(_, _, _, move, _): queued = move
        default: queued = nil
        }
        phase = .blocked
        return [.log("\(queued == nil ? "BLOCK" : "REFUSE MOVE \(queued?.rawValue ?? "")"): \(reason)")]
    }

    mutating func tick(_ now: UInt64) -> [Effect] {
        switch phase {
        case let .loop(_, _, _, until, _) where now >= until:
            return cancel("timeout waiting for expected OSC loop size")
        case let .select(_, _, until, _, _) where now >= until:
            return cancel("timeout waiting for post-select MIDI size flag")
        default: return []
        }
    }

    mutating func reset(_ now: UInt64) -> [Effect] {
        let effects = cancel("reset")
        self = Gate()
        loopBarrier = now
        midiResetBarrier = now
        return effects
    }

    private mutating func select(_ target: Size, now: UInt64, until: UInt64,
                                 queued: Direction? = nil, acceptsQueue: Bool = false) -> [Effect] {
        startup = false
        phase = .select(size: target, after: now, until: until, queued: queued, acceptsQueue: acceptsQueue)
        return [.tx(Wire(0x90, target.note, 127), Wire(0x80, target.note, 0)),
                .log("SELECT \(target.label); wait for CC \(target.cc)=127")]
    }

    private mutating func align(_ target: Size, now: UInt64) -> [Effect] {
        if startup && observedJumpSize == target {
            startup = false
            phase = .ready(target)
            return [.log("READY \(target.label): matching startup MIDI observation and OSC")]
        }
        return select(target, now: now, until: now + window)
    }

    mutating func sync(_ now: UInt64) -> [Effect] {
        let effects = tick(now)
        guard active != nil, let size else { return effects + [.log("REFUSE SYNC: unknown mode/size")] }
        switch phase {
        case .loop, .select: return effects + [.log("REFUSE SYNC: transaction pending")]
        default: return effects + select(size, now: now, until: now + window)
        }
    }

    mutating func loop(_ direction: Direction, now: UInt64) -> [Effect] {
        let effects = tick(now)
        if case .loop = phase { return effects + [.log("REFUSE LOOP: another detent is pending")] }
        if case .select = phase { return effects + [.log("REFUSE LOOP: size selection pending")] }
        guard active != nil, let old = size,
              let next = Size(rawValue: old.rawValue + direction.delta) else {
            return effects + [.log("REFUSE LOOP: unknown mode/size or outside supported ladder")]
        }
        size = nil
        loopBarrier = now
        phase = .loop(old: old, expected: next, after: now, until: now + window, queued: nil)
        return effects + [.tx(Wire(0xb0, loopCC, direction.value)), .log("WAIT LOOP \(old.label) -> \(next.label)")]
    }

    mutating func mode(_ observed: Bool?, now: UInt64) -> [Effect] {
        let effects = tick(now)
        guard observed != active else { return effects }
        active = observed
        switch phase {
        case .loop, .select: return effects + cancel("loop mode changed during transaction")
        case .ready where observed != nil: return effects
        default:
            guard observed != nil, let size else { return effects + cancel("unknown loop mode or size") }
            return effects + align(size, now: now)
        }
    }

    mutating func loopSize(_ observed: Size?, at received: UInt64, now: UInt64) -> [Effect] {
        let effects = tick(now)
        if let barrier = loopBarrier, received <= barrier { return effects }
        if case let .loop(old, expected, after, until, queued) = phase {
            guard received > after, observed != old else { return effects }
            if observed == expected {
                size = expected
                return effects + select(expected, now: now, until: until, queued: queued, acceptsQueue: true)
            }
            size = observed
            let refusal = cancel("OSC loop-size mismatch; expected \(expected.label)")
            guard let observed, active != nil else { return effects + refusal }
            return effects + refusal + select(observed, now: now, until: now + window)
        }
        guard observed != size else { return effects }
        size = observed
        let invalidated = cancel("external or unsupported loop size: \(observed?.label ?? "unknown")")
        guard let observed, active != nil else { return effects + invalidated }
        return effects + invalidated + align(observed, now: now)
    }

    mutating func midi(_ messages: [Wire], at received: UInt64, now: UInt64) -> [Effect] {
        let effects = tick(now)
        if let barrier = midiResetBarrier, received <= barrier { return effects }
        let flags = messages.compactMap(\.sizeFlag)
        let positive = Set(flags.compactMap { $0.1 ? $0.0 : nil })
        let negative = Set(flags.compactMap { $0.1 ? nil : $0.0 })
        if !flags.isEmpty && (midiObservedAt.map { received > $0 } ?? true) {
            midiObservedAt = received
            if positive.count > 1 || !positive.isDisjoint(with: negative) {
                observedJumpSize = nil
            } else if let next = positive.first {
                if let old = observedJumpSize, old != next, !negative.contains(old) {
                    observedJumpSize = nil
                } else {
                    observedJumpSize = next
                }
            } else if let old = observedJumpSize, negative.contains(old) {
                observedJumpSize = nil
            }
        }
        switch phase {
        case let .select(target, after, until, queued, _) where received > after:
            if positive.contains(where: { $0 != target }) {
                return effects + cancel("MIDI size flag mismatch")
            }
            guard positive.contains(target), !negative.contains(target),
                  let active, size == target else { return effects }
            phase = .ready(target)
            let ready = effects + [.log("READY \(target.label): observed matching MIDI flag")]
            guard let queued else { return ready }
            return [.move(Wire(0xb0, moveCC, queued.value), deadline: until, size: target, active: active)] + ready
        case let .ready(target):
            if negative.contains(target) || positive.contains(where: { $0 != target }) {
                return effects + cancel("native skip size drifted; use sync or change LOOP size")
            }
            return effects
        default: return effects
        }
    }

    mutating func move(_ direction: Direction, now: UInt64) -> [Effect] {
        let effects = tick(now)
        guard let active else { return effects + [.log("REFUSE MOVE: unknown loop mode")] }
        switch phase {
        case let .ready(target) where size == target:
            return effects + [.move(Wire(0xb0, moveCC, direction.value), deadline: nil, size: target, active: active)]
        case let .loop(old, expected, after, until, nil):
            phase = .loop(old: old, expected: expected, after: after, until: until, queued: direction)
        case let .select(target, after, until, nil, true):
            phase = .select(size: target, after: after, until: until, queued: direction, acceptsQueue: true)
        default: return effects + [.log("REFUSE MOVE: no usable size evidence or buffer occupied")]
        }
        return effects + [.log("QUEUE MOVE \(direction.rawValue)")]
    }
}
