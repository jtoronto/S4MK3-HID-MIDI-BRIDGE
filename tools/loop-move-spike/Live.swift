import CoreMIDI
import Darwin
import Foundation

private var now: UInt64 { DispatchTime.now().uptimeNanoseconds }

private func check(_ status: OSStatus, _ action: String) throws {
    if status != noErr { throw SpikeError.message("\(action): OSStatus \(status)") }
}

func receiveMIDI(_ events: UnsafePointer<MIDIEventList>) -> [Wire] {
    var messages: [Wire] = []
    // The synchronous visitor needs the Array value's address, not its element buffer.
    withUnsafeMutablePointer(to: &messages) { batch in
        MIDIEventListForEachEvent(events, { context, _, message in
            guard let context, message.type == .channelVoice1, message.group == 0 else { return }
            let voice = message.channelVoice1
            guard voice.status == .controlChange else { return }
            let wire = Wire(0xb0 | voice.channel, voice.controlChange.index, voice.controlChange.data)
            context.assumingMemoryBound(to: [Wire].self).pointee.append(wire)
        }, UnsafeMutableRawPointer(batch))
    }
    return messages
}

final class Live {
    private var gate = Gate()
    private var measures = Measurements()
    private var source: MIDIEndpointRef = 0
    private var destination: MIDIEndpointRef = 0
    private var client: MIDIClientRef = 0
    // Retain dispatch sources for the lifetime of this process, including while idle.
    private var reader: DispatchSourceRead?
    private var timer: DispatchSourceTimer?
    private let udp: Int32
    private let port: UInt16

