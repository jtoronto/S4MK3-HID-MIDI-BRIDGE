import AppKit
import Combine
import CoreFoundation
import Darwin
import SwiftUI
import UniformTypeIdentifiers

enum AppError: LocalizedError {
    case invalid(String)

    var errorDescription: String? {
        switch self {
        case .invalid(let message): return message
        }
    }
}

enum BridgeMode: String, Codable, CaseIterable {
    case direct, ni
}

enum BridgeProfile: String, Codable, CaseIterable {
    case full, assignableFX, minimal, probe

    var isFullController: Bool { self == .full || self == .assignableFX }

    var title: String {
        switch self {
        case .full: return "Djay 5 — Full controller + LED feedback"
        case .assignableFX:
            let version = Bundle.main.object(forInfoDictionaryKey: "S4BridgeReleaseVersion") as? String
            return version.map { "Traktor Kontrol S4 MK3 Bridge \($0)" } ?? "Traktor Kontrol S4 MK3 Bridge"
        case .minimal: return "Minimal MIDI (Play, Cue, faders)"
        case .probe: return "HID probe (no MIDI)"
        }
    }
}

struct RunPreferences: Codable, Equatable {
    var mode: BridgeMode = .direct
    var profile: BridgeProfile = .assignableFX
    var limitDuration = false
    var durationSeconds = 3600
    var rawReports = false
    var logLevel = "info"
    var oscLoopFeedback = false
    var oscLoopRefresh = false
    var oscLoopPort = 19100
    var fxRetargetTakeover = false

    var usesAssignableFX: Bool { effectiveProfile == .assignableFX }
    var checksDjayMapping: Bool { effectiveProfile.isFullController }
    var mappingName: String { usesAssignableFX ? "Djay 6 Assignable FX" : "S4 MK3 Bridge" }
    var mappingEndpoint: String {
        usesAssignableFX ? "Traktor Kontrol S4 MK3 Bridge (djay 6)" : "S4 MK3 MIDI Full"
    }
    var mappingFlags: [String] { usesAssignableFX ? ["--djay6-assignable"] : [] }
    var availableProfiles: [BridgeProfile] {
        BridgeProfile.allCases.filter { mode == .direct || $0.isFullController }
    }
    var effectiveProfile: BridgeProfile {
        mode == .ni && !profile.isFullController ? .full : profile
    }

    private func assignableArguments(fxConfigURL: URL?) -> [String] {
        guard usesAssignableFX else { return [] }
        var arguments = mappingFlags
        if fxRetargetTakeover { arguments += ["--djay6-fx-retarget", "takeover"] }
        if oscLoopFeedback {
            arguments += ["--djay6-osc-port", String(oscLoopPort)]
            if oscLoopRefresh { arguments.append("--djay6-osc-loop-refresh") }
        }
        if let fxConfigURL { arguments += ["--djay6-fx-config", fxConfigURL.path] }
        return arguments
    }

    private enum CodingKeys: String, CodingKey {
        case mode, profile, limitDuration, durationSeconds, rawReports, logLevel
        case oscLoopFeedback, oscLoopPort, oscLoopRefresh, fxRetargetTakeover
    }

    init() {}

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        mode = try container.decodeIfPresent(BridgeMode.self, forKey: .mode) ?? .direct
        profile = try container.decode(BridgeProfile.self, forKey: .profile)
        limitDuration = try container.decode(Bool.self, forKey: .limitDuration)
        durationSeconds = try container.decode(Int.self, forKey: .durationSeconds)
        rawReports = try container.decode(Bool.self, forKey: .rawReports)
        logLevel = try container.decode(String.self, forKey: .logLevel)
        oscLoopFeedback = try container.decodeIfPresent(Bool.self, forKey: .oscLoopFeedback) ?? false
        oscLoopRefresh = try container.decodeIfPresent(Bool.self, forKey: .oscLoopRefresh) ?? false
        oscLoopPort = try container.decodeIfPresent(Int.self, forKey: .oscLoopPort) ?? 19100
        fxRetargetTakeover = try container.decodeIfPresent(Bool.self, forKey: .fxRetargetTakeover) ?? false
    }

    func validate() throws {
        guard (1...604800).contains(durationSeconds) else {
            throw AppError.invalid("Run duration must be between 1 second and 7 days.")
        }
        guard ["warn", "info", "debug"].contains(logLevel) else {
            throw AppError.invalid("Choose a supported log level.")
        }
        guard (1...65535).contains(oscLoopPort) else {
            throw AppError.invalid("Choose an OSC port between 1 and 65535.")
        }
    }

    func arguments(ledURL: URL, jogURL: URL, tensionURL: URL, screens: Bool = true,
                   niTensionURL: URL? = nil, fxConfigURL: URL? = nil) -> [String] {
        if mode == .ni {
            var args = ["--midi", "full", "--ni-decks", "--managed-stdin",
                        "--led-config", ledURL.path, "--jog-config", jogURL.path]
            if let niTensionURL { args += ["--ni-tension-config", niTensionURL.path] }
            args += assignableArguments(fxConfigURL: fxConfigURL)
            args += ["--until-stopped"]
            if rawReports { args.append("--raw") }
            return args
        }
        var arguments: [String] = []
        if profile != .probe { arguments += ["--midi", profile.isFullController ? "full" : profile.rawValue] }
        if profile.isFullController {
            arguments += assignableArguments(fxConfigURL: fxConfigURL)
            arguments += ["--screen-control-stdin"]
            if screens { arguments += ["--screens"] }
            arguments += ["--led-config", ledURL.path, "--jog-config", jogURL.path, "--tension-config", tensionURL.path]
        }
        arguments += limitDuration ? ["--seconds", String(durationSeconds)] : ["--until-stopped"]
        if rawReports { arguments.append("--raw") }
        return arguments
    }
}

struct LedPreferences: Codable, Equatable {
    static let colors = [
        "red", "carrot", "orange", "honey", "yellow", "lime", "green", "aqua",
        "cyan", "sky", "blue", "purple", "fuchsia", "magenta", "azalea", "salmon", "white"
    ]

    var deckColors: [String]
    var stemColors: [String]
    var djayPadColors: [String]
    var djayWhite: String
    var hotcueColors: String
    var fixedHotcueColors: [String]
    var activeBrightness: Int
    var inactiveBrightness: Int
    var inactiveDisplay: String
    var paletteActiveIntensity: Int
    var paletteInactiveIntensity: Int
    var stemMuteBright: Bool
    var muteColor: String
    var quantizeMixed: String
    var tempoCenterTolerance: Double?
    var loopEnabled: Bool
    var loopColor: String
    var trackEndEnabled: Bool
    var trackEndColors: [String]
    var chasePeriodMs: Int
    var meterBrightness: Int
    var meterGamma: Double
    var meterStaleMs: Int

    static func decode(_ data: Data, defaults: Data) throws -> LedPreferences {
        guard let base = try JSONSerialization.jsonObject(with: defaults) as? [String: Any],
              let overrides = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw AppError.invalid("LED preferences must be a JSON object.")
        }
        let unknown = Set(overrides.keys).subtracting(base.keys)
        guard unknown.isEmpty else {
            throw AppError.invalid("Unknown LED settings: \(unknown.sorted().joined(separator: ", ")).")
        }
        let merged = base.merging(overrides) { _, override in override }
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        let value = try decoder.decode(LedPreferences.self, from: JSONSerialization.data(withJSONObject: merged))
        try value.validate()
        return value
    }

    func encoded() throws -> Data {
        try validate()
        let encoder = JSONEncoder()
        encoder.keyEncodingStrategy = .convertToSnakeCase
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        return try encoder.encode(self)
    }

    func validate() throws {
        for (values, count, label) in [
            (deckColors, 4, "Deck colors"), (stemColors, 4, "Stem colors"),
            (djayPadColors, 8, "Djay pad colors"), (fixedHotcueColors, 8, "Fixed hotcue colors"),
            (trackEndColors, 3, "Track-end colors")
        ] {
            guard values.count == count, values.allSatisfy(Self.colors.contains) else {
                throw AppError.invalid("\(label) requires \(count) supported colors.")
            }
        }
        guard [djayWhite, muteColor, loopColor].allSatisfy(Self.colors.contains) else {
            throw AppError.invalid("Choose supported white, mute, and loop colors.")
        }
        guard ["djay", "fixed_slots"].contains(hotcueColors),
              ["dim", "dark"].contains(inactiveDisplay),
              ["dim", "dark"].contains(quantizeMixed) else {
            throw AppError.invalid("Unknown LED presentation mode.")
        }
        guard (1...127).contains(activeBrightness), (0...127).contains(inactiveBrightness),
              (0...3).contains(paletteActiveIntensity), (0...3).contains(paletteInactiveIntensity) else {
            throw AppError.invalid("Lamp brightness is 1–127 active / 0–127 inactive; palette intensity is 0–3.")
        }
        if let tolerance = tempoCenterTolerance {
            guard tolerance.isFinite, tolerance > 0, tolerance <= 0.1 else {
                throw AppError.invalid("Tempo-center tolerance must be greater than 0 and at most 0.1.")
            }
        }
        guard (250...10000).contains(chasePeriodMs), [0, 125, 127].contains(meterBrightness),
              meterGamma.isFinite, (0.1...5).contains(meterGamma),
              (100...5000).contains(meterStaleMs) else {
            throw AppError.invalid("Chase: 250–10000 ms. Meter brightness: 0/125/127, curve: 0.1–5, freshness: 100–5000 ms.")
        }
    }
}

enum ScratchDirection: String, Codable, CaseIterable, Identifiable {
    case normal
    case reversed

    var id: String { rawValue }
}

struct JogPreferences: Codable, Equatable {
    var scratchSpeed = 2.7
    var scratchReaction = 150
    var scratchDirection: ScratchDirection = .normal
    var pitchBendSpeed = 2.7
    var pitchBendReaction = 17
    var backspinEnabled = true
    var backspinAcceleration = 150000.0
    var backspinSpeedIncrease = 5.2
    var backspinAssistEnabled = true
    var backspinAssistStrength = 100
    var vinylEnabledAtStartup = true
    var ttVinylEnabledAtStartup = false
    var ttPitchBendFloorPercent = 1
    var ttPitchBendGain = 5.0
    var ttBrakeGain: Double?
    var ttNudgeGain: Double? = 3.0
    var ttBrakeCurveExponent = 1.0
    var ttNudgeCurveExponent = 1.6
    var platterTargetRpm = 33
    var platterMaxForce = 20000
    var platterBaseForce = 7000
    var platterForcePerRpm = 110
    var platterKp = 4000
    var platterKi = 3000
    var platterForceRisePerSecond = 200000
    var platterStartupForceRisePerSecond = 0
    var platterStartupMs = 200
    var platterOverspeedLimitRpm = 0

    var effectiveTTBrakeGain: Double {
        ttBrakeGain ?? (2.0 * ttPitchBendGain)
    }

    var effectiveTTNudgeGain: Double {
        ttNudgeGain ?? ttPitchBendGain
    }

    private static let optionalGainKeys: Set<String> = ["tt_brake_gain", "tt_nudge_gain"]

