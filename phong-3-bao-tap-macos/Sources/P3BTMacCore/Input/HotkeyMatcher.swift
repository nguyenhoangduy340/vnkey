import Foundation

public enum HotkeyAction: Equatable {
    case none
    case toggleVietMode
    case switchCharset(Int32)
    case switchInputMethod(Int32)
}

public final class HotkeyMatcher {
    private var modifierPending: Bool = false
    private var modifierPendingTarget: UInt32 = 0
    public private(set) var justToggled: Bool = false

    public init() {}

    public func resetPending() {
        modifierPending = false
        modifierPendingTarget = 0
    }

    public func consumeJustToggled() -> Bool {
        let was = justToggled
        justToggled = false
        return was
    }

    public func handleFlagsChanged(mods: UInt32, toggleVk: UInt32, toggleMods: UInt32) -> HotkeyAction {
        guard toggleVk == 0 else {
            resetPending()
            return .none
        }
        let targetMods: UInt32 = toggleMods == 0 ? 6 : toggleMods // default Ctrl+Shift (2 | 4)
        if mods == targetMods {
            modifierPending = true
            modifierPendingTarget = targetMods
            return .none
        }
        if modifierPending {
            if mods == 0 {
                modifierPending = false
                modifierPendingTarget = 0
                justToggled = true
                return .toggleVietMode
            }
            if (mods & ~modifierPendingTarget) != 0 {
                resetPending()
            }
        }
        return .none
    }

    public func handleKeyDown(
        canonicalVk vk: UInt32,
        mods: UInt32,
        toggleVk: UInt32,
        toggleMods: UInt32,
        custom: [CustomHotkey]
    ) -> HotkeyAction {
        resetPending()
        guard vk != 0 else { return .none }

        if toggleVk != 0 && vk == toggleVk && mods == toggleMods {
            justToggled = true
            return .toggleVietMode
        }

        for item in custom where item.vk != 0 && item.vk == vk && item.mods == mods {
            switch item.kind {
            case .cs: return .switchCharset(item.id)
            case .im: return .switchInputMethod(item.id)
            }
        }
        return .none
    }
}
