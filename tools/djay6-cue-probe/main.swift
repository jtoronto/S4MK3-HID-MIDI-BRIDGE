import Foundation
import Darwin

let endpointName = "Djay 6 Cue Probe"
let mappingName = "Djay 6 Cue Probe.djayMidiMapping"

enum ProbeError: Error, CustomStringConvertible {
    case message(String)
    var description: String {
        switch self { case let .message(message): return message }
    }
}

struct Message: Equatable {
    let status: UInt8
    let data: UInt8
    let value: UInt8
    var ump: UInt32 { 0x2000_0000 | UInt32(status) << 16 | UInt32(data) << 8 | UInt32(value) }
}

struct ProbeState {
    private var hotcue = false
    private var rec = false
    private var shift = false
    private var held: [String: UInt8] = [:]

    mutating func input(_ line: String) throws -> [Message] {
        let parts = line.split(separator: " ").map(String.init)
        if parts == ["hotcue"] {
            if hotcue { return pair(60) }
            hotcue = true
            return []
        }
        if parts == ["other"] { hotcue = false; return [] }
        guard parts.count == 2, ["down", "up"].contains(parts[1]),
              ["rec", "shift", "pad1", "play"].contains(parts[0]) else {
            throw ProbeError.message("use hotcue, other, or rec/shift/pad1/play down/up")
        }
        let down = parts[1] == "down"
        switch parts[0] {
        case "rec": rec = down; return []
        case "shift": shift = down; return []
        case "pad1", "play":
            let key = parts[0]
            if down {
                guard held[key] == nil else { return [] }
                let note: UInt8
                if key == "pad1" {
                    guard hotcue else { throw ProbeError.message("select hotcue before pad1") }
                    note = shift ? 42 : (rec ? 41 : 40)
                } else {
                    note = rec ? 44 : 43
                }
                held[key] = note
                return [Message(status: 0x90, data: note, value: 127)]
            }
            guard let note = held.removeValue(forKey: key) else { return [] }
            return [Message(status: 0x80, data: note, value: 0)]
        default: throw ProbeError.message("unknown input")
        }
    }
}

func pair(_ note: UInt8) -> [Message] {
    [Message(status: 0x90, data: note, value: 127), Message(status: 0x80, data: note, value: 0)]
}

func feedback(status: UInt8, data: UInt8, value: UInt8) -> String? {
    guard status == 0xb0 else { return nil }
    switch data {
    case 32: return "MAGIC \(value == 0 ? "off WHITE" : "on CYAN") (feedback \(value))"
    case 33: return "CUE1 scheduled \(value == 0 ? "off" : "on") (feedback \(value))"
    default: return nil
    }
}

func mapping() throws -> Data {
    let controls: [(String, Int)] = [
        ("toggleMagicCuePoints", 60), ("cueOrJumpIfAlreadySet1", 40),
        ("scheduleCuePoint1", 41), ("clearCuePoint1", 42),
        ("playPause", 43), ("playPauseScheduled", 44)
    ]
    func entry(_ key: String, _ number: Int, _ type: Int) -> [String: Any] {
        ["keyPath": "turntable1.\(key)", "midiChannel": 0, "midiMessageType": type,
         "midiData": number, "midiMinValue": 0, "midiMaxValue": 127]
    }
    return try PropertyListSerialization.data(
        fromPropertyList: ["name": endpointName, "endpointName": endpointName,
                           "schemeVersion": 1, "version": 0,
                           "controls": controls.map { entry($0.0, $0.1, 1) },
                           "outputs": [entry("magicCuePointsActive", 32, 3),
                                       entry("cuePointPadIsScheduled1", 33, 3)]],
        format: .xml, options: 0)
}