    private static let integerFields: [(key: String, label: String, range: ClosedRange<Int>)] = [
        ("scratch_reaction", "Scratch reaction", 0...150),
        ("pitch_bend_reaction", "Pitch bend reaction", 0...150),
        ("backspin_assist_strength", "Backspin assist strength", 0...100),
        ("tt_pitch_bend_floor_percent", "TT pitch-bend floor", 1...95),
        ("platter_target_rpm", "Platter target RPM", 1...45),
        ("platter_max_force", "Platter maximum force", 1...25000),
        ("platter_base_force", "Platter base force", 0...25000),
        ("platter_force_per_rpm", "Platter force per RPM", 0...25000),
        ("platter_kp", "Platter proportional gain (Kp)", 0...25000),
        ("platter_ki", "Platter integral gain (Ki)", 0...25000),
        ("platter_force_rise_per_second", "Platter force rise rate", 0...1000000),
        ("platter_startup_force_rise_per_second", "Platter startup force rise rate", 0...1000000),
        ("platter_startup_ms", "Platter startup duration", 0...2000),
        ("platter_overspeed_limit_rpm", "Platter overspeed limit", 0...250)
    ]

    static func decode(_ data: Data, defaults: Data) throws -> JogPreferences {
        guard let defaultValues = try JSONSerialization.jsonObject(with: JogPreferences().encoded()) as? [String: Any],
              let base = try JSONSerialization.jsonObject(with: defaults) as? [String: Any],
              let overrides = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw AppError.invalid("Jog preferences must be a JSON object.")
        }
        let allowed = Set(defaultValues.keys).union(optionalGainKeys).union(["platter_position_sensitivity"])
        for object in [base, overrides] {
            let unknown = Set(object.keys).subtracting(allowed)
            guard unknown.isEmpty else {
                throw AppError.invalid("Unknown jog settings: \(unknown.sorted().joined(separator: ", ")).")
            }
            for (key, label, range) in integerFields {
                if let raw = object[key] {
                    guard let number = raw as? NSNumber,
                          CFGetTypeID(number) != CFBooleanGetTypeID(),
                          !["f", "d"].contains(String(cString: number.objCType)) else {
                        throw AppError.invalid("\(label) must be an integer from \(range.lowerBound) to \(range.upperBound).")
                    }
                }
            }
        }
        var merged = defaultValues.merging(base) { _, baseValue in baseValue }
        if overrides["tt_pitch_bend_gain"] != nil {
            for key in Self.optionalGainKeys where overrides[key] == nil {
                merged.removeValue(forKey: key)
            }
        }
        merged.merge(overrides) { _, override in override }
        merged.removeValue(forKey: "platter_position_sensitivity")
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        let value = try decoder.decode(JogPreferences.self, from: JSONSerialization.data(withJSONObject: merged))
        try value.validate()
        return value
    }

    func encoded() throws -> Data {
        try validate()
        let encoder = JSONEncoder()
        encoder.keyEncodingStrategy = .convertToSnakeCase
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        return try encoder.encode(self)
    }

    func validate() throws {
        for speed in [scratchSpeed, pitchBendSpeed] {
            guard speed.isFinite, speed > 0 else {
                throw AppError.invalid("Jog speeds must be finite and greater than 0.")
            }
        }
        guard (0...150).contains(scratchReaction), (0...150).contains(pitchBendReaction) else {
            throw AppError.invalid("Jog reactions must be integers from 0 to 150.")
        }
        guard backspinAcceleration.isFinite, backspinAcceleration > 0 else {
            throw AppError.invalid("Backspin acceleration must be finite and greater than 0.")
        }
        guard backspinSpeedIncrease.isFinite, backspinSpeedIncrease >= 0,
              (scratchSpeed + backspinSpeedIncrease).isFinite else {
            throw AppError.invalid("Backspin speed increase must be finite and at least 0.")
        }
        guard (0...100).contains(backspinAssistStrength) else {
            throw AppError.invalid("Backspin assist strength must be an integer from 0 to 100.")
        }
        guard (1...95).contains(ttPitchBendFloorPercent) else {
            throw AppError.invalid("TT pitch-bend floor must be an integer from 1 to 95.")
        }
        guard ttPitchBendGain.isFinite, (0.1...10).contains(ttPitchBendGain) else {
            throw AppError.invalid("TT pitch-bend gain must be between 0.1 and 10.")
        }
        if let ttBrakeGain {
            guard ttBrakeGain.isFinite, (0.1...20).contains(ttBrakeGain) else {
                throw AppError.invalid("TT braking strength must be between 0.1 and 20.")
            }
        }
        if let ttNudgeGain {
            guard ttNudgeGain.isFinite, (0.1...10).contains(ttNudgeGain) else {
                throw AppError.invalid("TT nudge strength must be between 0.1 and 10.")
            }
        }
        for (exponent, label) in [
            (ttBrakeCurveExponent, "TT braking curve shape"),
            (ttNudgeCurveExponent, "TT nudge curve shape")
        ] {
            guard exponent.isFinite, (0.25...4.0).contains(exponent) else {
                throw AppError.invalid("\(label) must be between 0.25 and 4.")
            }
        }
        guard (1...45).contains(platterTargetRpm) else {
            throw AppError.invalid("Platter target RPM must be an integer from 1 to 45.")
        }
        guard (1...25000).contains(platterMaxForce) else {
            throw AppError.invalid("Platter maximum force must be an integer from 1 to 25000.")
        }
        for (value, label) in [
            (platterBaseForce, "Platter base force"),
            (platterForcePerRpm, "Platter force per RPM"),
            (platterKp, "Platter proportional gain (Kp)"),
            (platterKi, "Platter integral gain (Ki)")
        ] {
            guard (0...25000).contains(value) else {
                throw AppError.invalid("\(label) must be an integer from 0 to 25000.")
            }
        }
        for (value, label) in [
            (platterForceRisePerSecond, "Platter force rise rate"),
            (platterStartupForceRisePerSecond, "Platter startup force rise rate")
        ] {
            guard (0...1000000).contains(value) else {
                throw AppError.invalid("\(label) must be an integer from 0 to 1000000.")
            }
        }
        guard (0...2000).contains(platterStartupMs) else {
            throw AppError.invalid("Platter startup duration must be an integer from 0 to 2000.")
        }
        guard (0...250).contains(platterOverspeedLimitRpm) else {
            throw AppError.invalid("Platter overspeed limit must be an integer from 0 to 250.")
        }
    }

    mutating func restoreMotorized(from defaults: JogPreferences) {
        vinylEnabledAtStartup = defaults.vinylEnabledAtStartup
        ttVinylEnabledAtStartup = defaults.ttVinylEnabledAtStartup
        ttPitchBendFloorPercent = defaults.ttPitchBendFloorPercent
        ttPitchBendGain = defaults.ttPitchBendGain
        ttBrakeGain = defaults.ttBrakeGain
        ttNudgeGain = defaults.ttNudgeGain
        ttBrakeCurveExponent = defaults.ttBrakeCurveExponent
        ttNudgeCurveExponent = defaults.ttNudgeCurveExponent
        platterTargetRpm = defaults.platterTargetRpm
        platterMaxForce = defaults.platterMaxForce
        platterBaseForce = defaults.platterBaseForce
        platterForcePerRpm = defaults.platterForcePerRpm
        platterKp = defaults.platterKp
        platterKi = defaults.platterKi
        platterForceRisePerSecond = defaults.platterForceRisePerSecond
        platterStartupForceRisePerSecond = defaults.platterStartupForceRisePerSecond
        platterStartupMs = defaults.platterStartupMs
        platterOverspeedLimitRpm = defaults.platterOverspeedLimitRpm
    }
}

struct TensionPreferences: Codable, Equatable {
    var tension = -77

    static func decode(_ data: Data, defaults: Data) throws -> TensionPreferences {
        guard let base = try JSONSerialization.jsonObject(with: defaults) as? [String: Any],
              let overrides = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw AppError.invalid("Hardware tension preferences must be a JSON object.")
        }
        for object in [base, overrides] {
            let unknown = Set(object.keys).subtracting(["tension"])
            guard unknown.isEmpty else {
                throw AppError.invalid("Unknown hardware tension settings: \(unknown.sorted().joined(separator: ", ")).")
            }
            if let raw = object["tension"] {
                // JSONDecoder accepts integral floating-point tokens such as 1.0.
                // Reject them before re-encoding to match the runtime's integer schema.
                guard let number = raw as? NSNumber,
                      CFGetTypeID(number) != CFBooleanGetTypeID(),
                      !["f", "d"].contains(String(cString: number.objCType)) else {
                    throw AppError.invalid("Hardware tension must be an integer from -100 to 100.")
                }
            }
        }
        let merged = base.merging(overrides) { _, override in override }
        let value = try JSONDecoder().decode(TensionPreferences.self, from: JSONSerialization.data(withJSONObject: merged))
        try value.validate()
        return value
    }

    func encoded() throws -> Data {
        try validate()
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        return try encoder.encode(self)
    }

    func validate() throws {
        guard (-100...100).contains(tension) else {
            throw AppError.invalid("Hardware tension must be an integer from -100 to 100.")
        }
    }
}

enum BridgeState: String {
    case stopped = "Stopped"
    case starting = "Starting"
    case running = "Running"
    case stopping = "Stopping"
    case checking = "Checking controller"
    case recovering = "Restarting bridge"
    case failed = "Failed"
}

struct NIManagedStatus: Decodable {
    struct Readiness: Decodable {
        let hid: Bool
        let midiInput: Bool?
        let midiOutput: Bool?
        let controllerInitialized: Bool
        enum CodingKeys: String, CodingKey {
            case hid, midiInput = "midi_input", midiOutput = "midi_output"
            case controllerInitialized = "controller_initialized"
        }
    }
    struct Failure: Decodable { let stage: String; let message: String }
    let version: Int
    let state: String
    let profile: String
    let backend: String
    let readiness: Readiness
    let error: Failure?

    var isReady: Bool {
        version == 1 && state == "ready" && profile == "full" && backend == "core-midi"
            && readiness.hid && readiness.midiInput == true && readiness.midiOutput == true
            && readiness.controllerInitialized
    }
}

struct NIJogPreferences: Codable {
    var value: Int = 107
    func validate() throws {
        guard (0...255).contains(value) else {
            throw AppError.invalid("NI jog tension must be between 0 and 255.")
        }
    }
}

final class OutputBuffer: @unchecked Sendable {
    private let lock = NSLock()
    private var bytes = Data()
    private var scheduled = false

    func append(_ line: String) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        bytes.append(contentsOf: line.utf8)
        bytes.append(10)
        if bytes.count > 60000 { bytes.removeFirst(bytes.count - 60000) }
        let shouldSchedule = !scheduled
        scheduled = true
        return shouldSchedule
    }

    func drain() -> String {
        lock.lock()
        defer { lock.unlock() }
        let text = String(decoding: bytes, as: UTF8.self)
        bytes.removeAll(keepingCapacity: true)
        scheduled = false
        return text
    }
}

@MainActor
final class BridgeLog: ObservableObject {
    struct Update {
        let removedUTF16Count: Int
        let appendedText: String
    }

    @Published private(set) var text = ""
    let updates = PassthroughSubject<Update, Never>()

    func append(_ value: String) {
        let previous = text
        let addition = value + "\n"
        let combined = previous + addition
        let excess = max(0, combined.count - 60000)
        let removed = String(previous.prefix(excess))
        let skippedInput = max(0, excess - previous.count)
        text = String(combined.suffix(60000))
        updates.send(Update(
            removedUTF16Count: removed.utf16.count,
            appendedText: String(addition.dropFirst(skippedInput))
        ))
    }
}

@MainActor
final class LivePlatterDiagnostics: ObservableObject {
    @Published var state = PlatterDiagnosticsState() {
        didSet { display.accept(state) }
    }
    let display = PlatterDiagnosticsDisplay()
}

