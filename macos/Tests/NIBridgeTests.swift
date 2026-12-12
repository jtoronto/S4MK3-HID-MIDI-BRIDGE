import Combine
import Foundation
import XCTest
@testable import S4Bridge

@MainActor
final class NIBridgeTests: XCTestCase {
    func testLegacyPreferencesDefaultToDirectMode() throws {
        let old = Data(#"{"profile":"minimal","limitDuration":false,"durationSeconds":3600,"rawReports":false,"logLevel":"info"}"#.utf8)
        let settings = try JSONDecoder().decode(RunPreferences.self, from: old)
        XCTAssertEqual(settings.mode, .direct)
        XCTAssertFalse(settings.oscLoopFeedback)
        XCTAssertFalse(settings.oscLoopRefresh)
        XCTAssertFalse(settings.fxRetargetTakeover)
        XCTAssertEqual(settings.oscLoopPort, 19100)
    }

    func testAssignableTrialEnablesScreensOnlyAfterChildReadiness() async throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        let script = """
        #!/bin/sh
        case " $* " in *" --djay6-assignable "*) ;; *) exit 2;; esac
        case " $* " in *" --djay6-fx-retarget takeover "*) ;; *) exit 6;; esac
        case " $* " in *" --screens "*) exit 3;; esac
        case " $* " in *" --djay6-osc-port 19102 --djay6-osc-loop-refresh --djay6-fx-config "*"djay6-fx-assignments.json "*) ;; *) exit 5;; esac
        printf '%s\\n' 'S4_BRIDGE_STATUS {"version":1,"state":"ready","profile":"full","backend":"core-midi","readiness":{"hid":true,"midi_input":true,"midi_output":true,"controller_initialized":true},"error":null}'
        IFS= read -r line && [ "$line" = 'S4_SCREEN_CONTROL 1 ON' ] || exit 4
        printf '%s\\n' 'S4_SCREEN_STATUS 1 active'
        """
        try Data(script.utf8).write(to: model.executableURL)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: model.executableURL.path)
        model.run.profile = .assignableFX
        model.run.limitDuration = true
        model.run.oscLoopFeedback = true
        model.run.fxRetargetTakeover = true
        model.run.oscLoopRefresh = true
        model.run.oscLoopPort = 19102
        let finished = expectation(description: "offline trial child exits after deferred screen command")
        let observer = model.$state.dropFirst().filter { $0 == .stopped || $0 == .failed }.prefix(1)
            .sink { _ in finished.fulfill() }
        model.start()
        await fulfillment(of: [finished], timeout: 10)
        XCTAssertEqual(model.state, .stopped)
        XCTAssertTrue(model.log.contains("S4_SCREEN_STATUS 1 active"))
        let reloaded = try BridgeController(resourceURL: model.resourceURL, supportURL: model.supportURL, agent: TestNIHardwareAgent())
        XCTAssertTrue(reloaded.run.oscLoopFeedback)
        XCTAssertTrue(reloaded.run.oscLoopRefresh)
        XCTAssertTrue(reloaded.run.fxRetargetTakeover)
        XCTAssertEqual(reloaded.run.oscLoopPort, 19102)
        withExtendedLifetime(observer) {}
    }

    func testNIProcessWaitsForReadinessUpdatesTensionAndStops() async throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        let executable = model.executableURL
        let script = """
        #!/bin/sh
        case " $* " in *" --ni-decks --managed-stdin "*) ;; *) exit 2;; esac
        case " $* " in *" --djay6-assignable --djay6-fx-retarget takeover --djay6-osc-port 19102 --djay6-osc-loop-refresh --djay6-fx-config "*"djay6-fx-assignments.json "*) ;; *) exit 3;; esac
        case " $* " in *" --screens "*|*" --screen-control-stdin "*|*" --tension-config "*) exit 4;; esac
        printf '%s\\n' 'S4_BRIDGE_STATUS {"version":1,"state":"ready","profile":"full","backend":"core-midi","readiness":{"hid":true,"midi_input":true,"midi_output":true,"controller_initialized":true},"error":null}'
        while IFS= read -r line; do
          case "$line" in
            'ni_jog_tension 107') printf 'tension received: 107\\n';;
            'ni_jog_tension 255') printf 'tension received: 255\\n';;
            'S4_BRIDGE_CONTROL 1 STOP') exit 0;;
          esac
        done
        """
        try Data(script.utf8).write(to: executable)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: executable.path)
        model.run.mode = .ni
        model.run.profile = .assignableFX
        model.run.fxRetargetTakeover = true
        model.run.oscLoopFeedback = true
        model.run.oscLoopRefresh = true
        model.run.oscLoopPort = 19102
        XCTAssertEqual(model.run.mappingEndpoint, "Traktor Kontrol S4 MK3 Bridge (djay 6)")
        let ready = expectation(description: "managed ready")
        let initial = expectation(description: "NI readiness resends tension")
        let updated = expectation(description: "live tension reached child")
        let stopped = expectation(description: "managed child exited")
        let state = model.$state.sink {
            if $0 == .running { ready.fulfill() }
            if $0 == .stopped && model.log.contains("LAUNCH:") { stopped.fulfill() }
        }
        let logs = model.logOutput.updates.sink {
            if $0.appendedText.contains("tension received: 107") { initial.fulfill() }
            if $0.appendedText.contains("tension received: 255") { updated.fulfill() }
        }
        model.start()
        await fulfillment(of: [ready, initial], timeout: 10)
        model.setNIJogTension(255)
        await fulfillment(of: [updated], timeout: 10)
        model.stop()
        await fulfillment(of: [stopped], timeout: 10)
        let reloaded = try BridgeController(resourceURL: model.resourceURL, supportURL: model.supportURL, agent: TestNIHardwareAgent())
        XCTAssertEqual(reloaded.run.mode, .ni)
        XCTAssertEqual(reloaded.run.profile, .assignableFX)
        XCTAssertEqual(reloaded.niJog.value, 255)
        withExtendedLifetime((state, logs)) {}
    }

    func testUnavailableNIAgentOffersRecoveryWithoutAutomaticRetry() async throws {
        let model = try makeScreenController(self, agent: TestNIHardwareAgent())
        let script = """
        #!/bin/sh
        printf '%s\\n' 'S4_BRIDGE_STATUS {"version":1,"state":"failed","profile":"full","backend":"core-midi","readiness":{"hid":true,"midi_input":true,"midi_output":true,"controller_initialized":false},"error":{"stage":"runtime","message":"acquire shared NI session: NI message port unavailable"}}'
        exit 1
        """
        try Data(script.utf8).write(to: model.executableURL)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: model.executableURL.path)
        model.run.mode = .ni
        let failed = expectation(description: "NI worker exited without queuing a retry")
        let observer = model.$state.filter { $0 == .failed && !model.hasChildProcess }.prefix(1)
            .sink { _ in failed.fulfill() }
        model.start()
        await fulfillment(of: [failed], timeout: 10)
        XCTAssertEqual(model.bridgeFailureTitle, "NI Hardware Agent unavailable")
        XCTAssertTrue(model.errorMessage.contains("Restart Native Instruments screen driver"))
        XCTAssertTrue(model.log.contains("NI message port unavailable"))
        XCTAssertFalse(model.isBusy)
        let menu = bridgeStatusMenu(controller: model, state: model.state, target: AppDelegate())
        XCTAssertTrue(menu.items.contains { $0.identifier?.rawValue == "screens.restore" && $0.isEnabled })
        withExtendedLifetime(observer) {}
    }
}
