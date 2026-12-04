import CoreMIDI
import Darwin
import Foundation

let endpoint = "S4 MK3 Direct Loop Skip Probe"
let mappingName = "Direct Loop Skip Probe.djayMidiMapping"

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
    case "back": note = 60
    case "forward": note = 61
    default: return nil
    }
    return [Message(status: 0x90, data: note, value: 127),
            Message(status: 0x80, data: note, value: 0)]
}

func mapping() throws -> Data {
    let controls: [[String: Any]] = [
        ["keyPath": "turntable1.skipBackwardLoop", "midiChannel": 0, "midiMessageType": 1, "midiData": 60],
        ["keyPath": "turntable1.skipForwardLoop", "midiChannel": 0, "midiMessageType": 1, "midiData": 61]
    ]
    return try PropertyListSerialization.data(
        fromPropertyList: ["name": endpoint, "endpointName": endpoint, "schemeVersion": 1,
                           "version": 0, "controls": controls, "outputs": []],
        format: .xml, options: 0)
}

func selfTest() throws {
    guard command("back") == [Message(status: 0x90, data: 60, value: 127),
                               Message(status: 0x80, data: 60, value: 0)],
          command("forward") == [Message(status: 0x90, data: 61, value: 127),
                                  Message(status: 0x80, data: 61, value: 0)],
          command("invalid") == nil,
          command("forward")?.map(\.ump) == [0x2090_3d7f, 0x2080_3d00],
          let root = try PropertyListSerialization.propertyList(from: mapping(), format: nil) as? [String: Any],
          root["endpointName"] as? String == endpoint,
          let controls = root["controls"] as? [[String: Any]], controls.count == 2,
          controls[0]["keyPath"] as? String == "turntable1.skipBackwardLoop",
          controls[1]["keyPath"] as? String == "turntable1.skipForwardLoop",
          controls[0]["midiData"] as? Int == 60, controls[1]["midiData"] as? Int == 61,
          controls.allSatisfy({ $0["midiChannel"] as? Int == 0 && $0["midiMessageType"] as? Int == 1 }),
          (root["outputs"] as? [Any])?.isEmpty == true
    else { throw ProbeError.message("offline self-test failed") }
    print("PASS: direct-action mapping, commands and MIDI 1.0 UMP")
}

func check(_ status: OSStatus, _ action: String) throws {
    guard status == noErr else { throw ProbeError.message("\(action): OSStatus \(status)") }
}

func live() throws {
    for endpointRef in (0..<MIDIGetNumberOfSources()).map(MIDIGetSource) {
        var property: Unmanaged<CFString>?
        if MIDIObjectGetStringProperty(endpointRef, kMIDIPropertyName, &property) == noErr,
           let property, property.takeRetainedValue() as String == endpoint {
            throw ProbeError.message("MIDI source already in use: \(endpoint)")
        }
    }
    var client: MIDIClientRef = 0
    var source: MIDIEndpointRef = 0
    try check(MIDIClientCreate(endpoint as CFString, nil, nil, &client), "create MIDI client")
    defer { if source != 0 { MIDIEndpointDispose(source) }; MIDIClientDispose(client) }
    try check(MIDISourceCreateWithProtocol(client, endpoint as CFString, ._1_0, &source), "create MIDI source")
    print("LIVE \(endpoint), Deck A. Commands: back, forward, quit.")
    while let line = readLine() {
        let input = line.trimmingCharacters(in: .whitespacesAndNewlines)
        if input == "quit" { return }
        guard let messages = command(input) else {
            print("Invalid command; use back, forward, or quit.")
            continue
        }
        let words = messages.map(\.ump)
        var events = MIDIEventList()
        try withUnsafeMutablePointer(to: &events) { list in
            let packet = MIDIEventListInit(list, ._1_0)
            _ = MIDIEventListAdd(list, MemoryLayout<MIDIEventList>.size, packet, 0, words.count, words)
            try check(MIDIReceivedEventList(source, list), "send MIDI")
        }
        print("TX \(input) note \(messages[0].data) on/off (not proof of Djay action)")
    }
}

let help = """
Usage: loop-direct-probe --help | --self-test | --mapping PATH | --live
  --mapping PATH  Write isolated Djay mapping without overwriting
  --self-test     Verify mapping and MIDI commands offline
  --live          Create virtual source; stdin: back, forward, quit
"""

do {
    switch Array(CommandLine.arguments.dropFirst()) {
    case [], ["--help"]: print(help)
    case ["--self-test"]: try selfTest()
    case let args where args.count == 2 && args[0] == "--mapping":
        let url = URL(fileURLWithPath: args[1])
        guard url.pathExtension == "djayMidiMapping" else {
            throw ProbeError.message("mapping path must end in .djayMidiMapping")
        }
        try mapping().write(to: url, options: .withoutOverwriting)
        print(url.path)
    case ["--live"]: try live()
    default: throw ProbeError.message("invalid arguments; use --help")
    }
} catch {
    FileHandle.standardError.write(Data("loop-direct-probe: \(error)\n".utf8))
    exit(1)
}