@MainActor
final class BridgeController: ObservableObject {
    @Published var run = RunPreferences() {
        didSet {
            if oldValue.checksDjayMapping != run.checksDjayMapping
                || oldValue.mappingEndpoint != run.mappingEndpoint {
                refreshMappingStatus()
            }
        }
    }
    @Published private(set) var mappingStatus: DjayMappingStatus = .checking
    private var mappingCheck: Task<Void, Never>?
    private let mappingDirectory: URL
    @Published var leds: LedPreferences
    @Published var jog: JogPreferences
    @Published var tension: TensionPreferences
    @Published private(set) var niJog = NIJogPreferences()
    @Published private(set) var state: BridgeState = .stopped
    let livePlatter = LivePlatterDiagnostics()
    let logOutput = BridgeLog()
    var platterDiagnostics: PlatterDiagnosticsState { livePlatter.state }
    var log: String { logOutput.text }
    @Published private(set) var motorDiagnosticURL: URL?
    @Published private(set) var isCapturingMotorDiagnostic = false
    @Published private(set) var message = ""
    @Published private(set) var errorMessage = ""
    @Published private(set) var runLogWarning: String?
    private(set) var failedRunLogURL: URL?
    private(set) var bridgeFailureTitle: String?
    private(set) var automaticRestarts = 0
    private(set) var sessionHadFailure = false
    static let restartLimit = 3
    var restartCountLabel: String { "Auto restarts: \(automaticRestarts)/\(Self.restartLimit)" }
    @Published private(set) var requiresReset = false
    @Published private(set) var isExporting = false

    let resourceURL: URL
    let supportURL: URL
    let defaults: Data
    let jogDefaults: Data
    let tensionDefaults: Data
    let screens: ScreenSupport
    private var screenObservation: AnyCancellable?
    private var screenInput: FileHandle?
    private var launchID: UUID?
    private var motorConfigReceipt: (launchID: UUID, json: String)?
    private var invalidSavedTension = false
    private var process: Process?
    private var motorDiagnosticFileHandle: FileHandle?
    private var activeLogLevel: String?
    private var activeProfile: BridgeProfile?
    private var activeMode: BridgeMode?
    private var activeRunLog: BridgeRunLog?
    private var activeReachedRunning = false
    private var enableTrialScreensWhenReady = false
    private var activeAllowsTimedExit = false
    private var activeManagedFailure = false
    private var niAgentUnavailableAtStartup = false
    private(set) var controllerMissing = false
    private nonisolated static let controllerMissingDetail =
        "no S4 MK3 found; connect USB and the S4 power adapter, then run the probe again"
    private nonisolated static let controllerMissingError = "Error: \(controllerMissingDetail)"
    private var activeSettings: RunPreferences?
    private var recoveryTask: Task<Void, Never>?
    private var stopDeadline: DispatchWorkItem?
    private var isDiagnostic = false
    private var stopRequested = false
    private var restartRequested = false
    private var quitRequested = false
    var replyToQuit: (Bool) -> Void = { NSApp.reply(toApplicationShouldTerminate: $0) }
    var screenConsent: () -> ScreenConsent = ScreenPrompts.confirmStop
    var confirmDriverRestore: () async -> Bool = { ScreenPrompts.confirmStopBridge() }

    var isBusy: Bool { process != nil || screens.busy || recoveryTask != nil }
    var hasChildProcess: Bool { process != nil }
    var canStop: Bool { recoveryTask != nil || (process != nil && state != .stopping && !screens.busy) }
    var canStartMotorDiagnosticCapture: Bool {
        if process == nil { return run.profile == .full && run.logLevel == "debug" }
        return !isDiagnostic && activeProfile == .full && activeLogLevel == "debug"
    }
    var ledURL: URL { supportURL.appendingPathComponent("led-config.json") }
    var jogURL: URL { supportURL.appendingPathComponent("jog-config.json") }
    var tensionURL: URL { supportURL.appendingPathComponent("tension-config.json") }
    var niTensionURL: URL { supportURL.appendingPathComponent("ni-tension-config.json") }
    var runURL: URL { supportURL.appendingPathComponent("run-settings.json") }
    var fxConfigURL: URL { supportURL.appendingPathComponent("djay6-fx-assignments.json") }
    var motorDiagnosticDirectoryURL: URL {
        supportURL.appendingPathComponent("diagnostics", isDirectory: true)
    }
    var bridgeLogsURL: URL { supportURL.appendingPathComponent("bridge-logs", isDirectory: true) }
    var executableURL: URL { resourceURL.appendingPathComponent("s4mk3-hid-midi-bridge") }
    var commandPreview: String {
        ([executableURL.path] + run.arguments(ledURL: ledURL, jogURL: jogURL, tensionURL: tensionURL, screens: screens.preferences.enabled, niTensionURL: niTensionURL, fxConfigURL: fxConfigURL))
            .map { "'" + $0.replacingOccurrences(of: "'", with: "'\\''") + "'" }
            .joined(separator: " ")
    }

    private static let motorDiagnosticEvents = [
        "MOTOR_JOG_BEND",
        "MOTOR_JOG_POSITION",
        "MOTOR_SCRATCH_HANDOFF",
        "MOTOR_REGULATOR",
        "MOTOR_TT_SELECTION",
        "MOTOR_PLAYBACK_GATE",
        "MOTOR_TT_STATE",
        "S4_PLATTER_STATUS"
    ]

    init(resourceURL: URL, supportURL: URL, agent: NIHardwareAgentControlling? = nil,
         mappingDirectory: URL = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Music/djay/MIDI Mappings", isDirectory: true)) throws {
        self.resourceURL = resourceURL
        self.supportURL = supportURL
        self.mappingDirectory = mappingDirectory
        screens = ScreenSupport(supportURL: supportURL, agent: agent ?? NIHardwareAgent())
        defaults = try Data(contentsOf: resourceURL.appendingPathComponent("default-led-config.json"))
        leds = try LedPreferences.decode(defaults, defaults: defaults)
        jogDefaults = try Data(contentsOf: resourceURL.appendingPathComponent("default-jog-config.json"))
        jog = try JogPreferences.decode(jogDefaults, defaults: jogDefaults)
        tensionDefaults = try Data(contentsOf: resourceURL.appendingPathComponent("default-tension-config.json"))
        tension = try TensionPreferences.decode(tensionDefaults, defaults: tensionDefaults)
        do {
            if FileManager.default.fileExists(atPath: runURL.path) {
                run = try JSONDecoder().decode(RunPreferences.self, from: Data(contentsOf: runURL))
                try run.validate()
            }
            if FileManager.default.fileExists(atPath: ledURL.path) {
                leds = try LedPreferences.decode(Data(contentsOf: ledURL), defaults: defaults)
            }
            if FileManager.default.fileExists(atPath: jogURL.path) {
                jog = try JogPreferences.decode(Data(contentsOf: jogURL), defaults: jogDefaults)
            }
            if FileManager.default.fileExists(atPath: niTensionURL.path) {
                niJog = try JSONDecoder().decode(NIJogPreferences.self, from: Data(contentsOf: niTensionURL))
                try niJog.validate()
            }
        } catch {
            requiresReset = true
            errorMessage = "Saved preferences could not be loaded: \(error.localizedDescription). Import valid settings or reset preferences before saving."
        }
        do {
            if FileManager.default.fileExists(atPath: tensionURL.path) {
                tension = try TensionPreferences.decode(Data(contentsOf: tensionURL), defaults: tensionDefaults)
            }
        } catch {
            invalidSavedTension = true
            requiresReset = true
            errorMessage = "Saved hardware tension could not be loaded: \(error.localizedDescription). Reset preferences before saving."
        }
        if let error = screens.loadError {
            requiresReset = true
            errorMessage = "Saved screen preferences could not be loaded: \(error.localizedDescription). Reset preferences before saving."
        }
        screenObservation = screens.objectWillChange.sink { [weak self] in
            self?.objectWillChange.send()
        }
        refreshMappingStatus()
    }

    @discardableResult
    func refreshMappingStatus() -> Task<Void, Never>? {
        mappingCheck?.cancel()
        guard run.checksDjayMapping else {
            mappingStatus = .notApplicable
            mappingCheck = nil
            return nil
        }
        let directory = mappingDirectory
        let reference = resourceURL.appendingPathComponent("\(run.mappingName).djayMidiMapping")
        let endpoint = run.mappingEndpoint
        mappingStatus = .checking
        let task = Task { [weak self] in
            guard !Task.isCancelled else { return }
            let status = await Task.detached(priority: .utility) {
                DjayMappingInventory.check(directory: directory, reference: reference, endpoint: endpoint)
            }.value
            guard !Task.isCancelled else { return }
            self?.mappingStatus = status
        }
        mappingCheck = task
        return task
    }

    func waitForMappingStatus() async {
        await mappingCheck?.value
    }

    func appendLog(_ text: String) {
        logOutput.append(text)
        guard motorDiagnosticFileHandle != nil else { return }
        let capturedLines = text.split(whereSeparator: \.isNewline).filter { line in
            Self.motorDiagnosticEvents.contains { line.contains($0) }
        }
        guard !capturedLines.isEmpty else { return }
        writeMotorDiagnosticLines(capturedLines.map(String.init))
    }

    private func writeMotorDiagnosticLines(_ lines: [String]) {
        guard let handle = motorDiagnosticFileHandle, !lines.isEmpty else { return }
        do {
            let data = Data((lines.joined(separator: "\n") + "\n").utf8)
            try handle.write(contentsOf: data)
        } catch {
            motorDiagnosticFileHandle = nil
            isCapturingMotorDiagnostic = false
            try? handle.close()
            errorMessage = "Motor diagnostic file write failed: \(error.localizedDescription)"
        }
    }

    func acceptPlatterStatus(_ line: String, at now: Date = Date()) {
        guard let snapshot = PlatterStatusSnapshot.parseLine(line) else { return }
        livePlatter.state.accept(snapshot, at: now)
        writeMotorDiagnosticLines([line])
    }

    func startMotorDiagnosticCapture() {
        guard !isCapturingMotorDiagnostic else { return }
        guard canStartMotorDiagnosticCapture else {
            errorMessage = "Set Log detail to Debug and start or restart the bridge before capturing motor positions."
            return
        }
        let startedAt = ISO8601DateFormatter().string(from: Date())
        let safeTimestamp = startedAt.replacingOccurrences(of: ":", with: "-")
        let filename = "motor-diagnostic-\(safeTimestamp)-\(UUID().uuidString.prefix(8)).log"
        let url = motorDiagnosticDirectoryURL.appendingPathComponent(filename)
        let fileManager = FileManager.default
        var openedHandle: FileHandle?
        do {
            try fileManager.createDirectory(
                at: motorDiagnosticDirectoryURL,
                withIntermediateDirectories: true
            )
            guard fileManager.createFile(atPath: url.path, contents: nil) else {
                throw AppError.invalid("Could not create the motor diagnostic file.")
            }
            let handle = try FileHandle(forWritingTo: url)
            openedHandle = handle
            let launchReceipt: String
            if let launchID,
               let receipt = motorConfigReceipt,
               receipt.launchID == launchID {
                launchReceipt = "# S4_MOTOR_CONFIG launchID=\(launchID.uuidString) \(receipt.json)"
            } else if let launchID {
                launchReceipt = "# S4_MOTOR_CONFIG launchID=\(launchID.uuidString) pending"
            } else {
                launchReceipt = "# S4_MOTOR_CONFIG pending"
            }
            let header = """
            # S4 MK3 Bridge motor diagnostic
            # Started: \(startedAt)
            \(launchReceipt)
            # Captured events: \(Self.motorDiagnosticEvents.joined(separator: ", "))

            """
            try handle.write(contentsOf: Data(header.utf8))
            motorDiagnosticFileHandle = handle
            motorDiagnosticURL = url
            isCapturingMotorDiagnostic = true
            errorMessage = ""
            message = "Motor diagnostic capture started."
        } catch {
            try? openedHandle?.close()
            errorMessage = "Could not start motor diagnostic capture: \(error.localizedDescription)"
        }
    }

