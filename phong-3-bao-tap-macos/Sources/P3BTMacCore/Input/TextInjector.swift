import CoreGraphics
import Foundation

public final class TextInjector {
    private let source: CGEventSource?
    private let sendingLock = NSLock()
    private var _isSending: Bool = false

    public init() {
        self.source = CGEventSource(stateID: .privateState)
    }

    public var isSending: Bool {
        sendingLock.lock()
        defer { sendingLock.unlock() }
        return _isSending
    }

    private func setSending(_ sending: Bool) {
        sendingLock.lock()
        _isSending = sending
        sendingLock.unlock()
    }

    public func sendOutput(
        backspaces: Int,
        payload: [UInt8],
        isUtf8: Bool,
        quirks: AppQuirks
    ) {
        setSending(true)
        defer { setSending(false) }

        var totalBackspaces = backspaces
        if totalBackspaces > 0 && quirks.useBreakCharBeforeDelete && !quirks.forcePlainDelete {
            // Break browser address-bar autocomplete/spellcheck state before deleting.
            postUnicodeUnits([0x202F])
            totalBackspaces += 1
        }

        if totalBackspaces > 0 {
            for _ in 0..<totalBackspaces {
                postKey(macKeyCode: KeyCodeMap.macDeleteKeyCode)
            }
        }

        guard !payload.isEmpty else { return }
        let units: [UniChar]
        if isUtf8 {
            let text = String(decoding: payload, as: UTF8.self)
            units = Array(text.utf16)
        } else {
            units = payload.map { UInt16($0) }
        }
        postUnicodeUnits(units)
    }

    public func sendKey(macKeyCode: CGKeyCode) {
        setSending(true)
        defer { setSending(false) }
        postKey(macKeyCode: macKeyCode)
    }

    private func postKey(macKeyCode: CGKeyCode) {
        guard let down = CGEvent(keyboardEventSource: source, virtualKey: macKeyCode, keyDown: true),
              let up = CGEvent(keyboardEventSource: source, virtualKey: macKeyCode, keyDown: false) else {
            return
        }
        down.flags = []
        up.flags = []
        down.setIntegerValueField(.eventSourceUserData, value: AppConstants.injectedEventTag)
        up.setIntegerValueField(.eventSourceUserData, value: AppConstants.injectedEventTag)
        down.post(tap: .cghidEventTap)
        up.post(tap: .cghidEventTap)
    }

    private func postUnicodeUnits(_ units: [UniChar]) {
        guard !units.isEmpty else { return }
        // macOS CGEventKeyboardSetUnicodeString safely accepts up to 20 UTF-16 code units per event.
        let chunkSize = 20
        var offset = 0
        while offset < units.count {
            let end = min(offset + chunkSize, units.count)
            let count = end - offset
            guard let down = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: true),
                  let up = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: false) else {
                break
            }
            units.withUnsafeBufferPointer { buf in
                guard let base = buf.baseAddress else { return }
                let slicePtr = base.advanced(by: offset)
                down.keyboardSetUnicodeString(stringLength: count, unicodeString: slicePtr)
                up.keyboardSetUnicodeString(stringLength: count, unicodeString: slicePtr)
            }
            down.flags = []
            up.flags = []
            down.setIntegerValueField(.eventSourceUserData, value: AppConstants.injectedEventTag)
            up.setIntegerValueField(.eventSourceUserData, value: AppConstants.injectedEventTag)
            down.post(tap: .cghidEventTap)
            up.post(tap: .cghidEventTap)
            offset = end
        }
    }
}
