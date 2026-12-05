import Carbon.HIToolbox
import CoreGraphics
import Foundation

public enum KeyCodeMap {
    public static let vkBackspace: UInt32 = 0x08
    public static let vkTab: UInt32 = 0x09
    public static let vkReturn: UInt32 = 0x0D
    public static let vkEscape: UInt32 = 0x1B
    public static let vkSpace: UInt32 = 0x20
    public static let vkPageUp: UInt32 = 0x21
    public static let vkPageDown: UInt32 = 0x22
    public static let vkEnd: UInt32 = 0x23
    public static let vkHome: UInt32 = 0x24
    public static let vkLeft: UInt32 = 0x25
    public static let vkUp: UInt32 = 0x26
    public static let vkRight: UInt32 = 0x27
    public static let vkDown: UInt32 = 0x28
    public static let vkDelete: UInt32 = 0x2E

    public static let macDeleteKeyCode: CGKeyCode = CGKeyCode(kVK_Delete) // 0x33 Backspace
    public static let macReturnKeyCode: CGKeyCode = CGKeyCode(kVK_Return) // 0x24
    public static let macKeypadEnterKeyCode: CGKeyCode = CGKeyCode(kVK_ANSI_KeypadEnter)
    public static let macTabKeyCode: CGKeyCode = CGKeyCode(kVK_Tab)       // 0x30
    public static let macSpaceKeyCode: CGKeyCode = CGKeyCode(kVK_Space)   // 0x31
    public static let macEscapeKeyCode: CGKeyCode = CGKeyCode(kVK_Escape) // 0x35

    private static let macToVkTable: [UInt16: UInt32] = [
        UInt16(kVK_ANSI_A): 0x41, UInt16(kVK_ANSI_B): 0x42, UInt16(kVK_ANSI_C): 0x43,
        UInt16(kVK_ANSI_D): 0x44, UInt16(kVK_ANSI_E): 0x45, UInt16(kVK_ANSI_F): 0x46,
        UInt16(kVK_ANSI_G): 0x47, UInt16(kVK_ANSI_H): 0x48, UInt16(kVK_ANSI_I): 0x49,
        UInt16(kVK_ANSI_J): 0x4A, UInt16(kVK_ANSI_K): 0x4B, UInt16(kVK_ANSI_L): 0x4C,
        UInt16(kVK_ANSI_M): 0x4D, UInt16(kVK_ANSI_N): 0x4E, UInt16(kVK_ANSI_O): 0x4F,
        UInt16(kVK_ANSI_P): 0x50, UInt16(kVK_ANSI_Q): 0x51, UInt16(kVK_ANSI_R): 0x52,
        UInt16(kVK_ANSI_S): 0x53, UInt16(kVK_ANSI_T): 0x54, UInt16(kVK_ANSI_U): 0x55,
        UInt16(kVK_ANSI_V): 0x56, UInt16(kVK_ANSI_W): 0x57, UInt16(kVK_ANSI_X): 0x58,
        UInt16(kVK_ANSI_Y): 0x59, UInt16(kVK_ANSI_Z): 0x5A,
        UInt16(kVK_ANSI_0): 0x30, UInt16(kVK_ANSI_1): 0x31, UInt16(kVK_ANSI_2): 0x32,
        UInt16(kVK_ANSI_3): 0x33, UInt16(kVK_ANSI_4): 0x34, UInt16(kVK_ANSI_5): 0x35,
        UInt16(kVK_ANSI_6): 0x36, UInt16(kVK_ANSI_7): 0x37, UInt16(kVK_ANSI_8): 0x38,
        UInt16(kVK_ANSI_9): 0x39,
        UInt16(kVK_F1): 0x70, UInt16(kVK_F2): 0x71, UInt16(kVK_F3): 0x72, UInt16(kVK_F4): 0x73,
        UInt16(kVK_F5): 0x74, UInt16(kVK_F6): 0x75, UInt16(kVK_F7): 0x76, UInt16(kVK_F8): 0x77,
        UInt16(kVK_F9): 0x78, UInt16(kVK_F10): 0x79, UInt16(kVK_F11): 0x7A, UInt16(kVK_F12): 0x7B,
        UInt16(kVK_F13): 0x7C, UInt16(kVK_F14): 0x7D, UInt16(kVK_F15): 0x7E, UInt16(kVK_F16): 0x7F,
        UInt16(kVK_F17): 0x80, UInt16(kVK_F18): 0x81, UInt16(kVK_F19): 0x82, UInt16(kVK_F20): 0x83,
        UInt16(kVK_Space): vkSpace,
        UInt16(kVK_Escape): vkEscape,
        UInt16(kVK_Return): vkReturn,
        UInt16(kVK_ANSI_KeypadEnter): vkReturn,
        UInt16(kVK_Tab): vkTab,
        UInt16(kVK_Delete): vkBackspace,
        UInt16(kVK_ForwardDelete): vkDelete,
        UInt16(kVK_Home): vkHome,
        UInt16(kVK_End): vkEnd,
        UInt16(kVK_PageUp): vkPageUp,
        UInt16(kVK_PageDown): vkPageDown,
        UInt16(kVK_LeftArrow): vkLeft,
        UInt16(kVK_UpArrow): vkUp,
        UInt16(kVK_RightArrow): vkRight,
        UInt16(kVK_DownArrow): vkDown,
    ]