    func stopMotorDiagnosticCapture() {
        guard let handle = motorDiagnosticFileHandle else { return }
        motorDiagnosticFileHandle = nil
        isCapturingMotorDiagnostic = false
        do {
            let stoppedAt = ISO8601DateFormatter().string(from: Date())
            try handle.write(contentsOf: Data("# Stopped: \(stoppedAt)\n".utf8))
            try handle.synchronize()
            try handle.close()
            if let motorDiagnosticURL {
                message = "Motor diagnostic saved to \(motorDiagnosticURL.path)"
            }
            errorMessage = ""
        } catch {
            try? handle.close()
            errorMessage = "Could not finish motor diagnostic capture: \(error.localizedDescription)"
        }
    }

    func revealMotorDiagnostic() {
        guard let motorDiagnosticURL else { return }
        NSWorkspace.shared.activateFileViewerSelecting([motorDiagnosticURL])
    }

    func report(_ error: Error) {
        errorMessage = error.localizedDescription
        appendLog("APP_ERROR: \(error.localizedDescription)")
        recordRunEvent("APP_ERROR \(String(reflecting: error))")
    }

    private func recordRunEvent(_ event: String) {
        do { try activeRunLog?.record(event) }
        catch { reportRunLogError(error) }
    }

    private func reportRunLogError(_ error: Error) {
        runLogWarning = "Bridge logs could not be fully saved: \(error.localizedDescription)"
        appendLog("LOG_ERROR: \(String(reflecting: error))")
    }

    var savedFailureDirectory: URL? {
        guard let failedRunLogURL, FileManager.default.fileExists(atPath: failedRunLogURL.path) else { return nil }
        return failedRunLogURL
    }

    func revealBridgeLogs(_ directory: URL) {
        if !NSWorkspace.shared.open(directory) {
            report(AppError.invalid("Finder couldn’t open the bridge logs folder."))
        }
    }

    func setNIJogTension(_ value: Int) {
        guard (0...255).contains(value) else { return }
        do {
            let updated = NIJogPreferences(value: value)
            try FileManager.default.createDirectory(at: supportURL, withIntermediateDirectories: true)
            try JSONEncoder().encode(updated).write(to: niTensionURL, options: .atomic)
            niJog = updated
            if activeMode == .ni && state == .running {
                guard let input = screenInput else { throw AppError.invalid("The bridge control connection is closed.") }
                try input.write(contentsOf: Data("ni_jog_tension \(value)\n".utf8))
                message = "NI jog tension queued for both wheels."
            }
        } catch { report(error) }
    }

    private func acceptManagedStatus(_ line: String) {
        guard line.hasPrefix("S4_BRIDGE_STATUS "),
              let data = line.dropFirst("S4_BRIDGE_STATUS ".count).data(using: .utf8),
              let status = try? JSONDecoder().decode(NIManagedStatus.self, from: data),
              status.version == 1 else { return }
        if status.state == "failed", status.error?.message == Self.controllerMissingDetail {
            controllerMissing = true
        }
        guard status.profile == "full", status.backend == "core-midi" else { return }
        if activeMode == .direct && activeSettings?.usesAssignableFX == true {
            if status.isReady && state == .starting {
                activeReachedRunning = true
                state = .running
                if enableTrialScreensWhenReady {
                    enableTrialScreensWhenReady = false
                    do {
                        try screens.request(.on)
                    } catch {
                        screens.fail(error)
                        report(error)
                    }
                }
            }
            return
        }
        guard activeMode == .ni else { return }
        if status.isReady && state == .starting {
            activeReachedRunning = true
            state = .running
            // Include edits made after launch but before the service acquired the device.
            setNIJogTension(niJog.value)
        } else if status.state == "failed" {
            activeManagedFailure = true
            if let failure = status.error {
                recordRunEvent("MANAGED_FAILURE stage=\(failure.stage) detail=\(String(reflecting: failure.message))")
                if !activeReachedRunning && failure.message.contains("NI message port unavailable") {
                    niAgentUnavailableAtStartup = true
                }
            }
            if state != .stopping {
                sessionHadFailure = true
                bridgeFailureTitle = "Bridge error"
                errorMessage = "The bridge reported an error. Waiting for it to exit."
                state = .failed
            }
        }
    }

    func save() throws {
        guard !requiresReset else {
            throw AppError.invalid("Reset the invalid saved preferences before saving.")
        }
        try run.validate()
        let ledData = try leds.encoded()
        let jogData = try jog.encoded()
        let tensionData = try tension.encoded()
        try niJog.validate()
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        let runData = try encoder.encode(run)
        try screens.save()
        try FileManager.default.createDirectory(at: supportURL, withIntermediateDirectories: true)
        try ledData.write(to: ledURL, options: .atomic)
        try jogData.write(to: jogURL, options: .atomic)
        try tensionData.write(to: tensionURL, options: .atomic)
        try encoder.encode(niJog).write(to: niTensionURL, options: .atomic)
        try runData.write(to: runURL, options: .atomic)
        errorMessage = ""
    }

    func apply() {
        guard !screens.busy, recoveryTask == nil else { return }
        do {
            try save()
            message = "Preferences saved."
            if isBusy && !isDiagnostic { stop(restart: true) }
        } catch { report(error) }
    }

    func start() {
        guard !isBusy else { return }
        refreshMappingStatus()
        automaticRestarts = 0
        sessionHadFailure = false
        controllerMissing = false
        bridgeFailureTitle = nil
        do {
            try save()
        } catch {
            state = .failed
            report(error)
            return
        }
        startBridge(settings: run)
    }

    private func startBridge(settings: RunPreferences, recovering: Bool = false) {
        if settings.mode == .ni {
            state = .starting
            launch(arguments: settings.arguments(
                ledURL: ledURL, jogURL: jogURL, tensionURL: tensionURL,
                niTensionURL: niTensionURL, fxConfigURL: fxConfigURL
            ), settings: settings, recovering: recovering)
            if !hasChildProcess { finishFailedStart(settings: settings, recovering: recovering) }
            return
        }
        screens.beginOperation()
        state = .starting
        Task { @MainActor in
            defer { finishScreenOperation() }
            do {
                let enabled = try await screens.prepare(full: settings.profile.isFullController,
                                                        recovering: recovering, consent: screenConsent)
                guard let enabled, !quitRequested else {
                    try await screens.restoreOwnedDriver()
                    state = .stopped
                    return
                }
                enableTrialScreensWhenReady = enabled && settings.usesAssignableFX
                let startWithScreens = enabled && !settings.usesAssignableFX
                screens.bridgeStarted(screens: startWithScreens, full: settings.profile.isFullController)
                launch(arguments: settings.arguments(
                    ledURL: ledURL, jogURL: jogURL, tensionURL: tensionURL,
                    screens: startWithScreens, fxConfigURL: fxConfigURL
                ), settings: settings, recovering: recovering)
                if !hasChildProcess {
                    await screens.bridgeExited(restarting: recovering && canRetry)
                    finishFailedStart(settings: settings, recovering: recovering)
                }
            } catch {
                await screens.bridgeExited(restarting: recovering && canRetry)
                report(error)
                finishFailedStart(settings: settings, recovering: recovering)
            }
        }
    }

    func checkController() {
        guard !isBusy else { return }
        launch(arguments: ["--list"], settings: nil)
        if !hasChildProcess { state = .failed }
    }

    private func launch(arguments: [String], settings: RunPreferences?, recovering: Bool = false) {
        let diagnostic = settings == nil
        let preferences = settings ?? run
        let child = Process()
        let pipe = Pipe()
        let token = UUID()
        runLogWarning = nil
        bridgeFailureTitle = nil
        isDiagnostic = diagnostic
        activeSettings = settings
        activeReachedRunning = false
        activeAllowsTimedExit = settings?.mode == .direct && preferences.limitDuration
        activeManagedFailure = false
        niAgentUnavailableAtStartup = false
        controllerMissing = false
        let version = Bundle.main.object(forInfoDictionaryKey: "S4BridgeReleaseVersion") as? String ?? "unknown"
        let build = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "unknown"
        let mode = settings?.mode.rawValue ?? "controller-check"
        let details = "app=\(version) build=\(build) os=\(ProcessInfo.processInfo.operatingSystemVersionString)"
            + " mode=\(mode) autoRestart=\(recovering ? automaticRestarts : 0)"
            + " RUST_LOG=\(preferences.logLevel) argv=\(String(reflecting: [executableURL.path] + arguments))"
        do {
            let log = try BridgeRunLog(root: bridgeLogsURL, id: token, launchDetails: details)
            activeRunLog = log
            try BridgeRunLog.prune(in: bridgeLogsURL, keeping: log.directory)
        } catch { reportRunLogError(error) }
        child.executableURL = executableURL
        child.arguments = arguments
        var environment = ProcessInfo.processInfo.environment
        environment["RUST_LOG"] = preferences.logLevel
        if environment["RUST_BACKTRACE"] == nil { environment["RUST_BACKTRACE"] = "1" }
        child.environment = environment
        let input: Pipe?
        do { input = try screenControlInput(for: child, settings: settings) }
        catch {
            failedLaunch(error)
            return
        }
        launchID = token
        motorConfigReceipt = nil
        writeMotorDiagnosticLines(["# S4_MOTOR_CONFIG launchID=\(token.uuidString) pending"])
        activeLogLevel = preferences.logLevel
        activeProfile = settings?.profile
        activeMode = settings?.mode
        child.standardOutput = pipe.fileHandleForWriting
        child.standardError = pipe.fileHandleForWriting
        stopRequested = false
        restartRequested = false
        errorMessage = ""
        message = ""
        livePlatter.state.reset()
        process = child
        state = diagnostic ? .checking : .starting
        let output = OutputBuffer()
        let reader = readOutput(pipe: pipe, output: output, token: token, log: activeRunLog)
        child.terminationHandler = { [weak self] completed in
            Task { @MainActor in
                await reader.value
                self?.flushProcessOutput(output, launchID: token)
                await self?.completed(completed)
            }
        }
        appendLog("LAUNCH: \(arguments.joined(separator: " "))")
        do {
            try child.run()
        } catch {
            child.terminationHandler = nil
            process = nil
            activeLogLevel = nil
            activeProfile = nil
            activeMode = nil
            closeScreenInput()
            closeParentHandle(input?.fileHandleForReading)
            closeParentHandle(pipe.fileHandleForWriting)
            failedLaunch(error)
            return
        }
        recordRunEvent("STARTED pid=\(child.processIdentifier)")
        closeParentHandle(input?.fileHandleForReading)
        closeParentHandle(pipe.fileHandleForWriting)
        if !diagnostic && activeMode != .ni && settings?.usesAssignableFX != true {
            activeReachedRunning = true
            state = .running
        }
    }

    private func closeParentHandle(_ handle: FileHandle?) {
        do { try handle?.close() }
        catch { report(error) }
    }

    private func failedLaunch(_ error: Error) {
        recordRunEvent("LAUNCH_ERROR \(String(reflecting: error))")
        appendLog("LAUNCH_ERROR: \(String(reflecting: error))")
        failedRunLogURL = activeRunLog?.directory
        activeRunLog = nil
        publishBridgeFailure(duringStartup: true, mode: activeSettings?.mode)
        activeSettings = nil
    }

    private var canRetry: Bool {
        automaticRestarts < Self.restartLimit && !quitRequested
    }

