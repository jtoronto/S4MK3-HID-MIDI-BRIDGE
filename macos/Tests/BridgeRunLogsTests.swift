import AppKit
import Combine
import XCTest
@testable import S4Bridge

@MainActor
final class BridgeRunLogsTests: XCTestCase {
    func testNIFailureKeepsChildOutputAndRecoveryAvailableAfterRestart() async throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        let target = AppDelegate(controller: model)
        model.run.mode = .ni
        try installScript("""
        printf '%s\\n' '\(readyStatus)'
        while IFS= read -r line; do
          case "$line" in
            'ni_jog_tension 255')
              printf '%s\\n' 'S4_BRIDGE_STATUS {"version":1,"state":"failed","profile":"full","backend":"core-midi","readiness":{"hid":true,"midi_input":true,"midi_output":true,"controller_initialized":true},"error":{"stage":"runtime","message":"NI session lost: detail from transport"}}'
              printf 'final stderr without newline' >&2
              exit 17;;
          esac
        done
        """, in: model)
        await observe(model, state: .running) { model.start() }
        await observe(model, state: .recovering, childExited: true) { model.setNIJogTension(255) }

        let failed = try XCTUnwrap(model.savedFailureDirectory)
        let output = try text("bridge.log", in: failed)
        let session = try text("session.log", in: failed)
        XCTAssertTrue(output.contains(readyStatus))
        XCTAssertTrue(output.contains("final stderr without newline"))
        XCTAssertTrue(session.contains("NI session lost: detail from transport"))
        XCTAssertTrue(session.contains("mode=ni"))
        XCTAssertTrue(session.contains("reason=exit status=17 ready=true stopRequested=false expected=false"))
        XCTAssertTrue(model.sessionHadFailure)
        XCTAssertEqual(model.automaticRestarts, 0)
        let menu = bridgeStatusMenu(controller: model, state: model.state, target: target)
        XCTAssertTrue(menu.items.contains { $0.action == #selector(AppDelegate.start) && !$0.isEnabled })
        XCTAssertTrue(menu.items.contains { $0.action == #selector(AppDelegate.stop) && $0.isEnabled })
        XCTAssertTrue(menu.items.contains { $0.action == #selector(AppDelegate.showFailedRunLog) && $0.isEnabled })

        try installScript(healthyNIChild, in: model)
        await observe(model, state: .running) {}
        XCTAssertTrue(model.errorMessage.isEmpty)
        XCTAssertEqual(model.automaticRestarts, 1)
        XCTAssertTrue(model.sessionHadFailure)
        let recovered = bridgeStatusMenu(controller: model, state: model.state, target: target)
        XCTAssertTrue(recovered.items.contains { $0.title.contains("1/3") })
        await observe(model, state: .stopped, childExited: true) { model.stop() }
        XCTAssertEqual(model.automaticRestarts, 1)

        let reopened = try BridgeController(resourceURL: model.resourceURL, supportURL: model.supportURL,
                                            agent: TestNIHardwareAgent())
        let runs = try FileManager.default.contentsOfDirectory(at: reopened.bridgeLogsURL, includingPropertiesForKeys: nil)
        XCTAssertEqual(runs.count, 2)
        XCTAssertEqual(model.savedFailureDirectory, failed)
        XCTAssertEqual(try text("bridge.log", in: failed), output)
        XCTAssertEqual(try text("session.log", in: failed), session)
        let restarted = try XCTUnwrap(runs.first { $0.lastPathComponent != failed.lastPathComponent })
        let restartedSession = try text("session.log", in: restarted)
        XCTAssertTrue(restartedSession.contains("stopRequested=true expected=true"), restartedSession)
    }

    func testUnexpectedCleanExitAndSignalBothQueueRecoveryThatStopCanCancel() async throws {
        for (command, evidence) in [("exit 0", "reason=exit status=0"),
                                    ("kill -TERM $$", "reason=signal status=15")] {
            let model = try makeScreenController(self, agent: TestNIHardwareAgent())
            model.run.mode = .ni
            try installScript("printf '%s\\n' '\(readyStatus)'\n\(command)", in: model)
            await observe(model, state: .recovering, childExited: true) { model.start() }
            let failed = try XCTUnwrap(model.savedFailureDirectory)
            XCTAssertTrue(try text("session.log", in: failed).contains(evidence))
            await observe(model, state: .stopped) { model.stop() }
            XCTAssertEqual(model.automaticRestarts, 0)
            XCTAssertFalse(model.isBusy)
        }
    }

    func testMissingControllerStopsWithoutRetryAndShowsReconnectInstructions() async throws {
        let detail = "no S4 MK3 found; connect USB and the S4 power adapter, then run the probe again"
        let status = """
        S4_BRIDGE_STATUS {"version":1,"state":"failed","profile":"full","backend":"core-midi","readiness":{"hid":false,"midi_input":false,"midi_output":false,"controller_initialized":false},"error":{"stage":"runtime","message":"\(detail)"}}
        """
        for (mode, output) in [(BridgeMode.direct, "Error: \(detail)"), (.ni, status)] {
            let model = try makeScreenController(self, agent: TestNIHardwareAgent())
            model.run.mode = mode
            try installScript("printf '%s' '\(output)' >&2\nexit 1", in: model)
            var queuedRecovery = false
            let states = model.$state.sink { if $0 == .recovering { queuedRecovery = true } }
            await observe(model, state: .failed, childExited: true) { model.start() }

            XCTAssertFalse(queuedRecovery)
            XCTAssertFalse(model.isBusy)
            XCTAssertEqual(model.automaticRestarts, 0)
            XCTAssertTrue(model.sessionHadFailure)
            XCTAssertEqual(model.errorMessage, "Error: \(detail)")
            let target = AppDelegate(controller: model)
            let menu = bridgeStatusMenu(controller: model, state: model.state, target: target)
            XCTAssertTrue(menu.items.contains { $0.title.contains("S4 power adapter") })
            XCTAssertTrue(menu.items.contains { $0.action == #selector(AppDelegate.start) && $0.isEnabled })
            let failed = try XCTUnwrap(model.savedFailureDirectory)
            XCTAssertTrue(try text("bridge.log", in: failed).contains(output))
            XCTAssertTrue(try text("session.log", in: failed).contains("AUTO_RESTART_SKIPPED reason=controller_missing"))
            withExtendedLifetime(states) {}
        }
    }

    func testMissingControllerDuringRecoveryCancelsRemainingAttempts() async throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        model.run.mode = .ni
        try installScript("exit 17", in: model)
        await observe(model, state: .recovering, childExited: true) { model.start() }
        try installScript("""
        printf '%s\\n' 'Error: no S4 MK3 found; connect USB and the S4 power adapter, then run the probe again' >&2
        exit 1
        """, in: model)
        await observe(model, state: .failed, childExited: true) {}
        XCTAssertEqual(model.automaticRestarts, 1)
        XCTAssertFalse(model.isBusy)
        XCTAssertTrue(model.errorMessage.contains("connect USB and the S4 power adapter"))

        try installScript(healthyNIChild, in: model)
        await observe(model, state: .running) { model.start() }
        XCTAssertTrue(model.errorMessage.isEmpty)
        XCTAssertEqual(model.automaticRestarts, 0)
        await observe(model, state: .stopped, childExited: true) { model.stop() }
    }

    func testThreeAttemptsExhaustTheSessionAndManualStartClearsWarning() async throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        model.run.mode = .ni
        try installScript("exit 17", in: model)
        await observe(model, state: .failed, childExited: true) { model.start() }
        let sessions = try FileManager.default.contentsOfDirectory(at: model.bridgeLogsURL,
                                                                    includingPropertiesForKeys: nil)
            .map { try text("session.log", in: $0) }
        XCTAssertEqual(sessions.count, 4)
        for index in 0...3 {
            XCTAssertEqual(sessions.filter { $0.contains("autoRestart=\(index) ") }.count, 1)
        }
        XCTAssertEqual(model.automaticRestarts, 3)
        XCTAssertTrue(model.sessionHadFailure)
        XCTAssertFalse(model.isBusy)
        XCTAssertTrue(model.errorMessage.contains("Start bridge"))
        XCTAssertTrue(model.errorMessage.contains("3 automatic restart attempts"))

        try installScript(healthyNIChild, in: model)
        await observe(model, state: .running) { model.start() }
        XCTAssertFalse(model.sessionHadFailure)
        XCTAssertEqual(model.automaticRestarts, 0)
        await observe(model, state: .stopped) { model.stop() }
    }

    func testDirectRecoveryDoesNotPromptOrTakeOverAnExternalNIDriver() async throws {
        let agent = TestNIHardwareAgent()
        let model = try makeScreenController(self, agent: agent)
        try installScript("exit 17", in: model)
        model.screenConsent = {
            XCTFail("An unattended restart must not prompt for the NI driver")
            return .cancel
        }
        await observe(model, state: .recovering, childExited: true) { model.start() }
        agent.running = true // Another application started the driver after the crash.
        try installScript("""
        trap 'exit 0' INT
        case " $* " in *' --screens '*) exit 42;; esac
        printf 'RECOVERED_WITHOUT_SCREENS\\n'
        while IFS= read -r line; do :; done
        """, in: model)
        let output = expectation(description: "replacement child verified it was launched without screens")
        let observation = model.logOutput.$text.filter { $0.contains("RECOVERED_WITHOUT_SCREENS") }
            .prefix(1).sink { _ in output.fulfill() }
        await fulfillment(of: [output], timeout: 5)
        XCTAssertEqual(model.automaticRestarts, 1)
        XCTAssertEqual(model.screens.state, .blocked)
        XCTAssertEqual(agent.stops, 0)
        await observe(model, state: .stopped, childExited: true) { model.stop() }
        withExtendedLifetime(observation) {}
    }

    func testControllerCheckFailureDoesNotRestartOrMarkSession() async throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        try installScript("exit 17", in: model)
        await observe(model, state: .failed, childExited: true) { model.checkController() }
        XCTAssertFalse(model.isBusy)
        XCTAssertFalse(model.sessionHadFailure)
        XCTAssertEqual(model.automaticRestarts, 0)
    }

    func testFailureDuringRequestedStopDoesNotRestart() async throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        model.run.mode = .ni
        try installScript("""
        printf '%s\\n' '\(readyStatus)'
        while IFS= read -r line; do
          [ "$line" != 'S4_BRIDGE_CONTROL 1 STOP' ] || exit 17
        done
        """, in: model)
        await observe(model, state: .running) { model.start() }
        await observe(model, state: .failed, childExited: true) { model.stop() }
        XCTAssertFalse(model.isBusy)
        XCTAssertEqual(model.automaticRestarts, 0)
    }

    private var healthyNIChild: String {
        """
        printf '%s\\n' '\(readyStatus)'
        while IFS= read -r line; do
          [ "$line" != 'S4_BRIDGE_CONTROL 1 STOP' ] || exit 0
        done
        """
    }

    func testCannotLaunchRetainsSystemErrorAndOffersRetry() throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        model.run.mode = .ni
        model.start() // Fixture has no executable.
        XCTAssertEqual(model.state, .failed)
        XCTAssertFalse(model.isBusy)
        XCTAssertTrue(model.errorMessage.contains("Start bridge"))
        let failed = try XCTUnwrap(model.savedFailureDirectory)
        let session = try text("session.log", in: failed)
        XCTAssertTrue(session.contains("LAUNCH_ERROR"))
        XCTAssertTrue(session.contains("NSCocoaErrorDomain"))
    }

    func testUnavailableLogDirectoryDoesNotBlockBridge() async throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        let fm = FileManager.default
        try fm.createDirectory(at: model.supportURL, withIntermediateDirectories: true)
        try Data().write(to: model.bridgeLogsURL)
        model.run.mode = .ni
        try installScript("""
        printf '%s\\n' '\(readyStatus)'
        while IFS= read -r line; do
          [ "$line" != 'S4_BRIDGE_CONTROL 1 STOP' ] || exit 0
        done
        """, in: model)
        await observe(model, state: .running) { model.start() }
        XCTAssertNotNil(model.runLogWarning)
        await observe(model, state: .stopped, childExited: true) { model.stop() }
    }

    func testVerboseRunRotatesOutputWithoutLosingLifecycleMetadata() throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        let run = try BridgeRunLog(root: model.bridgeLogsURL, id: UUID(), launchDetails: "test launch")
        var output = BridgeRunLog.Output(run: run)
        let payload = String(repeating: "x", count: 2 * 1024 * 1024)
        for index in 1...3 { try output.append("segment \(index) \(payload)") }
        try run.record("EXIT unexpected")

        XCTAssertTrue(try text("bridge.log", in: run.directory).hasPrefix("segment 3"))
        XCTAssertTrue(try text("bridge.previous.log", in: run.directory).hasPrefix("segment 2"))
        let session = try text("session.log", in: run.directory)
        XCTAssertTrue(session.contains("test launch"))
        XCTAssertTrue(session.contains("EXIT unexpected"))
    }

