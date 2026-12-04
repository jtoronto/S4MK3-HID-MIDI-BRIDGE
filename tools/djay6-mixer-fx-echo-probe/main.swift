import CoreMIDI
import Darwin
import Foundation

let endpoint = "S4EchoProbe"

enum ProbeError: Error, CustomStringConvertible {
    case message(String)
    var description: String {
        switch self { case let .message(message): return message }
    }
}

enum Effect: String, CaseIterable {
    case filter, echo
    var parameter: String {
        switch self {
        case .filter: return "FilterFXFilter"
        case .echo: return "FilterFXFilterEcho"
        }
    }
    var index: Int { self == .filter ? 0 : 1 }
}

struct Message: Equatable {
    let status: UInt8
    let note: UInt8
    let value: UInt8
    var ump: UInt32 { 0x2000_0000 | UInt32(status) << 16 | UInt32(note) << 8 | UInt32(value) }
}

func pulse(_ note: UInt8) -> [Message] {
    [Message(status: 0x90, note: note, value: 127),
     Message(status: 0x80, note: note, value: 0)]
}

struct Gesture {
    private var held: Effect?
    private var used = false

    mutating func handle(_ input: String) throws -> [Message] {
        let parts = input.split(separator: " ").map(String.init)
        if parts == ["next", "a"], held == nil { return pulse(90) }
        if parts.count == 2, parts[0] == "press", let effect = Effect(rawValue: parts[1]) {
            guard held == nil else { throw ProbeError.message("release the held effect first") }
            held = effect
            used = false
            return []
        }
        if parts.count == 2, parts[0] == "on", let effect = held,
           let deck = ["a", "b", "c", "d"].firstIndex(of: parts[1]) {
            used = true
            return pulse(UInt8(70 + effect.index * 4 + deck))
        }
        if parts == ["release"], let effect = held {
            held = nil
            return used ? [] : pulse(UInt8(60 + effect.index))
        }
        throw ProbeError.message("use press filter|echo, on a|b|c|d, release, next a, or quit")
    }
}

func mapping() throws -> Data {
    var controls: [[String: Any]] = []
    for effect in Effect.allCases {
        controls.append(["keyPath": "mixer.filterFXSelect", "actionParameter": effect.parameter,
                         "midiChannel": 0, "midiMessageType": 1, "midiData": 60 + effect.index])
        for deck in 0..<4 {
            controls.append(["keyPath": "turntable\(deck + 1).filterFXSelect",
                             "actionParameter": effect.parameter, "midiChannel": 0,
                             "midiMessageType": 1, "midiData": 70 + effect.index * 4 + deck])
        }
    }
    controls.append(["keyPath": "turntable1.filterFXSelectNext", "midiChannel": 0,
                     "midiMessageType": 1, "midiData": 90])
    return try PropertyListSerialization.data(
        fromPropertyList: ["name": endpoint, "endpointName": endpoint, "schemeVersion": 1,
                           "version": 0, "controls": controls, "outputs": []],
        format: .xml, options: 0)
}

