import Foundation

enum SpikeError: Error, CustomStringConvertible {
    case message(String)
    var description: String {
        switch self { case let .message(text): return text }
    }
}

enum Field: String, CaseIterable {
    case time = "playback/time"
    case gridBPM = "song/bpm"
    case inTime = "loop/inTime"
    case outTime = "loop/outTime"
    case loaded = "song/loaded"
    case playing = "playback/playing"
    case mode = "loop/active"
    case size = "loop/beats"
}

enum Observation: Equatable {
    case size(Size?)
    case number(Field, Double)
}

private struct OSCReader {
    var bytes: ArraySlice<UInt8>

    mutating func take(_ n: Int) throws -> ArraySlice<UInt8> {
        guard n <= bytes.count else { throw SpikeError.message("truncated OSC packet") }
        let part = bytes.prefix(n)
        bytes = bytes.dropFirst(n)
        return part
    }

    mutating func word() throws -> UInt32 {
        try take(4).reduce(0) { ($0 << 8) | UInt32($1) }
    }

    mutating func string() throws -> String {
        guard let end = bytes.firstIndex(of: 0) else { throw SpikeError.message("unterminated OSC string") }
        let length = end - bytes.startIndex
        let raw = try take((length + 4) & ~3)
        guard raw.dropFirst(length).allSatisfy({ $0 == 0 }),
              let text = String(bytes: raw.prefix(length), encoding: .utf8)
        else { throw SpikeError.message("invalid OSC string") }
        return text
    }
}

func observations(_ bytes: ArraySlice<UInt8>, depth: Int = 0) throws -> [Observation] {
    guard depth < 8 else { throw SpikeError.message("OSC bundle too deep") }
    var reader = OSCReader(bytes: bytes)
    let address = try reader.string()
    if address == "#bundle" {
        _ = try reader.take(8) // Timetag is not used as evidence of freshness.
        var values: [Observation] = []
        while !reader.bytes.isEmpty {
            let count = Int(try reader.word())
            guard count > 0, count % 4 == 0 else { throw SpikeError.message("invalid OSC bundle size") }
            values += try observations(reader.take(count), depth: depth + 1)
        }
        return values
    }
    let prefix = "/djay/turntable1/"
    guard address.hasPrefix(prefix), let field = Field(rawValue: String(address.dropFirst(prefix.count)))
    else { return [] }
    let tags = try reader.string()
    let result: Observation
    switch (field, tags) {
    case (.size, ",s"): result = .size(Size(osc: try reader.string()))
    case (.size, ",f"): result = .size(Size(osc: String(Float(bitPattern: try reader.word()))))
    case (_, ",f"): result = .number(field, Double(Float(bitPattern: try reader.word())))
    case (_, ",i"): result = .number(field, Double(Int32(bitPattern: try reader.word())))
    default: throw SpikeError.message("unexpected OSC field format for \(field.rawValue)")
    }
    guard reader.bytes.isEmpty else { throw SpikeError.message("trailing OSC data") }
    if case let .number(_, value) = result, !value.isFinite {
        throw SpikeError.message("nonfinite OSC value")
    }
    return [result]
}

struct Measurements {
    struct Sample {
        let value: Double
        let at: UInt64
    }
    var samples: [Field: Sample] = [:]
    var baseline: [Field: Sample]?

    func report() -> String {
        let values = Field.allCases.compactMap { field in
            samples[field].map { "\(field.rawValue)=\($0.value)@\($0.at)" }
        }
        if samples[.mode]?.value == 1, let start = samples[.inTime]?.value,
           let end = samples[.outTime]?.value, end > start, let bpm = samples[.gridBPM]?.value, bpm > 0 {
            let seconds = end - start
            return (values + [String(format: "observed-loop-width=%.6fs (%.6f beats)", seconds, seconds * bpm / 60)])
                .joined(separator: " ")
        }
        return values.joined(separator: " ")
    }

    func delta() -> [String] {
        guard let baseline, let bpm = samples[.gridBPM]?.value,
              bpm > 0, bpm == baseline[.gridBPM]?.value else {
            return ["DELTA unavailable: missing baseline or unchanged positive Djay song/bpm"]
        }
        return [Field.time, .inTime, .outTime].map { field in
            guard let before = baseline[field], let after = samples[field], after.at > before.at else {
                return "DELTA \(field.rawValue) unavailable: no newer sample"
            }
            let seconds = after.value - before.value
            return String(format: "DELTA %@ %+.6fs %+.6f beats (grid %.5g BPM; %llu -> %llu)",
                          field.rawValue, seconds, seconds * bpm / 60, bpm, before.at, after.at)
        }
    }
}
