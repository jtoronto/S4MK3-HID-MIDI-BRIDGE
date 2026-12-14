import Foundation
import Darwin

let dumpPacket = Array("/djay/request/dumpAll\0\0\0,\0\0\0".utf8)

// Standalone recorder. Timestamps are Unix and system-boot monotonic nanoseconds,
// so they can be correlated with a MIDI recorder using the same clock domains.
enum RecorderError: Error, CustomStringConvertible {
    case message(String)
    var description: String {
        switch self { case .message(let message): return message }
    }
}

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data("osc: \(message)\n".utf8))
    exit(1)
}

func clockNS(_ clock: clockid_t) -> UInt64 {
    var ts = timespec()
    guard clock_gettime(clock, &ts) == 0 else { fail("clock_gettime: \(String(cString: strerror(errno)))") }
    return UInt64(ts.tv_sec) * 1_000_000_000 + UInt64(ts.tv_nsec)
}

struct OSCReader {
    let bytes: [UInt8]
    var offset = 0

    mutating func take(_ count: Int) throws -> [UInt8] {
        guard count >= 0, count <= bytes.count - offset else { throw RecorderError.message("truncated packet") }
        defer { offset += count }
        return Array(bytes[offset..<offset + count])
    }

    mutating func uint32() throws -> UInt32 {
        try take(4).reduce(UInt32(0)) { ($0 << 8) | UInt32($1) }
    }

    mutating func uint64() throws -> UInt64 {
        try take(8).reduce(UInt64(0)) { ($0 << 8) | UInt64($1) }
    }

    mutating func string() throws -> String {
        guard let end = bytes[offset...].firstIndex(of: 0),
              let value = String(bytes: bytes[offset..<end], encoding: .utf8) else {
            throw RecorderError.message("invalid OSC string")
        }
        let padded = (end - offset + 4) & ~3
        let raw = try take(padded)
        guard raw[(end - (offset - padded))...].allSatisfy({ $0 == 0 }) else {
            throw RecorderError.message("nonzero string padding")
        }
        return value
    }
}

func decodeOSC(_ bytes: [UInt8], depth: Int = 0) throws -> [String: Any] {
    guard depth < 32 else { throw RecorderError.message("bundle nesting limit exceeded") }
    var r = OSCReader(bytes: bytes)
    let address = try r.string()
    if address == "#bundle" {
        let timetag = try r.uint64()
        var elements: [[String: Any]] = []
        while r.offset < bytes.count {
            let length = Int(try r.uint32())
            guard length > 0, length % 4 == 0 else { throw RecorderError.message("invalid bundle element length") }
            elements.append(try decodeOSC(r.take(length), depth: depth + 1))
        }
        return ["kind": "bundle", "timetag_hex": String(format: "%016llx", timetag), "elements": elements]
    }
    guard address.hasPrefix("/") else { throw RecorderError.message("invalid OSC address") }
    let tags = try r.string()
    guard tags.hasPrefix(",") else { throw RecorderError.message("missing OSC type tag string") }
    var arguments: [[String: Any]] = []
    for tag in tags.dropFirst() {
        var value: Any
        switch tag {
        case "i": value = Int32(bitPattern: try r.uint32())
        case "f":
            let n = Float(bitPattern: try r.uint32())
            value = n.isFinite ? (Double(n) as Any) : String(describing: n)
        case "s", "S": value = try r.string()
        case "b":
            let size = Int(try r.uint32())
            let data = try r.take(size)
            let padding = try r.take((4 - size % 4) % 4)
            guard padding.allSatisfy({ $0 == 0 }) else { throw RecorderError.message("nonzero blob padding") }
            value = Data(data).base64EncodedString()
        case "h": value = String(Int64(bitPattern: try r.uint64()))
        case "t": value = String(format: "%016llx", try r.uint64())
        case "d":
            let n = Double(bitPattern: try r.uint64())
            value = n.isFinite ? (n as Any) : String(describing: n)
        case "c", "r", "m": value = try r.uint32()
        case "T": value = true
        case "F": value = false
        case "N": value = NSNull()
        case "I": value = "impulse"
        default: throw RecorderError.message("unsupported OSC type tag \(tag)")
        }
        arguments.append(["type": String(tag), "value": value])
    }
    guard r.offset == bytes.count else { throw RecorderError.message("trailing OSC data") }
    return ["kind": "message", "address": address, "types": tags, "arguments": arguments]
}

