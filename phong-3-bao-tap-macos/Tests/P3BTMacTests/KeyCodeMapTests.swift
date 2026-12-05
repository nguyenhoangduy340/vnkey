import Carbon.HIToolbox
import XCTest
@testable import P3BTMacCore

final class KeyCodeMapTests: XCTestCase {
    func testAnsiADoesNotCollideWithZeroSentinel() {
        let vkA = KeyCodeMap.canonicalVk(fromMacKeyCode: UInt16(kVK_ANSI_A))
        XCTAssertEqual(vkA, 0x41)
        XCTAssertNotEqual(vkA, 0)
        XCTAssertEqual(KeyCodeMap.macKeyCode(fromCanonicalVk: 0x41), UInt16(kVK_ANSI_A))
    }

    func testDisplayFormatting() {
        XCTAssertEqual(KeyCodeMap.toggleDisplayText(vk: 0, mods: 0), "Ctrl+Shift (mặc định)")
        XCTAssertEqual(KeyCodeMap.hotkeyDisplayText(vk: 0, mods: 0), "(chưa đặt)")
        XCTAssertEqual(KeyCodeMap.hotkeyDisplayText(vk: 0x41, mods: 2 | 1 | 8), "Ctrl+Option+Cmd+A")
        XCTAssertEqual(KeyCodeMap.hotkeyDisplayText(vk: 0x70, mods: 4), "Shift+F1")
        XCTAssertEqual(KeyCodeMap.hotkeyDisplayText(vk: 0x20, mods: 2), "Ctrl+Space")
    }
}
