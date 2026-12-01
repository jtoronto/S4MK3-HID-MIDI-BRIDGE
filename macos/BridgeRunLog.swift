import Foundation

/// Lifecycle metadata is separate from the rolling child output so verbose runs
/// cannot evict their launch context or exit result.
struct BridgeRunLog: Sendable {
    private static let retainedRuns = 10
    let directory: URL
    private var sessionFile: URL { directory.appendingPathComponent("session.log") }

    init(root: URL, id: UUID, launchDetails: String) throws {
        let fm = FileManager.default
        try fm.createDirectory(at: root, withIntermediateDirectories: true,
                               attributes: [.posixPermissions: 0o700])
        let date = ISO8601DateFormatter().string(from: Date())
        directory = root.appendingPathComponent("\(date)-\(id.uuidString).bridge-run", isDirectory: true)
        try fm.createDirectory(at: directory, withIntermediateDirectories: false,
                               attributes: [.posixPermissions: 0o700])
        try Data("\(date) LAUNCH \(launchDetails)\n".utf8).write(to: sessionFile)
    }

    func record(_ event: String) throws {
        let file = try FileHandle(forWritingTo: sessionFile)
        defer { try? file.close() }
        try file.seekToEnd()
        try file.write(contentsOf: Data("\(ISO8601DateFormatter().string(from: Date())) \(event)\n".utf8))
    }

    static func prune(in root: URL, keeping current: URL) throws {
        let fm = FileManager.default
        let runs = try fm.contentsOfDirectory(at: root, includingPropertiesForKeys: [.isDirectoryKey, .creationDateKey])
            .filter { url in
                guard url.pathExtension == "bridge-run",
                      UUID(uuidString: String(url.deletingPathExtension().lastPathComponent.suffix(36))) != nil
                else { return false }
                return try url.resourceValues(forKeys: [.isDirectoryKey]).isDirectory == true
            }
            .filter { $0.lastPathComponent != current.lastPathComponent }
            .map { url in (url, try url.resourceValues(forKeys: [.creationDateKey]).creationDate ?? .distantPast) }
            .sorted { $0.1 > $1.1 }
        for (old, _) in runs.dropFirst(retainedRuns - 1) {
            try fm.removeItem(at: old)
        }
    }

    /// Owned exclusively by the pipe reader. Writes never run on the main actor.
    struct Output {
        private static let segmentBytes = 4 * 1024 * 1024
        private let current: URL
        private let previous: URL
        private var file: FileHandle?
        private var bytes = 0

        init(run: BridgeRunLog) {
            current = run.directory.appendingPathComponent("bridge.log")
            previous = run.directory.appendingPathComponent("bridge.previous.log")
        }

        mutating func append(_ line: String) throws {
            var data = Data(line.utf8.suffix(Self.segmentBytes - 1))
            data.append(10)
            if let file, bytes + data.count > Self.segmentBytes {
                try file.close()
                self.file = nil
                let fm = FileManager.default
                if fm.fileExists(atPath: previous.path) { try fm.removeItem(at: previous) }
                try fm.moveItem(at: current, to: previous)
                bytes = 0
            }
            if file == nil {
                try Data().write(to: current, options: .withoutOverwriting)
                file = try FileHandle(forWritingTo: current)
            }
            try file?.write(contentsOf: data)
            bytes += data.count
        }
    }
}