func socketAddress(port: UInt16) -> sockaddr_in {
    var address = sockaddr_in()
    address.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
    address.sin_family = sa_family_t(AF_INET)
    address.sin_port = port.bigEndian
    address.sin_addr = in_addr(s_addr: in_addr_t(INADDR_LOOPBACK).bigEndian)
    return address
}

func selftest() throws {
    let expectedDump: [UInt8] = [0x2f, 0x64, 0x6a, 0x61, 0x79, 0x2f, 0x72, 0x65,
                                 0x71, 0x75, 0x65, 0x73, 0x74, 0x2f, 0x64, 0x75,
                                 0x6d, 0x70, 0x41, 0x6c, 0x6c, 0, 0, 0, 0x2c, 0, 0, 0]
    guard dumpPacket == expectedDump else { throw RecorderError.message("dump packet selftest failed") }
    let message: [UInt8] = [47, 116, 0, 0, 44, 105, 102, 115, 84, 78, 98, 0,
                            0, 0, 0, 42, 63, 128, 0, 0, 104, 105, 0, 0,
                            0, 0, 0, 3, 1, 2, 3, 0]
    let decoded = try decodeOSC(message)
    guard decoded["address"] as? String == "/t",
          let args = decoded["arguments"] as? [[String: Any]], args.count == 6,
          args[0]["value"] as? Int32 == 42, args[1]["value"] as? Double == 1,
          args[2]["value"] as? String == "hi", args[5]["value"] as? String == "AQID" else {
        throw RecorderError.message("message decoding selftest failed")
    }
    let bundle: [UInt8] = Array("#bundle\0".utf8) + [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, UInt8(message.count)] + message
    let nested = try decodeOSC(bundle)
    guard (nested["elements"] as? [[String: Any]])?.count == 1 else {
        throw RecorderError.message("bundle decoding selftest failed")
    }
    do {
        _ = try decodeOSC(Array(message.dropLast()))
        throw RecorderError.message("truncated packet accepted")
    } catch let error as RecorderError where error.description == "truncated packet accepted" { throw error }
    catch {}
    print("selftest: dump packet, OSC messages, bundles, blobs and malformed packets passed")
}