    init(port: UInt16) throws {
        let fd = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP)
        guard fd >= 0 else { throw SpikeError.message("loopback socket: \(String(cString: strerror(errno)))") }
        var address = sockaddr_in()
        address.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
        address.sin_family = sa_family_t(AF_INET)
        address.sin_port = port.bigEndian
        address.sin_addr.s_addr = in_addr_t(INADDR_LOOPBACK).bigEndian
        let addressSize = socklen_t(address.sin_len)
        let result = withUnsafePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { bind(fd, $0, addressSize) }
        }
        guard result == 0, fcntl(fd, F_SETFL, O_NONBLOCK) == 0 else {
            let reason = String(cString: strerror(errno))
            close(fd)
            throw SpikeError.message("127.0.0.1:\(port): \(reason)")
        }
        udp = fd
        self.port = port
    }

    deinit {
        if destination != 0 { MIDIEndpointDispose(destination) }
        if source != 0 { MIDIEndpointDispose(source) }
        if client != 0 { MIDIClientDispose(client) }
        close(udp)
    }

    private func startMIDI() throws {
        let name = endpointName as CFString
        for endpoints in [(0..<MIDIGetNumberOfSources()).map(MIDIGetSource),
                          (0..<MIDIGetNumberOfDestinations()).map(MIDIGetDestination)] {
            for endpoint in endpoints {
                var property: Unmanaged<CFString>?
                if MIDIObjectGetStringProperty(endpoint, kMIDIPropertyName, &property) == noErr,
                   let property, property.takeRetainedValue() as String == endpointName {
                    throw SpikeError.message("MIDI endpoint already in use: \(endpointName)")
                }
            }
        }
        try check(MIDIClientCreate(name, nil, nil, &client), "create MIDI client")
        try check(MIDISourceCreateWithProtocol(client, name, ._1_0, &source), "create virtual source")
        try check(MIDIDestinationCreateWithProtocol(client, name, ._1_0, &destination) { [weak self] events, _ in
            let received = now
            let batch = receiveMIDI(events)
            guard !batch.isEmpty else { return }
            DispatchQueue.main.async { [weak self] in
                guard let self else { return }
                let effects = self.gate.midi(batch, at: received, now: now)
                self.apply(effects)
                self.log("MIDI RX @\(received) \(batch.map(\.hex).joined(separator: ", "))")
            }
        }, "create virtual destination")
    }

    private func send(_ first: Wire, _ second: Wire? = nil) throws -> UInt64 {
        var words = [first.ump]
        if let second { words.append(second.ump) }
        var events = MIDIEventList()
        try withUnsafeMutablePointer(to: &events) { list in
            let packet = MIDIEventListInit(list, ._1_0)
            // At most two words fit in the list's inline storage.
            _ = MIDIEventListAdd(list, MemoryLayout<MIDIEventList>.size, packet, 0, words.count, words)
            try check(MIDIReceivedEventList(source, list), "send MIDI (not retried)")
        }
        return now
    }

    private func log(_ text: String) { print("\(now) \(text)") }

    private func apply(_ effects: [Effect]) {
        do {
            for effect in effects {
                switch effect {
                case let .tx(first, second):
                    let sent = try send(first, second)
                    gate.sentBarrier(sent)
                    log("MIDI TX @\(sent) \(first.hex)\(second.map { ", \($0.hex)" } ?? "")")
                case let .move(wire, deadline, size, active):
                    if let deadline, now >= deadline {
                        log("REFUSE MOVE: deadline expired before MIDI send")
                        continue
                    }
                    let sent = try send(wire)
                    log("MIDI TX @\(sent) \(wire.hex) MOVE \(wire.value == 65 ? "+" : "-") size=\(size.label) mode=\(active ? "active" : "off")")
                case let .log(text): log(text)
                }
            }
        } catch {
            log("ABORT: \(error)")
            for case let .log(text) in gate.reset(now) { log(text) }
            exit(1)
        }
    }

    private func receive() {
        var buffer = [UInt8](repeating: 0, count: 65_536)
        // Bounded batch so periodic traffic cannot indefinitely starve the timer/MIDI.
        for _ in 0..<16 {
            let n = buffer.withUnsafeMutableBytes { recv(udp, $0.baseAddress, $0.count, 0) }
            if n < 0 {
                if errno != EAGAIN && errno != EWOULDBLOCK && errno != EINTR {
                    log("ABORT: OSC receive failed: \(String(cString: strerror(errno)))")
                    exit(1)
                }
                return
            }
            let received = now
            do {
                for observation in try observations(buffer.prefix(n)) {
                    switch observation {
                    case let .size(size):
                        apply(gate.loopSize(size, at: received, now: now))
                        log("OSC RX @\(received) loop/beats=\(size?.label ?? "unsupported")")
                    case let .number(field, value):
                        let old = measures.samples[field]?.value
                        measures.samples[field] = .init(value: value, at: received)
                        if field == .mode {
                            apply(gate.mode(value == 1 ? true : value == 0 ? false : nil, now: now))
                        } else if field == .loaded {
                            if value != 1 || old == 0 {
                                apply(gate.reset(now))
                                measures = Measurements()
                                measures.samples[.loaded] = .init(value: value, at: received)
                            }
                        }
                        if field != .time && old != value { log("OSC RX @\(received) \(field.rawValue)=\(value)") }
                    }
                }
            } catch {
                log("OSC IGNORE: \(error)")
            }
        }
    }

    private func command(_ input: String) {
        let fields = input.split(whereSeparator: \.isWhitespace).map(String.init)
        guard let op = fields.first else { return }
        log("CMD \(input)")
        if (op == "loop" || op == "move" || op == "rapid"),
           fields.count == 2 || (op == "rapid" && fields.count == 3),
           let direction = Direction(rawValue: fields[1]) {
            if op == "move" { apply(gate.move(direction, now: now)); return }
            if op == "loop" { apply(gate.loop(direction, now: now)); return }
            let move = fields.count == 3 ? Direction(rawValue: fields[2]) : direction
            guard let move else { log("Invalid rapid MOVE direction"); return }
            let loop = gate.loop(direction, now: now)
            apply(loop)
            if loop.contains(.tx(Wire(0xb0, loopCC, direction.value))) {
                apply(gate.move(move, now: now))
            } else { log("REFUSE rapid MOVE: LOOP was not sent") }
            return
        }
        switch (op, fields.count) {
        case ("sync", 1): apply(gate.sync(now))
        case ("reset", 1): apply(gate.reset(now)); measures = Measurements()
        case ("status", 1): log(gate.status); log(measures.report())
        case ("before", 1): measures.baseline = measures.samples; log("BEFORE \(gate.status) \(measures.report())")
        case ("after", 1):
            log("AFTER \(gate.status) \(measures.report())")
            for delta in measures.delta() { log(delta) }
        case ("mark", _): break // The CMD line is the timestamped marker.
        case ("quit", 1): apply(gate.reset(now)); exit(0)
        default: log("Invalid command; see --help")
        }
    }

    func run() throws -> Never {
        try startMIDI()
        log("LIVE \(endpointName); OSC UDP 127.0.0.1:\(port); Deck A only")
        let reader = DispatchSource.makeReadSource(fileDescriptor: udp, queue: .main)
        reader.setEventHandler { self.receive() }
        self.reader = reader
        reader.resume()
        let timer = DispatchSource.makeTimerSource(queue: .main)
        timer.schedule(deadline: .now(), repeating: .milliseconds(10))
        timer.setEventHandler { self.apply(self.gate.tick(now)) }
        self.timer = timer
        timer.resume()
        DispatchQueue.global().async {
            while let line = readLine() {
                DispatchQueue.main.sync { self.command(line) }
            }
            DispatchQueue.main.async { self.command("quit") }
        }
        dispatchMain()
    }
}
