import AppKit
import XCTest
@testable import S4Bridge

@MainActor
final class ScreenStatusIconTests: XCTestCase {
    func testSessionFailureRendersYellowAfterBridgeReturnsToRunning() throws {
        for state: BridgeState in [.recovering, .running, .failed] {
            let image = try XCTUnwrap(bridgeStatusImage(for: state, screenAttention: true, sessionHadFailure: true))
            let bitmap = NSBitmapImageRep(cgImage: try XCTUnwrap(
                image.cgImage(forProposedRect: nil, context: nil, hints: nil)
            ))
            let hasYellow = (0..<bitmap.pixelsHigh).contains { y in
                (0..<bitmap.pixelsWide).contains { x in
                    guard let color = bitmap.colorAt(x: x, y: y)?.usingColorSpace(.deviceRGB) else { return false }
                    return color.alphaComponent > 0.5 && color.redComponent > 0.6
                        && color.greenComponent > 0.5 && color.blueComponent < 0.4
                }
            }
            XCTAssertFalse(image.isTemplate)
            XCTAssertTrue(hasYellow, "Expected a yellow waveform for \(state)")
        }
    }

    func testBlockedRunningScreensUseRedInsteadOfGreen() throws {
        // Given a bridge that is still running but its requested screens are blocked.
        let image = try XCTUnwrap(bridgeStatusImage(for: .running, screenAttention: true))
        let bitmap = NSBitmapImageRep(cgImage: try XCTUnwrap(
            image.cgImage(forProposedRect: nil, context: nil, hints: nil)
        ))
        // When its real menu-bar symbol is rendered.
        var redPixels = 0
        for y in 0..<bitmap.pixelsHigh {
            for x in 0..<bitmap.pixelsWide {
                if let color = bitmap.colorAt(x: x, y: y)?.usingColorSpace(.deviceRGB),
                   color.alphaComponent > 0.5,
                   color.redComponent > color.greenComponent + 0.1 {
                    redPixels += 1
                }
            }
        }
        // Then a visible red attention symbol is present without claiming the bridge stopped.
        XCTAssertFalse(image.isTemplate)
        XCTAssertGreaterThan(redPixels, 0)
    }
}