func run(path: String) throws {
    let fd = open(path, O_WRONLY | O_CREAT | O_EXCL, S_IRUSR | S_IWUSR)
    guard fd >= 0 else { throw RecorderError.message("open \(path): \(String(cString: strerror(errno)))") }
    let log = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
    let sock = socket(AF_INET, SOCK_DGRAM, 0)
    guard sock >= 0 else { throw RecorderError.message("socket: \(String(cString: strerror(errno)))") }
    defer { close(sock) }
    var local = socketAddress(port: 19100)
    let bound = withUnsafePointer(to: &local) {
        $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { bind(sock, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) }
    }
    guard bound == 0 else { throw RecorderError.message("bind 127.0.0.1:19100: \(String(cString: strerror(errno)))") }

    func record(_ fields: [String: Any], wall: UInt64? = nil, mono: UInt64? = nil) throws {
        var entry = fields
        entry["unix_ns"] = wall ?? clockNS(CLOCK_REALTIME)
        entry["monotonic_ns"] = mono ?? clockNS(CLOCK_MONOTONIC_RAW)
        var data = try JSONSerialization.data(withJSONObject: entry, options: [.sortedKeys, .fragmentsAllowed])
        data.append(10)
        try log.write(contentsOf: data)
    }

    try record(["event": "start", "receive": "127.0.0.1:19100", "dump_target": "127.0.0.1:19101"])
    print("Listening on 127.0.0.1:19100; commands: mark TEXT, reset, dump, quit")
    fflush(stdout)
    var pending = [UInt8]()
    var lastDump: UInt64?
    var running = true
    while running {
        var fds = [pollfd(fd: sock, events: Int16(POLLIN), revents: 0),
                   pollfd(fd: STDIN_FILENO, events: Int16(POLLIN), revents: 0)]
        if poll(&fds, nfds_t(fds.count), -1) < 0 {
            if errno == EINTR { continue }
            throw RecorderError.message("poll: \(String(cString: strerror(errno)))")
        }
        if fds[0].revents & Int16(POLLIN) != 0 {
            var buffer = [UInt8](repeating: 0, count: 65535)
            var peer = sockaddr_in()
            var peerLen = socklen_t(MemoryLayout<sockaddr_in>.size)
            let count = withUnsafeMutablePointer(to: &peer) {
                $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                    recvfrom(sock, &buffer, buffer.count, 0, $0, &peerLen)
                }
            }
            let wall = clockNS(CLOCK_REALTIME), mono = clockNS(CLOCK_MONOTONIC_RAW)
            guard count >= 0 else { throw RecorderError.message("recvfrom: \(String(cString: strerror(errno)))") }
            let bytes = Array(buffer.prefix(count))
            var entry: [String: Any] = ["event": "datagram", "raw_base64": Data(bytes).base64EncodedString(),
                                        "source_port": Int(UInt16(bigEndian: peer.sin_port))]
            do { entry["osc"] = try decodeOSC(bytes) }
            catch { entry["decode_error"] = String(describing: error) }
            try record(entry, wall: wall, mono: mono)
        }
        if fds[1].revents & Int16(POLLIN | POLLHUP) != 0 {
            var buffer = [UInt8](repeating: 0, count: 4096)
            let count = read(STDIN_FILENO, &buffer, buffer.count)
            guard count >= 0 else { throw RecorderError.message("stdin: \(String(cString: strerror(errno)))") }
            if count == 0 { running = false; continue }
            pending.append(contentsOf: buffer.prefix(count))
            while let newline = pending.firstIndex(of: 10) {
                let line = String(decoding: pending[..<newline], as: UTF8.self).trimmingCharacters(in: .newlines)
                pending.removeFirst(newline + 1)
                if line == "quit" { try record(["event": "quit"]); running = false; break }
                else if line == "reset" { try record(["event": "reset"]) }
                else if line.hasPrefix("mark "), !line.dropFirst(5).isEmpty {
                    try record(["event": "mark", "text": String(line.dropFirst(5))])
                } else if line == "dump" {
                    let now = clockNS(CLOCK_MONOTONIC_RAW)
                    if let last = lastDump, now - last < 1_000_000_000 {
                        try record(["event": "dump_rate_limited"])
                        print("dump rate limited (one per second)")
                    } else {
                        let packet = dumpPacket
                        var destination = socketAddress(port: 19101)
                        let sent = packet.withUnsafeBytes { data in
                            withUnsafePointer(to: &destination) {
                                $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                                    sendto(sock, data.baseAddress, data.count, 0, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
                                }
                            }
                        }
                        guard sent == packet.count else { throw RecorderError.message("sendto: \(String(cString: strerror(errno)))") }
                        lastDump = now
                        try record(["event": "dump", "raw_base64": Data(packet).base64EncodedString()])
                        print("dump sent")
                    }
                } else { print("unknown command: \(line)") }
                fflush(stdout)
            }
        }
    }
}

do {
    let args = Array(CommandLine.arguments.dropFirst())
    if args == ["--selftest"] { try selftest() }
    else if args.count == 1, !args[0].hasPrefix("-") { try run(path: args[0]) }
    else { throw RecorderError.message("usage: osc <new-log.jsonl> | --selftest") }
} catch { fail(String(describing: error)) }