    private func finishFailedStart(settings: RunPreferences, recovering: Bool) {
        sessionHadFailure = true
        if recovering && canRetry {
            scheduleRecovery(settings: settings)
        } else {
            if recovering { showRestartLimit() }
            state = .failed
        }
    }

    private func scheduleRecovery(settings: RunPreferences) {
        precondition(recoveryTask == nil)
        errorMessage = ""
        bridgeFailureTitle = nil
        message = "The bridge stopped unexpectedly. Retrying automatically."
        recoveryTask = Task { @MainActor [weak self] in
            do {
                repeat { try await Task.sleep(nanoseconds: 1_000_000_000) }
                while self?.screens.busy == true
            } catch { return }
            guard let self, !Task.isCancelled, !self.quitRequested else { return }
            self.recoveryTask = nil
            self.automaticRestarts += 1
            self.startBridge(settings: settings, recovering: true)
        }
        state = .recovering
    }

    private func showRestartLimit() {
        guard automaticRestarts == Self.restartLimit else { return }
        bridgeFailureTitle = "Automatic restarts exhausted"
        errorMessage = "The bridge couldn’t stay running after \(Self.restartLimit) automatic restart attempts. Choose Start bridge to try again."
    }

    private func publishBridgeFailure(duringStartup: Bool, mode: BridgeMode?) {
        let title: String
        let action: String
        if isDiagnostic {
            title = "Controller check failed"
            action = "Choose Check controller to try again."
        } else if duringStartup {
            title = mode == .ni ? "NI Bridge couldn’t start" : "Bridge couldn’t start"
            action = "Choose Start bridge to try again."
        } else {
            title = "Bridge stopped unexpectedly"
            action = "Choose Start bridge to reconnect."
        }
        bridgeFailureTitle = title
        errorMessage = "\(title). \(action)"
    }

    private func flushProcessOutput(_ output: OutputBuffer, launchID token: UUID) {
        guard launchID == token else { return }
        let text = output.drain()
        if !text.isEmpty { appendLog(text) }
    }

    private func flush(_ output: OutputBuffer) {
        let text = output.drain()
        if !text.isEmpty { appendLog(text) }
    }

    private func acceptMotorConfigReceipt(_ line: Substring, launchID token: UUID) {
        guard launchID == token else { return }
        let prefix = "S4_MOTOR_CONFIG "
        let json = String(line.dropFirst(prefix.count))
        guard let data = json.data(using: .utf8),
              let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              object["jog"] is [String: Any] else { return }
        motorConfigReceipt = (token, json)
        writeMotorDiagnosticLines([
            "# S4_MOTOR_CONFIG launchID=\(token.uuidString) \(json)"
        ])
    }

    func stop(restart: Bool = false) {
        if let recoveryTask {
            guard !restart else { return }
            recoveryTask.cancel()
            self.recoveryTask = nil
            screens.beginOperation()
            state = .stopping
            Task { @MainActor in
                await screens.bridgeExited(restarting: false)
                message = "Automatic restart canceled."
                state = .stopped
                finishScreenOperation()
            }
            return
        }
        guard let child = process, state != .stopping else { return }
        restartRequested = restart
        stopRequested = true
        guard child.isRunning else { return }
        state = .stopping
        livePlatter.state.reset()
        recordRunEvent("STOP_REQUEST restart=\(restart)")
        if activeMode == .ni {
            do {
                guard let input = screenInput else { throw AppError.invalid("The bridge control connection is closed.") }
                try input.write(contentsOf: Data("S4_BRIDGE_CONTROL 1 STOP\n".utf8))
            } catch {
                report(error)
                closeScreenInput()
            }
            let deadline = DispatchWorkItem { [weak self, weak child] in
                guard let self, let child, self.process === child, child.isRunning else { return }
                self.restartRequested = false
                self.state = .failed
                self.report(AppError.invalid("The bridge did not exit after its stop request; it is still running."))
                if self.quitRequested {
                    self.quitRequested = false
                    self.replyToQuit(false)
                }
            }
            stopDeadline = deadline
            DispatchQueue.main.asyncAfter(deadline: .now() + 10, execute: deadline)
            return
        }
        if kill(child.processIdentifier, SIGINT) != 0 {
            restartRequested = false
            report(AppError.invalid("Could not send the bridge its stop signal: \(String(cString: strerror(errno)))."))
            state = .failed
            if quitRequested {
                quitRequested = false
                replyToQuit(false)
            }
        }
    }

    private func screenControlInput(for child: Process, settings: RunPreferences?) throws -> Pipe? {
        let input = settings?.mode == .ni || settings?.profile.isFullController == true ? Pipe() : nil
        if let input {
            guard fcntl(input.fileHandleForWriting.fileDescriptor, F_SETNOSIGPIPE, 1) != -1 else {
                throw AppError.invalid("Could not configure the screen control pipe.")
            }
            child.standardInput = input.fileHandleForReading
            screenInput = input.fileHandleForWriting
            if settings?.mode == .direct { screens.sendCommand = { [weak self] generation, command in
                guard let writer = self?.screenInput else {
                    throw AppError.invalid("The bridge's screen control connection is closed.")
                }
                try writer.write(contentsOf: Data("S4_SCREEN_CONTROL \(generation) \(command.rawValue)\n".utf8))
            } }
        } else {
            child.standardInput = FileHandle.nullDevice
        }
        return input
    }

    private func readOutput(pipe: Pipe, output: OutputBuffer, token: UUID, log: BridgeRunLog?) -> Task<Void, Never> {
        let deliver: @Sendable () -> Void = { [weak self] in
            DispatchQueue.main.async { self?.flushProcessOutput(output, launchID: token) }
        }
        let screenStatus: @Sendable (String) -> Void = { [weak self] line in
            DispatchQueue.main.async {
                guard let self, self.launchID == token else { return }
                self.screens.acceptStatus(line)
            }
        }
        let platterStatus: @Sendable (String) -> Void = { [weak self] line in
            DispatchQueue.main.async {
                guard let self, self.launchID == token else { return }
                self.acceptPlatterStatus(line)
            }
        }
        let motorConfigReceipt: @Sendable (String) -> Void = { [weak self] line in
            DispatchQueue.main.async {
                guard let self, self.launchID == token else { return }
                self.acceptMotorConfigReceipt(line[...], launchID: token)
            }
        }
        return Task.detached { [weak self] in
            var diskOutput = log.map(BridgeRunLog.Output.init(run:))
            do {
                for try await line in pipe.fileHandleForReading.bytes.lines {
                    if line.hasPrefix(PlatterStatusSnapshot.prefix) {
                        platterStatus(line)
                        continue
                    }
                    do { try diskOutput?.append(line) }
                    catch {
                        diskOutput = nil
                        await self?.outputLogFailed(error, launchID: token)
                    }
                    if line.hasPrefix("S4_SCREEN_STATUS ") { screenStatus(line) }
                    if line.hasPrefix("S4_BRIDGE_STATUS ") || line == Self.controllerMissingError {
                        await self?.acceptProcessFailureOutput(line, launchID: token)
                    }
                    if line.hasPrefix("S4_MOTOR_CONFIG ") { motorConfigReceipt(line) }
                    if output.append(line) { deliver() }
                }
                try pipe.fileHandleForReading.close()
            } catch { await self?.outputReadFailed(error, launchID: token) }
        }
    }

    private func acceptProcessFailureOutput(_ line: String, launchID token: UUID) {
        guard launchID == token else { return }
        if line == Self.controllerMissingError {
            controllerMissing = true
        } else {
            acceptManagedStatus(line)
        }
    }

    private func outputLogFailed(_ error: Error, launchID token: UUID) {
        guard launchID == token else { return }
        reportRunLogError(error)
    }

    private func outputReadFailed(_ error: Error, launchID token: UUID) {
        guard launchID == token else { return }
        report(error)
    }

    private func closeScreenInput() {
        if let input = screenInput {
            do { try input.close() }
            catch { report(error) }
        }
        screenInput = nil
        launchID = nil
        motorConfigReceipt = nil
        screens.sendCommand = nil
        enableTrialScreensWhenReady = false
    }

    private func completed(_ child: Process) async {
        guard process === child else { return }
        let signalled = child.terminationReason == .uncaughtSignal
        let normalStop = !controllerMissing && !activeManagedFailure && state != .failed && (
            (!signalled && child.terminationStatus == 0 && (stopRequested || isDiagnostic || activeAllowsTimedExit)) ||
            (stopRequested && signalled && child.terminationStatus == SIGINT)
        )
        let restart = restartRequested && normalStop
        let wasDiagnostic = isDiagnostic
        let settings = activeSettings
        let retry = canRetry && !normalStop && !controllerMissing && !niAgentUnavailableAtStartup
            && !stopRequested && !screens.restoreAfterExit
            ? settings : nil
        if !normalStop && !wasDiagnostic { sessionHadFailure = true }
        recordRunEvent("EXIT pid=\(child.processIdentifier) reason=\(signalled ? "signal" : "exit")"
            + " status=\(child.terminationStatus) ready=\(activeReachedRunning)"
            + " stopRequested=\(stopRequested) expected=\(normalStop)")
        if controllerMissing {
            recordRunEvent("AUTO_RESTART_SKIPPED reason=controller_missing")
        } else if niAgentUnavailableAtStartup {
            recordRunEvent("AUTO_RESTART_SKIPPED reason=ni_agent_unavailable")
        } else if retry != nil {
            recordRunEvent("AUTO_RESTART_QUEUED attempt=\(automaticRestarts + 1) limit=\(Self.restartLimit)")
        }
        appendLog("EXIT: \(child.terminationStatus)")
        if !normalStop { failedRunLogURL = activeRunLog?.directory }
        stopDeadline?.cancel()
        stopDeadline = nil
        process = nil
        activeLogLevel = nil
        activeProfile = nil
        let wasNI = activeMode == .ni
        activeMode = nil
        activeSettings = nil
        livePlatter.state.reset()
        closeScreenInput()
        restartRequested = false
        screens.beginOperation()
        if (!wasDiagnostic && !wasNI) || screens.restoreAfterExit {
            await screens.bridgeExited(restarting: (restart || retry != nil) && !quitRequested && !screens.restoreAfterExit)
        }
        screens.endOperation()
        activeRunLog = nil
        if !normalStop {
            if let retry, !quitRequested {
                scheduleRecovery(settings: retry)
                return
            }
            if controllerMissing {
                bridgeFailureTitle = "No S4 MK3 found"
                errorMessage = Self.controllerMissingError
            } else if niAgentUnavailableAtStartup {
                bridgeFailureTitle = "NI Hardware Agent unavailable"
                errorMessage = "NI Bridge couldn’t reach NIHardwareAgent. Choose “Restart Native Instruments screen driver” from the S4 menu, then try Start bridge again."
            } else {
                publishBridgeFailure(duringStartup: !activeReachedRunning, mode: settings?.mode)
                if !wasDiagnostic && !stopRequested && !quitRequested { showRestartLimit() }
            }
        } else if wasDiagnostic {
            message = "Controller check complete. See Diagnostics for USB results."
        } else {
            message = "Bridge stopped."
        }
        state = normalStop ? .stopped : .failed
        if quitRequested {
            if !screens.busy {
                stopMotorDiagnosticCapture()
                replyToQuit(true)
            }
        } else if restart && !quitRequested {
            startBridge(settings: run)
        }
    }