func selfTest() throws {
    func require(_ condition: Bool, _ label: String) throws {
        if !condition { throw ProbeError.message("self-test: \(label)") }
    }
    var state = ProbeState()
    func event(_ text: String, _ expected: [Message]) throws {
        let actual = try state.input(text)
        try require(actual == expected, "\(text): \(actual) != \(expected)")
    }
    func on(_ note: UInt8) -> [Message] { [Message(status: 0x90, data: note, value: 127)] }
    func off(_ note: UInt8) -> [Message] { [Message(status: 0x80, data: note, value: 0)] }
    try event("hotcue", [])
    try event("hotcue", pair(60))
    try event("pad1 down", on(40))
    try event("rec down", [])
    try event("pad1 down", [])
    try event("pad1 up", off(40))
    try event("pad1 down", on(41))
    try event("rec up", [])
    try event("pad1 up", off(41))
    try event("rec down", [])
    try event("shift down", [])
    try event("pad1 down", on(42))
    try event("shift up", [])
    try event("pad1 up", off(42))
    try event("play down", on(44))
    try event("rec up", [])
    try event("play up", off(44))
    try event("play down", on(43))
    try event("play up", off(43))
    try event("other", [])
    try event("hotcue", [])
    try require(feedback(status: 0xb0, data: 32, value: 0)?.contains("WHITE") == true, "white")
    try require(feedback(status: 0xb0, data: 32, value: 127)?.contains("CYAN") == true, "cyan")
    try require(feedback(status: 0xb0, data: 33, value: 127)?.contains("on") == true, "scheduled")
    try require(feedback(status: 0xb1, data: 32, value: 127) == nil, "feedback channel")
    try require(pair(60).map(\.ump) == [0x2090_3c7f, 0x2080_3c00], "UMP encoding")
    guard let root = try PropertyListSerialization.propertyList(from: mapping(), format: nil) as? [String: Any],
          let controls = root["controls"] as? [[String: Any]],
          let outputs = root["outputs"] as? [[String: Any]] else {
        throw ProbeError.message("self-test: invalid plist")
    }
    try require(root["endpointName"] as? String == endpointName, "endpoint")
    let expectedInputs = ["toggleMagicCuePoints": 60, "cueOrJumpIfAlreadySet1": 40,
                          "scheduleCuePoint1": 41, "clearCuePoint1": 42,
                          "playPause": 43, "playPauseScheduled": 44]
    let expectedOutputs = ["magicCuePointsActive": 32, "cuePointPadIsScheduled1": 33]
    for (entries, expected, type) in [(controls, expectedInputs, 1), (outputs, expectedOutputs, 3)] {
        try require(entries.count == expected.count, "mapping count")
        for entry in entries {
            guard let key = entry["keyPath"] as? String, key.hasPrefix("turntable1."),
                  let number = entry["midiData"] as? Int else {
                throw ProbeError.message("self-test: mapping entry")
            }
            try require(expected[String(key.dropFirst("turntable1.".count))] == number &&
                        entry["midiChannel"] as? Int == 0 &&
                        entry["midiMessageType"] as? Int == type, "mapping address \(key)")
        }
    }
    print("PASS: cue gesture ownership, feedback oracle, mapping and UMP")
}

let help = """
Usage: djay6-cue-probe --help | --self-test | --mapping PATH | --live
  --live: hotcue, other, rec/shift/pad1/play down/up, quit
  --mapping PATH: create isolated mapping without overwrite
"""
do {
    switch Array(CommandLine.arguments.dropFirst()) {
    case [], ["--help"]: print(help)
    case ["--self-test"]: try selfTest()
    case let args where args.count == 2 && args[0] == "--mapping":
        let url = URL(fileURLWithPath: args[1])
        guard url.pathExtension == "djayMidiMapping" else { throw ProbeError.message("invalid mapping extension") }
        try mapping().write(to: url, options: .withoutOverwriting)
        print(url.path)
    case ["--live"]: try runLive()
    default: throw ProbeError.message("invalid arguments; use --help")
    }
} catch {
    FileHandle.standardError.write(Data("djay6-cue-probe: \(error)\n".utf8))
    exit(1)
}
