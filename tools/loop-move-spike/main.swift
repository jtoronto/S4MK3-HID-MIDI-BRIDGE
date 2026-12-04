import Darwin
import Foundation

let help = """
Usage: loop-move-spike --help | --self-test | --mapping PATH | --live [--port PORT]
  --mapping PATH   Write a .djayMidiMapping (offline; refuses overwrite)
  --self-test      Run deterministic tests (offline)
  --live           Create \(endpointName) and listen on 127.0.0.1
  --port PORT      Override the live OSC UDP port (default \(oscPort); 1–65535)

Live stdin (Deck A only):
  loop +|-                 One native LOOP detent
  move +|-                 One native MOVE detent
  rapid +|- [move +|-]     LOOP then MOVE in one command; optional second sign
                            (example: rapid + -)
  sync                     Reissue selector for the last observed LOOP size
  status                   Report gate state and OSC diagnostic samples
  before / after           Snapshot paused track / report displacement
  mark TEXT                Add a timestamped marker
  reset / quit             Discard evidence / exit
"""

func livePort(_ options: ArraySlice<String>) throws -> UInt16 {
    if options.isEmpty { return oscPort }
    guard options.count == 2, options.first == "--port", let value = options.last else {
        throw SpikeError.message("expected --live [--port PORT]; use --help")
    }
    guard let port = UInt16(value), port != 0 else {
        throw SpikeError.message("--port must be an integer from 1 to 65535")
    }
    return port
}

do {
    switch Array(CommandLine.arguments.dropFirst()) {
    case [], ["--help"]: print(help)
    case ["--self-test"]: try selfTest()
    case let args where args.count == 2 && args[0] == "--mapping":
        let url = URL(fileURLWithPath: args[1])
        guard url.pathExtension == "djayMidiMapping" else {
            throw SpikeError.message("mapping path must end in .djayMidiMapping")
        }
        try mapping().write(to: url, options: .withoutOverwriting)
        print(url.path)
    case let args where args.first == "--live":
        let port = try livePort(args.dropFirst())
        setvbuf(stdout, nil, _IOLBF, 0)
        try Live(port: port).run()
    default: throw SpikeError.message("invalid arguments; use --help")
    }
} catch {
    FileHandle.standardError.write(Data("loop-move-spike: \(error)\n".utf8))
    exit(1)
}