    func testPruningRetainsTheCurrentRunAndLeavesUnrelatedFilesAlone() throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        let root = model.bridgeLogsURL
        for _ in 0..<10 {
            _ = try BridgeRunLog(root: root, id: UUID(), launchDetails: "older run")
        }
        let current = try BridgeRunLog(root: root, id: UUID(), launchDetails: "current run")
        let unrelated = root.appendingPathComponent("notes.txt")
        try Data("keep".utf8).write(to: unrelated)

        try BridgeRunLog.prune(in: root, keeping: current.directory)

        let remaining = try FileManager.default.contentsOfDirectory(at: root, includingPropertiesForKeys: nil)
        XCTAssertEqual(remaining.filter { $0.pathExtension == "bridge-run" }.count, 10)
        XCTAssertTrue(try text("session.log", in: current.directory).contains("current run"))
        XCTAssertEqual(try String(contentsOf: unrelated, encoding: .utf8), "keep")
    }

    private let readyStatus = """
    S4_BRIDGE_STATUS {"version":1,"state":"ready","profile":"full","backend":"core-midi","readiness":{"hid":true,"midi_input":true,"midi_output":true,"controller_initialized":true},"error":null}
    """

    private func installScript(_ body: String, in model: BridgeController) throws {
        try Data("#!/bin/sh\n\(body)\n".utf8).write(to: model.executableURL, options: .atomic)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: model.executableURL.path)
    }

    private func text(_ name: String, in directory: URL) throws -> String {
        try String(contentsOf: directory.appendingPathComponent(name), encoding: .utf8)
    }

    private func observe(_ model: BridgeController, state: BridgeState, childExited: Bool = false,
                         action: () -> Void) async {
        let reached = expectation(description: "bridge reaches \(state.rawValue)")
        let subscription = model.$state.dropFirst()
            .filter { $0 == state && (!childExited || !model.hasChildProcess) }
            .prefix(1).sink { _ in reached.fulfill() }
        action()
        await fulfillment(of: [reached], timeout: 5)
        withExtendedLifetime(subscription) {}
    }
}
