import CoreMIDI
import Foundation

private func checkMIDI(_ status: OSStatus, _ operation: String) throws {
    guard status == noErr else { throw ProbeError.message("\(operation): OSStatus \(status)") }
}

private final class TransportLog {
    private let lock = NSLock()
    private let clock = ISO8601DateFormatter()

    init() { clock.formatOptions = [.withInternetDateTime, .withFractionalSeconds] }

    func write(_ line: String) {
        lock.lock()
        defer { lock.unlock() }
        print("\(clock.string(from: Date())) \(line)")
        fflush(stdout)
    }
}

func runLive() throws {
    for endpoints in [(0..<MIDIGetNumberOfSources()).map(MIDIGetSource),
                      (0..<MIDIGetNumberOfDestinations()).map(MIDIGetDestination)] {
        for endpoint in endpoints {
            var property: Unmanaged<CFString>?
            if MIDIObjectGetStringProperty(endpoint, kMIDIPropertyName, &property) == noErr,
               let property, property.takeRetainedValue() as String == endpointName {
                throw ProbeError.message("MIDI endpoint already in use: \(endpointName)")
            }
        }
    }
    let log = TransportLog()
    var client: MIDIClientRef = 0
    var source: MIDIEndpointRef = 0
    var destination: MIDIEndpointRef = 0
    try checkMIDI(MIDIClientCreate(endpointName as CFString, nil, nil, &client), "create MIDI client")
    defer {
        if destination != 0 {
            let status = MIDIEndpointDispose(destination)
            if status != noErr { log.write("dispose destination: OSStatus \(status)") }
        }
        if source != 0 {
            let status = MIDIEndpointDispose(source)
            if status != noErr { log.write("dispose source: OSStatus \(status)") }
        }
        let status = MIDIClientDispose(client)
        if status != noErr { log.write("dispose client: OSStatus \(status)") }
    }
    try checkMIDI(MIDISourceCreateWithProtocol(client, endpointName as CFString, ._1_0, &source),
                  "create MIDI source")
    try checkMIDI(MIDIDestinationCreateWithProtocol(client, endpointName as CFString, ._1_0, &destination) {
        events, _ in
        let packetOffset = MemoryLayout<MIDIEventList>.offset(of: \.packet)!
        let wordsOffset = MemoryLayout<MIDIEventPacket>.offset(of: \.words)!
        var packet = UnsafeRawPointer(events).advanced(by: packetOffset).assumingMemoryBound(to: MIDIEventPacket.self)
        for _ in 0..<events.pointee.numPackets {
            let words = UnsafeRawPointer(packet).advanced(by: wordsOffset).assumingMemoryBound(to: UInt32.self)
            var index = 0
            while index < Int(packet.pointee.wordCount) {
                let word = words[index]
                let type = Int(word >> 28)
                if type == 2 {
                    log.write(String(format: "RX %02X %02X %02X hostTime=%llu",
                                     UInt8(truncatingIfNeeded: word >> 16),
                                     UInt8(truncatingIfNeeded: word >> 8),
                                     UInt8(truncatingIfNeeded: word), packet.pointee.timeStamp))
                } else {
                    log.write(String(format: "RX UMP type=%X word=%08X hostTime=%llu",
                                     type, word, packet.pointee.timeStamp))
                }
                let lengths = [1, 1, 1, 2, 2, 4, 1, 1, 2, 2, 3, 3, 4, 4, 4, 4]
                index += lengths[type]
            }
            packet = UnsafePointer(MIDIEventPacketNext(packet))
        }
    }, "create MIDI destination")
    log.write("LIVE \(endpointName); commands: hotcue, stems, magic, magic-b, quit")
    while let line = readLine() {
        let input = line.trimmingCharacters(in: .whitespacesAndNewlines)
        if input == "quit" { break }
        guard let messages = command(input) else {
            log.write("invalid command; use hotcue, stems, magic, magic-b, quit")
            continue
        }
        for message in messages {
            var word = message.ump
            var events = MIDIEventList()
            try withUnsafeMutablePointer(to: &events) { list in
                let packet = MIDIEventListInit(list, ._1_0)
                _ = MIDIEventListAdd(list, MemoryLayout<MIDIEventList>.size, packet, 0, 1, &word)
                try checkMIDI(MIDIReceivedEventList(source, list), "send MIDI")
            }
            log.write(String(format: "TX %@ %02X %02X %02X", input, message.status, message.data, message.value))
        }
    }
}
