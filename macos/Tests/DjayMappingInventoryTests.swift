import XCTest
@testable import S4Bridge

final class DjayMappingInventoryTests: XCTestCase {
    private let full = "S4 MK3 MIDI Full"
    private let assignable = "Traktor Kontrol S4 MK3 Bridge (djay 6)"

    private func mapping(_ endpoint: String, zero: Bool = true, extra: Bool = false) throws -> Data {
        var control: [String: Any] = [
            "keyPath": "turntable1.fx1SelectFavorite", "midiChannel": 8,
            "midiData": 64, "midiMessageType": 1,
            "output": ["midiChannel": 8, "midiData": 64, "midiMessageType": 3, "midiMinValue": 1]
        ]
        if zero { control["actionParameter"] = 0 }
        var controls = [control]
        if extra {
            controls.append(["keyPath": "custom.action", "midiChannel": 1, "midiData": 1, "midiMessageType": 1])
        }
        return try PropertyListSerialization.data(fromPropertyList: [
            "endpointName": endpoint, "version": 1, "controls": controls,
            "outputs": [["keyPath": "turntable1.fx1.parameterValue", "midiChannel": 0,
                         "midiData": 32, "midiMessageType": 3]]
        ], format: .xml, options: 0)
    }

    func testInventoryMatchesBindingsNotFilenameOrVersion() throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try fm.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: root) }
        let directory = root.appendingPathComponent("Mappings")
        let reference = root.appendingPathComponent("Bundled.djayMidiMapping")
        try mapping(assignable).write(to: reference)
        func check() -> DjayMappingStatus {
            DjayMappingInventory.check(directory: directory, reference: reference, endpoint: assignable)
        }
        XCTAssertEqual(check(), .missing)
        try fm.createDirectory(at: directory, withIntermediateDirectories: true)
        try mapping(full).write(to: directory.appendingPathComponent("Djay 6 Assignable FX.djayMidiMapping"))
        try mapping("S4Djay6Assign").write(to: directory.appendingPathComponent("Old trial.djayMidiMapping"))
        XCTAssertEqual(check(), .missing)
        let older = directory.appendingPathComponent("Older.djayMidiMapping")
        let oldBytes = try mapping(assignable, zero: false)
        try oldBytes.write(to: older)
        XCTAssertEqual(check(), .incomplete)
        try Data("not a plist".utf8).write(to: directory.appendingPathComponent("Damaged.djayMidiMapping"))
        XCTAssertEqual(check(), .unverifiable)
        try mapping(assignable, extra: true).write(to: directory.appendingPathComponent("My custom name.djayMidiMapping"))
        XCTAssertEqual(check(), .compatible)
        XCTAssertEqual(try Data(contentsOf: older), oldBytes)
    }

    @MainActor
    func testControllerRefreshesForProfileModeAndAfterExport() async throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try fm.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: root) }
        let project = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
        for name in ["led", "jog", "tension"] {
            try fm.copyItem(at: project.appendingPathComponent("examples/\(name)-config.json"),
                            to: root.appendingPathComponent("default-\(name)-config.json"))
        }
        try mapping(full).write(to: root.appendingPathComponent("S4 MK3 Bridge.djayMidiMapping"))
        let trial = root.appendingPathComponent("Djay 6 Assignable FX.djayMidiMapping")
        try mapping(assignable).write(to: trial)
        let directory = root.appendingPathComponent("Mappings")
        try fm.createDirectory(at: directory, withIntermediateDirectories: true)
        try mapping(full).write(to: directory.appendingPathComponent("Existing.djayMidiMapping"))
        let model = try BridgeController(resourceURL: root, supportURL: root.appendingPathComponent("Support"),
                                         mappingDirectory: directory)
        await model.waitForMappingStatus()
        XCTAssertEqual(model.mappingStatus, .missing)
        model.run.profile = .full
        await model.waitForMappingStatus()
        XCTAssertEqual(model.mappingStatus, .compatible)
        try model.save()
        let restored = try BridgeController(resourceURL: root, supportURL: model.supportURL,
                                            mappingDirectory: directory)
        await restored.waitForMappingStatus()
        XCTAssertEqual(restored.run.profile, .full)
        XCTAssertEqual(restored.mappingStatus, .compatible)
        model.run.profile = .assignableFX
        await model.waitForMappingStatus()
        XCTAssertEqual(model.mappingStatus, .missing)
        model.run.profile = .probe
        XCTAssertEqual(model.mappingStatus, .notApplicable)
        model.run.mode = .ni
        await model.waitForMappingStatus()
        XCTAssertEqual(model.mappingStatus, .compatible)
        model.run.mode = .direct
        model.run.profile = .assignableFX
        let executable = root.appendingPathComponent("s4mk3-hid-midi-bridge")
        try Data("#!/bin/sh\ncp '\(trial.path)' \"$2\"\n".utf8).write(to: executable)
        try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: executable.path)
        let destination = directory.appendingPathComponent("Renamed export.djayMidiMapping")
        try await model.exportMapping(to: destination, preserveExisting: true)
        await model.waitForMappingStatus()
        XCTAssertEqual(model.mappingStatus, .compatible)
        XCTAssertFalse(model.isBusy)
    }
}
