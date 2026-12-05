import AppKit
import ApplicationServices
import Foundation

public enum AccessibilityPrompt {
    public static func showPromptIfNeeded() {
        let opts = [kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(opts)

        let alert = NSAlert()
        alert.alertStyle = .informational
        alert.messageText = "Cần cấp quyền Trợ năng (Accessibility)"
        alert.informativeText = """
        Phong 3 Bão Táp cần quyền Trợ năng để nhận phím gõ và gõ tiếng Việt trên các ứng dụng.

        Vào System Settings → Privacy & Security → Accessibility và bật cho Phong 3 Bão Táp. \
        Bộ gõ sẽ tự động kích hoạt ngay sau khi bạn cấp quyền (không cần khởi động lại).
        """
        alert.addButton(withTitle: "Mở System Settings")
        alert.addButton(withTitle: "Để sau")

        if alert.runModal() == .alertFirstButtonReturn {
            openAccessibilitySettings()
        }
    }

    public static func openAccessibilitySettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
            NSWorkspace.shared.open(url)
        }
    }
}