func selfTest() throws {
    var gesture = Gesture()
    guard endpoint.utf8.count <= 12, endpoint.unicodeScalars.allSatisfy(\.isASCII),
          try gesture.handle("next a") == pulse(90) else { throw ProbeError.message("endpoint or next failed") }
    for effect in Effect.allCases {
        guard try gesture.handle("press \(effect.rawValue)").isEmpty,
              try gesture.handle("release") == pulse(UInt8(60 + effect.index))
        else { throw ProbeError.message("tap failed") }
        for (deck, name) in ["a", "b", "c", "d"].enumerated() {
            guard try gesture.handle("press \(effect.rawValue)").isEmpty,
                  try gesture.handle("on \(name)") == pulse(UInt8(70 + effect.index * 4 + deck)),
                  try gesture.handle("release").isEmpty else { throw ProbeError.message("chord failed") }
        }
    }
    guard try gesture.handle("press echo").isEmpty,
          try gesture.handle("on a") == pulse(74),
          try gesture.handle("on d") == pulse(77),
          try gesture.handle("release").isEmpty else { throw ProbeError.message("multi-deck chord failed") }
    guard try gesture.handle("press echo").isEmpty else { throw ProbeError.message("press emitted MIDI") }
    do {
        _ = try gesture.handle("next a")
        throw ProbeError.message("next accepted during hold")
    } catch ProbeError.message(let message) where message != "next accepted during hold" {
        // The control must not interfere with a pending gesture.
    }
    guard try gesture.handle("release") == pulse(61) else { throw ProbeError.message("hold state changed") }
    guard pulse(60).map(\.ump) == [0x2090_3c7f, 0x2080_3c00],
          let root = try PropertyListSerialization.propertyList(from: mapping(), format: nil) as? [String: Any],
          root["endpointName"] as? String == endpoint,
          let controls = root["controls"] as? [[String: Any]], controls.count == 11,
          (root["outputs"] as? [Any])?.isEmpty == true else { throw ProbeError.message("mapping or UMP failed") }
    for effect in Effect.allCases {
        let group = Array(controls[(effect.index * 5)..<(effect.index * 5 + 5)])
        let paths = ["mixer.filterFXSelect"] + (1...4).map { "turntable\($0).filterFXSelect" }
        let notes = [60 + effect.index] + (0..<4).map { 70 + effect.index * 4 + $0 }
        for i in 0..<5 {
            guard group[i]["keyPath"] as? String == paths[i],
                  group[i]["actionParameter"] as? String == effect.parameter,
                  group[i]["midiData"] as? Int == notes[i],
                  group[i]["midiChannel"] as? Int == 0,
                  group[i]["midiMessageType"] as? Int == 1 else { throw ProbeError.message("mapping entry failed") }
        }
    }
    let next = controls[10]
    guard next["keyPath"] as? String == "turntable1.filterFXSelectNext",
          next["actionParameter"] == nil, next["midiData"] as? Int == 90,
          next["midiChannel"] as? Int == 0, next["midiMessageType"] as? Int == 1,
          Effect.echo.parameter == "FilterFXFilterEcho" else { throw ProbeError.message("positive control failed") }
    print("PASS: endpoint, Echo parameters, tap/chord routing, next control and MIDI UMP")
}

func check(_ status: OSStatus, _ action: String) throws {
    guard status == noErr else { throw ProbeError.message("\(action): OSStatus \(status)") }
}

func live() throws {
    for ref in (0..<MIDIGetNumberOfSources()).map(MIDIGetSource) {
        var name: Unmanaged<CFString>?
        if MIDIObjectGetStringProperty(ref, kMIDIPropertyName, &name) == noErr,
           let name, name.takeRetainedValue() as String == endpoint {
            throw ProbeError.message("MIDI source already in use: \(endpoint)")
        }
    }
    var client: MIDIClientRef = 0
    var source: MIDIEndpointRef = 0
    try check(MIDIClientCreate(endpoint as CFString, nil, nil, &client), "create MIDI client")
    defer { if source != 0 { MIDIEndpointDispose(source) }; MIDIClientDispose(client) }
    try check(MIDISourceCreateWithProtocol(client, endpoint as CFString, ._1_0, &source), "create MIDI source")
    print("LIVE \(endpoint). Commands: press filter|echo, on a|b|c|d, release, next a, quit.")
    var gesture = Gesture()
    while let line = readLine() {
        let input = line.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if input == "quit" { return }
        let messages: [Message]
        do { messages = try gesture.handle(input) }
        catch { print(error); continue }
        if messages.isEmpty { print("NO MIDI: \(input)"); continue }
        let words = messages.map(\.ump)
        var events = MIDIEventList()
        try withUnsafeMutablePointer(to: &events) { list in
            let packet = MIDIEventListInit(list, ._1_0)
            _ = MIDIEventListAdd(list, MemoryLayout<MIDIEventList>.size, packet, 0, words.count, words)
            try check(MIDIReceivedEventList(source, list), "send MIDI")
        }
        print("TX note \(messages[0].note) on/off (not proof of Djay action)")
    }
}

do {
    switch Array(CommandLine.arguments.dropFirst()) {
    case [], ["--help"]:
        print("Usage: djay6-mixer-fx-echo-probe --help | --self-test | --mapping PATH | --live")
    case ["--self-test"]: try selfTest()
    case let args where args.count == 2 && args[0] == "--mapping":
        let url = URL(fileURLWithPath: args[1])
        guard url.pathExtension == "djayMidiMapping" else { throw ProbeError.message("mapping path must end in .djayMidiMapping") }
        try mapping().write(to: url, options: .withoutOverwriting)
        print(url.path)
    case ["--live"]:
        setbuf(stdout, nil)
        try live()
    default: throw ProbeError.message("invalid arguments; use --help")
    }
} catch {
    FileHandle.standardError.write(Data("djay6-mixer-fx-echo-probe: \(error)\n".utf8))
    exit(1)
}