    private static let vkToMacTable: [UInt32: UInt16] = {
        var rev: [UInt32: UInt16] = [:]
        for (mac, vk) in macToVkTable where mac != UInt16(kVK_ANSI_KeypadEnter) {
            rev[vk] = mac
        }
        return rev
    }()

    public static func canonicalVk(fromMacKeyCode keyCode: UInt16) -> UInt32 {
        macToVkTable[keyCode] ?? 0
    }

    public static func macKeyCode(fromCanonicalVk vk: UInt32) -> UInt16? {
        vkToMacTable[vk]
    }

    public static func modsFromCGFlags(_ flags: CGEventFlags) -> UInt32 {
        var mods: UInt32 = 0
        if flags.contains(.maskAlternate) { mods |= 1 }
        if flags.contains(.maskControl) { mods |= 2 }
        if flags.contains(.maskShift) { mods |= 4 }
        if flags.contains(.maskCommand) { mods |= 8 }
        return mods
    }

    /// Stack-only extraction of printable ASCII (`0x20...0x7E`) from a `CGEvent` without heap allocation.
    public static func extractPrintableAscii(from event: CGEvent) -> UInt32? {
        var length = 0
        var u0: UniChar = 0
        var u1: UniChar = 0
        var u2: UniChar = 0
        var u3: UniChar = 0
        withUnsafeMutablePointer(to: &u0) { ptr in
            event.keyboardGetUnicodeString(maxStringLength: 1, actualStringLength: &length, unicodeString: ptr)
        }
        _ = (u1, u2, u3)
        guard length == 1, u0 >= 0x20, u0 <= 0x7E else { return nil }
        return UInt32(u0)
    }

    public static func hotkeyDisplayText(vk: UInt32, mods: UInt32) -> String {
        if vk == 0 && mods == 0 {
            return "(chưa đặt)"
        }
        var s = ""
        if (mods & 2) != 0 { s += "Ctrl+" }
        if (mods & 1) != 0 { s += "Option+" }
        if (mods & 4) != 0 { s += "Shift+" }
        if (mods & 8) != 0 { s += "Cmd+" }

        if vk == 0 {
            if s.hasSuffix("+") { s.removeLast() }
            return s
        }

        let keyName: String
        switch vk {
        case 0x41...0x5A:
            keyName = String(UnicodeScalar(vk)!)
        case 0x30...0x39:
            keyName = String(UnicodeScalar(vk)!)
        case 0x70...0x87:
            keyName = "F\(vk - 0x6F)"
        case vkSpace: keyName = "Space"
        case vkEscape: keyName = "Esc"
        case vkReturn: keyName = "Enter"
        case vkTab: keyName = "Tab"
        case vkBackspace: keyName = "Backspace"
        case vkDelete: keyName = "Delete"
        case vkHome: keyName = "Home"
        case vkEnd: keyName = "End"
        case vkPageUp: keyName = "PageUp"
        case vkPageDown: keyName = "PageDown"
        case vkLeft: keyName = "Left"
        case vkUp: keyName = "Up"
        case vkRight: keyName = "Right"
        case vkDown: keyName = "Down"
        default:
            keyName = String(format: "0x%02X", vk)
        }
        return s + keyName
    }

    public static func toggleDisplayText(vk: UInt32, mods: UInt32) -> String {
        if vk == 0 && mods == 0 {
            return "Ctrl+Shift (mặc định)"
        }
        return hotkeyDisplayText(vk: vk, mods: mods)
    }

    public static func toggleShortLabel(vk: UInt32, mods: UInt32) -> String {
        if vk == 0 && mods == 0 {
            return "Ctrl+Shift"
        }
        return hotkeyDisplayText(vk: vk, mods: mods)
    }
}
