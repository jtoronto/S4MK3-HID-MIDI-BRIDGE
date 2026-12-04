import Foundation
import Darwin

let endpointName = "D6 Pad Probe"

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

func command(_ input: String) -> [Message]? {
    let note: UInt8
    switch input {
    case "hotcue": note = 60
    case "stems": note = 61
    case "magic": note = 62
    default: return nil
    }
    return [Message(status: 0x90, data: note, value: 127),
            Message(status: 0x80, data: note, value: 0)]
}

func mapping() throws -> Data {
    func control(_ path: String, _ note: Int) -> [String: Any] {
        ["keyPath": "turntable1.\(path)", "midiChannel": 0, "midiData": note,
         "midiMessageType": 1, "midiMinValue": 0, "midiMaxValue": 127]
    }
    var magic = control("toggleMagicCuePoints", 62)
    // Candidate embedded output, distinct from the prior top-level CC 32.
    magic["output"] = ["midiData": 34, "midiMessageType": 3]
    let outputs: [[String: Any]] = [
        ["controlType": "control", "keyPath": "midiModel.turntable1.padModeIsHotCue",
         "midiChannel": 4, "midiData": 1, "midiMaxValue": 127, "midiMessageType": 1, "midiMinValue": 1],
        ["controlType": "control", "keyPath": "midiModel.turntable1.padModeIsUnmixer",
         "midiChannel": 4, "midiData": 4, "midiMaxValue": 127, "midiMessageType": 1, "midiMinValue": 1],
        ["keyPath": "turntable1.magicCuePointsActive", "midiChannel": 0, "midiData": 32,
         "midiMessageType": 3, "midiMinValue": 0, "midiMaxValue": 127]
    ]
    return try PropertyListSerialization.data(
        fromPropertyList: ["name": endpointName, "endpointName": endpointName,
                           "schemeVersion": 1, "version": 0,
                           "controls": [control("padModeHotCue", 60),
                                        control("padModeUnmixer", 61), magic],
                           "outputs": outputs], format: .xml, options: 0)
}

func selfTest() throws {
    func require(_ condition: Bool, _ label: String) throws {
        if !condition { throw ProbeError.message("self-test: \(label)") }
    }
    for (name, note): (String, UInt8) in [("hotcue", 60), ("stems", 61), ("magic", 62)] {
        try require(command(name) == [Message(status: 0x90, data: note, value: 127),
                                      Message(status: 0x80, data: note, value: 0)], name)
    }
    try require(command("other") == nil, "invalid command")
    try require(command("magic")?.map(\.ump) == [0x2090_3e7f, 0x2080_3e00], "UMP")
    guard let root = try PropertyListSerialization.propertyList(from: mapping(), format: nil) as? [String: Any],
          let controls = root["controls"] as? [[String: Any]],
          let outputs = root["outputs"] as? [[String: Any]] else {
        throw ProbeError.message("self-test: invalid mapping")
    }
    try require(root["endpointName"] as? String == endpointName, "endpoint")
    let inputs = ["turntable1.padModeHotCue": 60, "turntable1.padModeUnmixer": 61,
                  "turntable1.toggleMagicCuePoints": 62]
    try require(controls.count == inputs.count, "input count")
    for entry in controls {
        guard let key = entry["keyPath"] as? String else { throw ProbeError.message("missing key") }
        try require(entry["midiData"] as? Int == inputs[key] && entry["midiChannel"] as? Int == 0 &&
                    entry["midiMessageType"] as? Int == 1, "input \(key)")
    }
    guard let candidate = controls.last?["output"] as? [String: Any] else {
        throw ProbeError.message("self-test: embedded output")
    }
    try require(candidate["midiData"] as? Int == 34 && candidate["midiMessageType"] as? Int == 3,
                "candidate output")
    let factory: [[String: AnyHashable]] = [
        ["controlType": "control", "keyPath": "midiModel.turntable1.padModeIsHotCue",
         "midiChannel": 4, "midiData": 1, "midiMaxValue": 127, "midiMessageType": 1, "midiMinValue": 1],
        ["controlType": "control", "keyPath": "midiModel.turntable1.padModeIsUnmixer",
         "midiChannel": 4, "midiData": 4, "midiMaxValue": 127, "midiMessageType": 1, "midiMinValue": 1]
    ]
    try require(outputs.count == 3, "output count")
    for index in 0..<2 {
        try require(NSDictionary(dictionary: outputs[index]).isEqual(to: factory[index]), "factory row \(index)")
    }
    try require(outputs[2]["keyPath"] as? String == "turntable1.magicCuePointsActive" &&
                outputs[2]["midiChannel"] as? Int == 0 && outputs[2]["midiData"] as? Int == 32 &&
                outputs[2]["midiMessageType"] as? Int == 3, "prior magic output")
    print("PASS: commands, UMP, exact factory rows and candidate outputs")
}

let help = """
Usage: djay6-pad-probe --help | --self-test | --mapping PATH | --live
  --live: hotcue, stems, magic, quit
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
    FileHandle.standardError.write(Data("djay6-pad-probe: \(error)\n".utf8))
    exit(1)
}