    func prepareToQuit() -> NSApplication.TerminateReply {
        recoveryTask?.cancel()
        recoveryTask = nil
        guard isBusy || (screens.preferences.restorePending && screens.preferences.restoreNIOnStop) else {
            stopMotorDiagnosticCapture()
            return .terminateNow
        }
        quitRequested = true
        guard !screens.busy else { return .terminateLater }
        if process == nil && !screens.busy {
            screens.beginOperation()
            Task { @MainActor in
                await screens.bridgeExited(restarting: false)
                screens.endOperation()
                stopMotorDiagnosticCapture()
                replyToQuit(true)
            }
        } else if process != nil && state != .stopping { stop() }
        return quitRequested ? .terminateLater : .terminateCancel
    }

    func finishScreenOperation() {
        screens.endOperation()
        guard quitRequested && !screens.busy else { return }
        if process != nil {
            if state != .stopping { stop() }
        } else {
            screens.beginOperation()
            Task { @MainActor in
                await screens.bridgeExited(restarting: false)
                screens.endOperation()
                stopMotorDiagnosticCapture()
                replyToQuit(true)
            }
        }
    }

    func restoreMotorizedDefaults() {
        do {
            let defaults = try JogPreferences.decode(jogDefaults, defaults: jogDefaults)
            jog.restoreMotorized(from: defaults)
            message = "Motorized platter defaults restored. Save to apply."
        } catch { report(error) }
    }

    func resetPreferences() {
        do {
            leds = try LedPreferences.decode(defaults, defaults: defaults)
            jog = try JogPreferences.decode(jogDefaults, defaults: jogDefaults)
            tension = try TensionPreferences.decode(tensionDefaults, defaults: tensionDefaults)
            niJog = NIJogPreferences()
            run = RunPreferences()
            screens.reset()
            invalidSavedTension = false
            requiresReset = false
            errorMessage = ""
            message = "Defaults restored in the editor. Save to apply."
        } catch { report(error) }
    }

    func importLEDs() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.json]
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = false
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do {
            let imported = try LedPreferences.decode(Data(contentsOf: url), defaults: defaults)
            leds = imported
            if !invalidSavedTension {
                if requiresReset { run = RunPreferences() }
                requiresReset = false
                errorMessage = ""
            }
            message = "LED settings imported into the editor. Save to apply."
        } catch { report(error) }
    }

    func exportLEDs() {
        let panel = NSSavePanel()
        panel.allowedContentTypes = [.json]
        panel.nameFieldStringValue = "s4-led-config.json"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do {
            try leds.encoded().write(to: url, options: .atomic)
            message = "LED settings exported."
        } catch { report(error) }
    }

    func showPreferences() {
        do {
            try FileManager.default.createDirectory(at: supportURL, withIntermediateDirectories: true)
            guard NSWorkspace.shared.open(supportURL) else {
                throw AppError.invalid("Could not open the preferences folder in Finder.")
            }
        } catch { report(error) }
    }

    /// Generates a Djay mapping from the current jog settings and installs it
    /// at `destination`. The Rust generator refuses to overwrite, so output
    /// always goes to an owned fresh temporary path first; `destination` may
    /// already exist after the save-panel overwrite confirmation. Runs
    /// asynchronously without blocking the main actor, never touches the
    /// source bridge `process`, and cleans up its temporary directory.
    func exportMapping(to destination: URL, settings: RunPreferences? = nil,
                       preserveExisting: Bool = false) async throws {
        guard !isExporting else {
            throw AppError.invalid("Mapping export already in progress.")
        }
        isExporting = true
        defer { isExporting = false }
        let settings = settings ?? run
        let config = try jog.encoded()
        let temporary = FileManager.default.temporaryDirectory
            .appendingPathComponent("S4BridgeMapping-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: temporary, withIntermediateDirectories: true)
        defer {
            do { try FileManager.default.removeItem(at: temporary) }
            catch { report(error) }
        }
        let configURL = temporary.appendingPathComponent("jog-config.json")
        let outputURL = temporary.appendingPathComponent("\(settings.mappingName).djayMidiMapping")
        try config.write(to: configURL, options: .atomic)
        let status = try await runExportProcess(arguments: [
            "--generate-mapping", outputURL.path, "--jog-config", configURL.path
        ] + settings.mappingFlags)
        guard status == 0 else {
            throw AppError.invalid("Mapping export failed with status \(status). See Diagnostics for the error.")
        }
        guard FileManager.default.fileExists(atPath: outputURL.path) else {
            throw AppError.invalid("Mapping export produced no file. See Diagnostics for the error.")
        }
        try FileManager.default.createDirectory(at: destination.deletingLastPathComponent(), withIntermediateDirectories: true)
        let mapping = try Data(contentsOf: outputURL)
        if preserveExisting || settings.usesAssignableFX {
            try mapping.write(to: destination, options: .withoutOverwriting)
        } else {
            try mapping.write(to: destination, options: .atomic)
        }
        refreshMappingStatus()
    }

    private func runExportProcess(arguments: [String]) async throws -> Int32 {
        let child = Process()
        let pipe = Pipe()
        child.executableURL = executableURL
        child.arguments = arguments
        child.standardInput = FileHandle.nullDevice
        child.standardOutput = pipe.fileHandleForWriting
        child.standardError = pipe.fileHandleForWriting
        appendLog("EXPORT: \(arguments.joined(separator: " "))")
        let output = OutputBuffer()
        let deliver: @Sendable () -> Void = { [weak self] in
            DispatchQueue.main.async { self?.flush(output) }
        }
        let reportReadError: @Sendable (Error) -> Void = { [weak self] error in
            DispatchQueue.main.async { self?.report(error) }
        }
        return try await withCheckedThrowingContinuation { continuation in
            let reader = Task.detached {
                do {
                    for try await line in pipe.fileHandleForReading.bytes.lines {
                        if output.append(line) { deliver() }
                    }
                    try pipe.fileHandleForReading.close()
                } catch { reportReadError(error) }
            }
            child.terminationHandler = { [weak self] completed in
                Task { @MainActor in
                    await reader.value
                    self?.flush(output)
                    self?.appendLog("EXPORT_EXIT: \(completed.terminationStatus)")
                    continuation.resume(returning: completed.terminationStatus)
                }
            }
            do {
                try child.run()
                try pipe.fileHandleForWriting.close()
            } catch {
                child.terminationHandler = nil
                let launchError = error
                do { try pipe.fileHandleForWriting.close() }
                catch { report(error) }
                Task { @MainActor in
                    await reader.value
                    self.flush(output)
                    continuation.resume(throwing: launchError)
                }
            }
        }
    }

    func installMapping() {
        let settings = run
        let panel = NSSavePanel()
        panel.title = "Install Djay mapping"
        panel.prompt = "Install"
        let suggestedName = settings.usesAssignableFX ? settings.effectiveProfile.title : settings.mappingName
        panel.nameFieldStringValue = "\(suggestedName).djayMidiMapping"
        panel.canCreateDirectories = true
        panel.directoryURL = mappingDirectory
        guard panel.runModal() == .OK, let url = panel.url else { return }
        Task { @MainActor in
            do {
                try await exportMapping(to: url, settings: settings, preserveExisting: true)
                message = "Mapping saved. Import it and select it for \(settings.mappingEndpoint) in Djay."
                if !NSWorkspace.shared.open(url) {
                    throw AppError.invalid("Mapping saved, but macOS could not open it. Open \(url.path) in Djay.")
                }
            } catch { report(error) }
        }
    }
}

struct NumberRow: View {
    let title: String
    @Binding var value: Int
    let range: ClosedRange<Int>
    var step = 1
    var unit = ""

    var body: some View {
        HStack {
            Text(title)
            Spacer()
            TextField(title, value: $value, format: .number.grouping(.never))
                .frame(width: 80).multilineTextAlignment(.trailing)
            if !unit.isEmpty { Text(unit).foregroundColor(.secondary) }
            Stepper(title, value: $value, in: range, step: step).labelsHidden().fixedSize()
        }
    }
}

struct DecimalRow: View {
    let title: String
    @Binding var value: Double
    let range: ClosedRange<Double>
    var unit = ""

    var body: some View {
        HStack {
            Text(title)
            Spacer()
            TextField(title, value: $value, format: .number.precision(.fractionLength(1)).grouping(.never))
                .frame(width: 80).multilineTextAlignment(.trailing)
            if !unit.isEmpty { Text(unit).foregroundColor(.secondary) }
            Stepper(title, value: $value, in: range, step: 0.1).labelsHidden().fixedSize()
        }
    }
}

struct PalettePicker: View {
    let title: String
    @Binding var value: String

    var body: some View {
        Picker(title, selection: $value) {
            ForEach(LedPreferences.colors, id: \.self) { color in
                Text(color.capitalized).tag(color)
            }
        }
    }
}

struct ColorArrayEditor: View {
    let title: String
    let labels: [String]
    @Binding var values: [String]

    var body: some View {
        GroupBox(title) {
            VStack(spacing: 8) {
                ForEach(labels.indices, id: \.self) { index in
                    PalettePicker(title: labels[index], value: $values[index])
                }
            }.padding(8)
        }
    }
}

enum SettingsTab: Hashable {
    case bridge, screens, jog, leds, palette, diagnostics
}

@MainActor
final class SettingsWindowVisibility: ObservableObject {
    @Published private(set) var isVisible = false

    func update(for window: NSWindow) {
        let visible = window.isVisible && !window.isMiniaturized && window.occlusionState.contains(.visible)
        if isVisible != visible { isVisible = visible }
    }

    func suspend() {
        if isVisible { isVisible = false }
    }
}

struct BridgeSettingsView: View {
    @ObservedObject var controller: BridgeController
    @ObservedObject var visibility: SettingsWindowVisibility
    @State var selectedTab: SettingsTab = .bridge

    var body: some View {
        Group {
            if visibility.isVisible { settingsContent }
        }
        .frame(minWidth: 760, minHeight: 540)
    }

