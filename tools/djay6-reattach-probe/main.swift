import CoreMIDI
import Darwin
import Foundation

enum ProbeError: Error, CustomStringConvertible {
    case message(String)
    var description: String {
        switch self { case let .message(message): return message }
    }
}

enum Device: String, CaseIterable {
    case a, b
    var endpoint: String { self == .a ? "S4AttachA" : "S4AttachB" }
    var parameter: String { self == .a ? "FilterFXFilter" : "FilterFXFilterEcho" }
}

func select(_ input: String) throws -> Device {
    guard let device = Device(rawValue: input) else {
        throw ProbeError.message("device must be a or b")
    }
    return device
}

func words(for input: String) throws -> [UInt32] {
    guard input == "send" else { throw ProbeError.message("use send or quit") }
    return [0x2090_3c7f, 0x2080_3c00]
}

func mapping(_ device: Device) throws -> Data {
    let control: [String: Any] = [
        "keyPath": "turntable1.filterFXSelect", "actionParameter": device.parameter,
        "midiChannel": 0, "midiMessageType": 1, "midiData": 60
    ]
    return try PropertyListSerialization.data(
        fromPropertyList: ["name": device.endpoint, "endpointName": device.endpoint,
                           "schemeVersion": 1, "version": 0,
                           "controls": [control], "outputs": []],
        format: .xml, options: 0)
}

func selfTest() throws {
    guard Device.a.endpoint != Device.b.endpoint,
          Device.allCases.allSatisfy({ $0.endpoint.utf8.count <= 12 && $0.endpoint.unicodeScalars.allSatisfy(\.isASCII) }),
          try select("a") == .a, try select("b") == .b,
          try words(for: "send") == [0x2090_3c7f, 0x2080_3c00] else {
        throw ProbeError.message("selector, endpoint or MIDI failed")
    }
    for invalid in ["", "A", "c", "a b"] {
        do {
            _ = try select(invalid)
            throw ProbeError.message("selector accepted invalid input: \(invalid)")
        } catch ProbeError.message(let message) where message == "device must be a or b" {}
    }
    for device in Device.allCases {
        guard let root = try PropertyListSerialization.propertyList(from: mapping(device), format: nil) as? [String: Any],
              root["name"] as? String == device.endpoint,
              root["endpointName"] as? String == device.endpoint,
              root["schemeVersion"] as? Int == 1, root["version"] as? Int == 0,
              let controls = root["controls"] as? [[String: Any]], controls.count == 1,
              let control = controls.first, control.count == 5,
              control["keyPath"] as? String == "turntable1.filterFXSelect",
              control["actionParameter"] as? String == (device == .a ? "FilterFXFilter" : "FilterFXFilterEcho"),
              control["midiChannel"] as? Int == 0, control["midiMessageType"] as? Int == 1,
              control["midiData"] as? Int == 60,
              (root["outputs"] as? [Any])?.isEmpty == true else {
            throw ProbeError.message("mapping failed for \(device.rawValue)")
        }
    }
    print("PASS: device selector, distinct endpoints, both mappings and identical MIDI pulse")
}

func check(_ status: OSStatus, _ action: String) throws {
    guard status == noErr else { throw ProbeError.message("\(action): OSStatus \(status)") }
}

func live(_ device: Device) throws {
    let lockPath = NSTemporaryDirectory() + "djay6-reattach-probe.lock"
    let lock = open(lockPath, O_CREAT | O_RDWR, S_IRUSR | S_IWUSR)
    guard lock >= 0 else { throw ProbeError.message("cannot open probe lock: \(String(cString: strerror(errno)))") }
    defer { close(lock) }
    guard flock(lock, LOCK_EX | LOCK_NB) == 0 else {
        throw ProbeError.message("another reattach probe is active")
    }
    for ref in (0..<MIDIGetNumberOfSources()).map(MIDIGetSource) {
        var name: Unmanaged<CFString>?
        if MIDIObjectGetStringProperty(ref, kMIDIPropertyName, &name) == noErr, let name {
            let sourceName = name.takeRetainedValue() as String
            if Device.allCases.contains(where: { $0.endpoint == sourceName }) {
                throw ProbeError.message("reattach MIDI source already exists: \(sourceName)")
            }
        }
    }
    var client: MIDIClientRef = 0
    var source: MIDIEndpointRef = 0
    try check(MIDIClientCreate(device.endpoint as CFString, nil, nil, &client), "create MIDI client")
    defer { if source != 0 { MIDIEndpointDispose(source) }; MIDIClientDispose(client) }
    try check(MIDISourceCreateWithProtocol(client, device.endpoint as CFString, ._1_0, &source), "create MIDI source")
    print("LIVE \(device.endpoint). Commands: send, quit.")
    while let line = readLine() {
        let input = line.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if input == "quit" { return }
        let eventWords: [UInt32]
        do { eventWords = try words(for: input) }
        catch { print(error); continue }
        var events = MIDIEventList()
        try withUnsafeMutablePointer(to: &events) { list in
            let packet = MIDIEventListInit(list, ._1_0)
            _ = MIDIEventListAdd(list, MemoryLayout<MIDIEventList>.size, packet, 0, eventWords.count, eventWords)
            try check(MIDIReceivedEventList(source, list), "send MIDI")
        }
        print("TX channel 1 note 60 on/off (not proof of djay action)")
    }
}

do {
    let args = Array(CommandLine.arguments.dropFirst())
    switch args {
    case [], ["--help"]:
        print("Usage: djay6-reattach-probe --help | --self-test | --mapping a|b PATH | --live a|b")
    case ["--self-test"]: try selfTest()
    case let args where args.count == 3 && args[0] == "--mapping":
        let device = try select(args[1])
        let url = URL(fileURLWithPath: args[2])
        guard url.pathExtension == "djayMidiMapping" else { throw ProbeError.message("mapping path must end in .djayMidiMapping") }
        try mapping(device).write(to: url, options: .withoutOverwriting)
        print(url.path)
    case let args where args.count == 2 && args[0] == "--live":
        let device = try select(args[1])
        setbuf(stdout, nil)
        try live(device)
    default: throw ProbeError.message("invalid arguments; use --help")
    }
} catch {
    FileHandle.standardError.write(Data("djay6-reattach-probe: \(error)\n".utf8))
    exit(1)
}