    private var settingsContent: some View {
        VStack(spacing: 12) {
            HStack(spacing: 12) {
                Image(systemName: "waveform").font(.title2)
                VStack(alignment: .leading, spacing: 4) {
                    Text("S4 MK3 Bridge").font(.title3.weight(.semibold))
                    Text(controller.state.rawValue).foregroundColor(.secondary)
                }
                Spacer()
                Text(controller.restartCountLabel)
                    .font(.callout.monospacedDigit())
                    .foregroundColor(.secondary)
                Button("Start bridge") { controller.start() }
                    .disabled(controller.isBusy || controller.requiresReset)
                Button("Stop") { controller.stop() }.disabled(!controller.canStop)
            }.padding(.horizontal, 20).padding(.top, 16)
            if !controller.errorMessage.isEmpty {
                Text(controller.errorMessage).foregroundColor(.red)
                    .lineLimit(3).help(controller.errorMessage)
                    .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 20)
            }
            TabView(selection: $selectedTab) {
                bridgeTab.tabItem { Label("Bridge", systemImage: "slider.horizontal.3") }.tag(SettingsTab.bridge)
                ScreenSettingsView(controller: controller)
                    .tabItem { Label("Screens", systemImage: "display.2") }.tag(SettingsTab.screens)
                jogTab.tabItem { Label("Jog", systemImage: "rotate.right") }.tag(SettingsTab.jog)
                ledTab.tabItem { Label("LEDs", systemImage: "lightbulb") }.tag(SettingsTab.leds)
                paletteTab.tabItem { Label("Palette", systemImage: "paintpalette") }.tag(SettingsTab.palette)
                Group {
                    if selectedTab == .diagnostics {
                        diagnosticsTab
                    } else {
                        Color.clear
                    }
                }.tabItem { Label("Diagnostics", systemImage: "terminal") }.tag(SettingsTab.diagnostics)
            }.padding(.horizontal, 16)
            HStack {
                Text(controller.message).font(.caption).foregroundColor(.secondary)
                    .lineLimit(2).frame(maxWidth: .infinity, alignment: .leading)
                Button("Reset preferences…") { confirmReset() }
                Button(controller.isBusy ? "Save and restart" : "Save preferences") { controller.apply() }
                    .disabled(controller.state == .stopping || controller.state == .checking
                        || controller.state == .recovering || controller.screens.busy)
                    .keyboardShortcut("s", modifiers: .command)
            }.padding(.horizontal, 20).padding(.bottom, 16)
        }
        .frame(minWidth: 760, minHeight: 540)
    }

    private func section<Content: View>(_ title: String, @ViewBuilder content: () -> Content) -> some View {
        GroupBox(title) { VStack(alignment: .leading, spacing: 12, content: content).padding(12) }
    }

    private var bridgeTab: some View {
        ScrollView {
            VStack(spacing: 20) {
                section("Bridge operation") {
                    Picker("Controller mode", selection: $controller.run.mode) {
                        Text("Direct HID").tag(BridgeMode.direct)
                        Text("NI Bridge").tag(BridgeMode.ni)
                    }.disabled(controller.isBusy)
                    if controller.run.mode == .ni {
                        Text("NI Bridge uses the Native Instruments service for both screens and jog wheels.")
                            .font(.caption).foregroundColor(.secondary)
                    }
                    Picker("Profile", selection: Binding(
                        get: { controller.run.effectiveProfile },
                        set: { controller.run.profile = $0 }
                    )) {
                        ForEach(controller.run.availableProfiles, id: \.self) { Text($0.title).tag($0) }
                    }.disabled(controller.isBusy || controller.isExporting)
                    if controller.run.usesAssignableFX {
                        Toggle("Apply FX knobs when changing target decks", isOn: $controller.run.fxRetargetTakeover)
                            .disabled(controller.isBusy)
                        Text("Off uses pickup. On applies the current knob positions immediately and can change a live effect’s sound.")
                            .font(.caption).foregroundColor(.secondary)
                        Text("The assignment menu uses the S4 screens. Confirmed assignments are saved for the next run.")
                            .font(.caption).foregroundColor(.secondary)
                        Toggle("Show inactive loop length via OSC", isOn: $controller.run.oscLoopFeedback)
                            .disabled(controller.isBusy)
                        if controller.run.oscLoopFeedback {
                            Toggle("Refresh loop lengths at startup (Experimental)", isOn: $controller.run.oscLoopRefresh)
                                .disabled(controller.isBusy)
                            Text("Briefly changes the loop length on paused decks. If feedback is lost, check the length before playing.")
                                .font(.caption).foregroundColor(.secondary)
                            NumberRow(title: "OSC port", value: $controller.run.oscLoopPort, range: 1...65535, unit: "")
                                .disabled(controller.isBusy)
                            Text("Set djay’s OSC destination to 127.0.0.1:\(controller.run.oscLoopPort). MIDI controls work without OSC.")
                                .font(.caption).foregroundColor(.secondary)
                        }
                    }
                    if controller.run.mode == .direct {
                        Toggle("Stop after a fixed duration", isOn: $controller.run.limitDuration)
                        if controller.run.limitDuration {
                            NumberRow(title: "Run duration", value: $controller.run.durationSeconds, range: 1...604800, unit: "seconds")
                        }
                        Text("Without a time limit, the bridge runs until you stop it or quit this app.")
                            .font(.caption).foregroundColor(.secondary)
                    }
                }
                section("Djay mapping") {
                    if let status = controller.mappingStatus.message {
                        Label(status, systemImage: controller.mappingStatus.warns
                              ? "exclamationmark.triangle" : "info.circle")
                            .fixedSize(horizontal: false, vertical: true)
                        Text("In Djay, select the mapping for \(controller.run.mappingEndpoint).")
                    }
                    HStack {
                        Button("Install Djay mapping…") { controller.installMapping() }.disabled(controller.isExporting)
                        Button("Check controller") { controller.checkController() }.disabled(controller.isBusy)
                    }
                    if controller.isExporting {
                        Text("Generating mapping from the current jog settings…").font(.caption).foregroundColor(.secondary)
                    }
                    Text("Start the bridge before opening Djay. If Djay shows only a blank S4 MK3 configuration, restart Djay while the bridge stays running.")
                        .font(.caption).foregroundColor(.secondary)
                }
                section("Files") {
                    Text(controller.supportURL.path).font(.system(.caption, design: .monospaced)).textSelection(.enabled)
                    Button("Show preferences in Finder") { controller.showPreferences() }
                }
            }.padding(20).frame(maxWidth: .infinity)
        }
    }

    private var jogTab: some View {
        JogSettingsView(controller: controller)
    }

    private func ledIntensitySlider(_ title: String, level: Binding<Int>) -> some View {
        HStack {
            Slider(value: Binding(
                get: { Double(level.wrappedValue) },
                set: { level.wrappedValue = Int($0.rounded()) }
            ), in: 0...3, step: 1) {
                Text(title)
            }
            Text("\(level.wrappedValue) / 3").monospacedDigit()
        }
    }

    private var ledTab: some View {
        ScrollView {
            VStack(spacing: 20) {
                if !controller.run.profile.isFullController {
                    Text("LED preferences apply to the full-controller profile. Minimal MIDI and HID probe keep their original light behavior.")
                        .foregroundColor(.secondary)
                }
                section("Brightness") {
                    ledIntensitySlider("Active brightness", level: $controller.leds.paletteActiveIntensity)
                    ledIntensitySlider("Idle backlight", level: $controller.leds.paletteInactiveIntensity)
                    Text("Applies to both white and color-coded lights. Level 0 is the dimmest lit level.")
                        .font(.caption).foregroundColor(.secondary)
                }
                section("Jog rings") {
                    NumberRow(title: "Chase revolution", value: $controller.leds.chasePeriodMs, range: 250...10000, unit: "ms")
                    Text("Decorative spinning while playing, not track-position or tempo tracking.")
                        .font(.caption).foregroundColor(.secondary)
                    Toggle("Flash the whole ring during loops", isOn: $controller.leds.loopEnabled)
                    PalettePicker(title: "Loop color", value: $controller.leds.loopColor)
                    Text("The controller sets the loop flash cadence.")
                        .font(.caption).foregroundColor(.secondary)
                    if controller.run.usesAssignableFX {
                        Toggle("Flash when a track is ending", isOn: $controller.leds.trackEndEnabled)
                        if controller.leds.trackEndEnabled {
                            ColorArrayEditor(title: "Track-end colors", labels: ["First", "Second", "Third"],
                                             values: $controller.leds.trackEndColors)
                        }
                        Text("Requires the updated Djay 6 mapping. The track-end warning takes priority over loop flashing.")
                            .font(.caption).foregroundColor(.secondary)
                    }
                }
                section("Channel meters") {
                    Picker("Meter brightness", selection: $controller.leds.meterBrightness) {
                        Text("Off").tag(0); Text("Dim").tag(125); Text("Bright").tag(127)
                    }
                    HStack {
                        Text("Level curve")
                        Slider(value: $controller.leds.meterGamma, in: 0.1...5, step: 0.1)
                        Text(controller.leds.meterGamma, format: .number.precision(.fractionLength(1))).frame(width: 35)
                    }
                    NumberRow(title: "Level freshness", value: $controller.leds.meterStaleMs, range: 100...5000, unit: "ms")
                    Text("Master meters remain hardware-driven.")
                        .font(.caption).foregroundColor(.secondary)
                }
                section("Tempo-center indicator") {
                    Toggle("Enable calibrated physical-center indicator", isOn: Binding(
                        get: { controller.leds.tempoCenterTolerance != nil },
                        set: { controller.leds.tempoCenterTolerance = $0 ? 0.01 : nil }
                    ))
                    if controller.leds.tempoCenterTolerance != nil {
                        HStack {
                            Text("Center tolerance")
                            Slider(value: Binding(
                                get: { controller.leds.tempoCenterTolerance ?? 0.01 },
                                set: { controller.leds.tempoCenterTolerance = $0 }
                            ), in: 0.001...0.1, step: 0.001)
                            Text(controller.leds.tempoCenterTolerance ?? 0, format: .number.precision(.fractionLength(3)))
                                .frame(width: 45)
                        }
                    }
                    Text("Leave disabled unless you have calibrated the fader detent. This is not a software pickup indicator.")
                        .font(.caption).foregroundColor(.secondary)
                }
                HStack {
                    Button("Import LED JSON…") { controller.importLEDs() }
                    Button("Export LED JSON…") { controller.exportLEDs() }
                    Spacer()
                }
            }.padding(20).frame(maxWidth: .infinity)
        }
    }

    private var paletteTab: some View {
        ScrollView {
            VStack(spacing: 20) {
                ColorArrayEditor(title: "Deck colors", labels: ["Deck A", "Deck B", "Deck C", "Deck D"], values: $controller.leds.deckColors)
                section("Hotcue presentation") {
                    Picker("Hotcue colors", selection: $controller.leds.hotcueColors) {
                        Text("Match Djay feedback").tag("djay"); Text("Fixed slot colors").tag("fixed_slots")
                    }
                    Text("Djay token colors can be calibrated here. Unknown cue tokens stay dark; the full palette has not yet been physically calibrated.")
                        .font(.caption).foregroundColor(.secondary)
                    PalettePicker(title: "Djay white token", value: $controller.leds.djayWhite)
                }
                ColorArrayEditor(title: "Djay color-token correspondence", labels: (1...8).map { "Token \($0)" }, values: $controller.leds.djayPadColors)
                ColorArrayEditor(title: "Optional fixed hotcue slots", labels: (1...8).map { "Pad \($0)" }, values: $controller.leds.fixedHotcueColors)
                ColorArrayEditor(title: "Stem colors", labels: (1...4).map { "Stem \($0)" }, values: $controller.leds.stemColors)
                section("Stem mute display") {
                    Toggle("Bright means muted", isOn: $controller.leds.stemMuteBright)
                    PalettePicker(title: "Engaged mute color", value: $controller.leds.muteColor)
                    Text("Mute indicates the mute switch, not effective audibility under another stem's solo state.")
                        .font(.caption).foregroundColor(.secondary)
                }
            }.padding(20).frame(maxWidth: .infinity)
        }
    }

    private var diagnosticsTab: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("App version: \(appVersion)")
                    .font(.caption).foregroundColor(.secondary)
                    .textSelection(.enabled)
                Spacer()
                Picker("Log detail", selection: $controller.run.logLevel) {
                    Text("Warnings").tag("warn"); Text("Normal").tag("info"); Text("Debug").tag("debug")
                }
                .disabled(controller.isCapturingMotorDiagnostic)
                .frame(maxWidth: 240)
                Toggle("Raw HID reports", isOn: $controller.run.rawReports)
            }
            LivePlatterDiagnosticsView(
                model: controller.livePlatter.display,
                bridgeRunning: controller.state == .running
            )
            HStack {
                Button(controller.isCapturingMotorDiagnostic ? "Stop motor diagnostic capture" : "Start motor diagnostic capture") {
                    if controller.isCapturingMotorDiagnostic {
                        controller.stopMotorDiagnosticCapture()
                    } else {
                        controller.startMotorDiagnosticCapture()
                    }
                }
                .disabled(!controller.isCapturingMotorDiagnostic && !controller.canStartMotorDiagnosticCapture)
                if controller.motorDiagnosticURL != nil {
                    Button("Show file") { controller.revealMotorDiagnostic() }
                }
                Spacer()
                Button("Show bridge logs in Finder") { controller.revealBridgeLogs(controller.bridgeLogsURL) }
                    .disabled(!FileManager.default.fileExists(atPath: controller.bridgeLogsURL.path))
                Button("Copy log") {
                    NSPasteboard.general.clearContents()
                    NSPasteboard.general.setString(controller.log, forType: .string)
                }
            }
            Text("Bridge run logs are saved automatically. This view shows the last 60,000 characters. For a detailed motor trace, use the Full profile, select Debug, and start capture before the test.")
                .font(.caption).foregroundColor(.secondary)
            if let warning = controller.runLogWarning {
                Text(warning).font(.caption).foregroundColor(.red).textSelection(.enabled)
            }
            if let motorDiagnosticURL = controller.motorDiagnosticURL {
                Text(motorDiagnosticURL.path)
                    .font(.system(.caption, design: .monospaced))
                    .textSelection(.enabled)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Text(controller.commandPreview).font(.system(.caption, design: .monospaced))
                .textSelection(.enabled).fixedSize(horizontal: false, vertical: true)
            BridgeLogView(model: controller.logOutput)
        }.padding(16)
    }

    private var appVersion: String {
        let version = Bundle.main.object(forInfoDictionaryKey: "S4BridgeReleaseVersion") as? String ?? "Unknown"
        let build = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "Unknown"
        return "\(version) (build \(build))"
    }

    private func confirmReset() {
        let alert = NSAlert()
        alert.messageText = "Reset bridge preferences?"
        alert.informativeText = "This restores the editor to bundled defaults. Save and apply to replace the saved preferences."
        alert.addButton(withTitle: "Reset")
        alert.addButton(withTitle: "Cancel")
        if alert.runModal() == .alertFirstButtonReturn { controller.resetPreferences() }
    }
}

struct LivePlatterDiagnosticsView: View {
    @ObservedObject var model: PlatterDiagnosticsDisplay
    let bridgeRunning: Bool

    var body: some View {
        PlatterDiagnosticsGroupView(presentation: model.presentation)
            .onAppear { model.setPresentationActive(true, bridgeRunning: bridgeRunning) }
            .onChange(of: bridgeRunning) { model.setPresentationActive(true, bridgeRunning: $0) }
            .onDisappear { model.setPresentationActive(false, bridgeRunning: bridgeRunning) }
    }
}

struct BridgeLogView: View {
    let model: BridgeLog

    var body: some View {
        IncrementalBridgeLogView(model: model)
            .background(Color(NSColor.textBackgroundColor))
            .overlay(RoundedRectangle(cornerRadius: 4).stroke(Color.secondary.opacity(0.25)))
    }
}

private struct IncrementalBridgeLogView: NSViewRepresentable {
    let model: BridgeLog

    func makeCoordinator() -> Coordinator {
        Coordinator()
    }

    func makeNSView(context: Context) -> NSScrollView {
        let scrollView = NSScrollView()
        scrollView.hasVerticalScroller = true
        scrollView.hasHorizontalScroller = true
        scrollView.drawsBackground = true
        scrollView.backgroundColor = NSColor.textBackgroundColor

        let textView = NSTextView(frame: scrollView.contentView.bounds)
        let font = NSFont.monospacedSystemFont(ofSize: NSFont.smallSystemFontSize, weight: .regular)
        textView.font = font
        textView.textColor = model.text.isEmpty ? .secondaryLabelColor : .labelColor
        textView.isEditable = false
        textView.isSelectable = true
        textView.isRichText = false
        textView.drawsBackground = false
        textView.textContainerInset = NSSize(width: 12, height: 12)
        textView.minSize = NSSize(width: 0, height: 0)
        textView.maxSize = NSSize(
            width: CGFloat.greatestFiniteMagnitude,
            height: CGFloat.greatestFiniteMagnitude
        )
        textView.isVerticallyResizable = true
        textView.isHorizontallyResizable = true
        textView.autoresizingMask = [.width]
        textView.textContainer?.containerSize = NSSize(
            width: CGFloat.greatestFiniteMagnitude,
            height: CGFloat.greatestFiniteMagnitude
        )
        textView.textContainer?.widthTracksTextView = false

        let placeholder = "No bridge output yet."
        let initialText = model.text.isEmpty ? placeholder : model.text
        let initialColor = model.text.isEmpty ? NSColor.secondaryLabelColor : NSColor.labelColor
        textView.textStorage?.setAttributedString(NSAttributedString(
            string: initialText,
            attributes: [.font: font, .foregroundColor: initialColor]
        ))
        scrollView.documentView = textView

        let coordinator = context.coordinator
        coordinator.textView = textView
        coordinator.isShowingPlaceholder = model.text.isEmpty
        coordinator.subscription = model.updates.sink { [weak coordinator] update in
            coordinator?.apply(update)
        }
        return scrollView
    }

    func updateNSView(_ nsView: NSScrollView, context: Context) {}

    @MainActor
    final class Coordinator {
        weak var textView: NSTextView?
        var isShowingPlaceholder = false
        var subscription: AnyCancellable?

        func apply(_ update: BridgeLog.Update) {
            guard let textView, let storage = textView.textStorage else { return }
            storage.beginEditing()
            if isShowingPlaceholder {
                storage.setAttributedString(NSAttributedString(string: ""))
                isShowingPlaceholder = false
            }
            let removedCount = min(update.removedUTF16Count, storage.length)
            if removedCount > 0 {
                storage.deleteCharacters(in: NSRange(location: 0, length: removedCount))
            }
            if !update.appendedText.isEmpty {
                let font = textView.font ?? NSFont.monospacedSystemFont(
                    ofSize: NSFont.smallSystemFontSize,
                    weight: .regular
                )
                storage.append(NSAttributedString(
                    string: update.appendedText,
                    attributes: [.font: font, .foregroundColor: NSColor.labelColor]
                ))
            }
            storage.endEditing()
        }
    }
}

@MainActor
func bridgeStatusImage(for state: BridgeState, screenAttention: Bool = false,
                       sessionHadFailure: Bool = false) -> NSImage? {
    let image = NSImage(systemSymbolName: "waveform", accessibilityDescription: "S4 MK3 Bridge")
    if sessionHadFailure || state == .running {
        return image?.withSymbolConfiguration(NSImage.SymbolConfiguration(
            paletteColors: [sessionHadFailure ? .systemYellow : (screenAttention ? .systemRed : .systemGreen)]
        ))
    }
    image?.isTemplate = true
    return image
}

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate, NSMenuDelegate, NSWindowDelegate {
    private var controller: BridgeController?
    private var statusItem: NSStatusItem?
    private var settingsWindow: NSWindow?
    private let settingsVisibility = SettingsWindowVisibility()
    private var observation: AnyCancellable?
    private var screenObservation: AnyCancellable?

    init(controller: BridgeController? = nil) {
        self.controller = controller
        super.init()
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        do {
            guard let resources = Bundle.main.resourceURL else {
                throw AppError.invalid("The app bundle has no Resources directory.")
            }
            let support = try FileManager.default.url(for: .applicationSupportDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
                .appendingPathComponent(
                    Bundle.main.object(forInfoDictionaryKey: "S4BridgeSupportFolder") as? String ?? "S4 MK3 Bridge",
                    isDirectory: true
                )
            let model = try BridgeController(resourceURL: resources, supportURL: support)
            controller = model
            let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
            statusItem = item
            item.button?.title = " S4"
            observation = model.$state.sink { [weak self] state in self?.updateMenu(state) }
            screenObservation = model.screens.objectWillChange.sink { [weak self, weak model] in
                DispatchQueue.main.async {
                    guard let model else { return }
                    self?.updateMenu(model.state)
                }
            }
            showSettings()
        } catch {
            let alert = NSAlert(error: error)
            alert.runModal()
            NSApp.terminate(nil)
        }
    }

    private func updateMenu(_ state: BridgeState) {
        statusItem?.menu = bridgeStatusMenu(controller: controller, state: state, target: self)
        let hadFailure = controller?.sessionHadFailure == true
        statusItem?.button?.image = bridgeStatusImage(for: state,
            screenAttention: controller?.run.mode != .ni && controller?.screens.needsAttention == true,
            sessionHadFailure: hadFailure)
        let status = "S4 MK3 Bridge, \(state.rawValue), \(controller?.screens.state.rawValue ?? "")"
        let recovery = hadFailure ? ", session had an error, \(controller?.restartCountLabel ?? "")" : ""
        statusItem?.button?.setAccessibilityLabel(status + recovery)
    }

    @objc func start() { controller?.start() }
    @objc func toggleScreens() {
        guard let controller else { return }
        controller.setScreensEnabled(!controller.screens.preferences.enabled)
    }
    @objc func enableScreens() { controller?.enableScreensByStoppingDriver() }
    @objc func restoreDriver() { controller?.restartNIDriver() }
    func menuWillOpen(_ menu: NSMenu) {
        guard let controller else { return }
        if controller.run.mode == .direct { controller.screens.refreshDriverStatus() }
        let refreshed = bridgeStatusMenu(controller: controller, state: controller.state, target: self)
        menu.removeAllItems()
        for item in refreshed.items {
            refreshed.removeItem(item)
            menu.addItem(item)
        }
    }
    @objc func stop() { controller?.stop() }
    @objc func checkController() { controller?.checkController() }
    @objc func showBridgeLogs() {
        guard let controller else { return }
        controller.revealBridgeLogs(controller.bridgeLogsURL)
    }
    @objc func showFailedRunLog() {
        guard let controller, let directory = controller.savedFailureDirectory else { return }
        controller.revealBridgeLogs(directory)
    }
    @objc func quit() { NSApp.terminate(nil) }
    @objc func installMapping() {
        NSApp.activate(ignoringOtherApps: true)
        controller?.installMapping()
    }

    @objc func showSettings() {
        guard let controller else { return }
        controller.refreshMappingStatus()
        if settingsWindow == nil {
            let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 760, height: 680),
                                  styleMask: [.titled, .closable, .miniaturizable, .resizable],
                                  backing: .buffered, defer: false)
            window.title = "S4 MK3 Bridge"
            window.contentMinSize = NSSize(width: 760, height: 540)
            window.contentView = NSHostingView(rootView: BridgeSettingsView(
                controller: controller, visibility: settingsVisibility
            ))
            window.isReleasedWhenClosed = false
            window.delegate = self
            window.center()
            settingsWindow = window
        }
        NSApp.activate(ignoringOtherApps: true)
        settingsWindow?.makeKeyAndOrderFront(nil)
        if let settingsWindow { settingsVisibility.update(for: settingsWindow) }
    }

    func applicationDidBecomeActive(_ notification: Notification) {
        controller?.refreshMappingStatus()
    }

    func windowDidChangeOcclusionState(_ notification: Notification) {
        if let settingsWindow { settingsVisibility.update(for: settingsWindow) }
    }

    func windowDidMiniaturize(_ notification: Notification) {
        settingsVisibility.suspend()
    }

    func windowDidDeminiaturize(_ notification: Notification) {
        if let settingsWindow { settingsVisibility.update(for: settingsWindow) }
    }

    func windowWillClose(_ notification: Notification) {
        settingsVisibility.suspend()
    }

    func applicationDidHide(_ notification: Notification) {
        settingsVisibility.suspend()
    }

    func applicationDidUnhide(_ notification: Notification) {
        if let settingsWindow { settingsVisibility.update(for: settingsWindow) }
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        controller?.prepareToQuit() ?? .terminateNow
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }
}

#if !APP_TESTS
@main
struct S4BridgeApp {
    @MainActor static func main() {
        let application = NSApplication.shared
        let delegate = AppDelegate()
        application.setActivationPolicy(.accessory)
        application.delegate = delegate
        withExtendedLifetime(delegate) { application.run() }
    }
}
#endif
