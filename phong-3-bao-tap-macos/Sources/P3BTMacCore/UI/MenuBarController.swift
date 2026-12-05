import AppKit
import Foundation

public final class MenuBarController: NSObject {
    private let statusItem: NSStatusItem
    private let engine: EngineBridge
    private let hotkeys: HotkeySettingsStore
    private let configStore: ConfigStore

    private let onOpenSettings: () -> Void
    private let onOpenBlacklist: () -> Void
    private let onOpenMacros: () -> Void
    private let onOpenHotkeys: () -> Void
    private let onQuit: () -> Void

    public init(
        engine: EngineBridge,
        hotkeys: HotkeySettingsStore,
        configStore: ConfigStore,
        onOpenSettings: @escaping () -> Void,
        onOpenBlacklist: @escaping () -> Void,
        onOpenMacros: @escaping () -> Void,
        onOpenHotkeys: @escaping () -> Void,
        onQuit: @escaping () -> Void
    ) {
        self.statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        self.engine = engine
        self.hotkeys = hotkeys
        self.configStore = configStore
        self.onOpenSettings = onOpenSettings
        self.onOpenBlacklist = onOpenBlacklist
        self.onOpenMacros = onOpenMacros
        self.onOpenHotkeys = onOpenHotkeys
        self.onQuit = onQuit
        super.init()

        statusItem.menu = nil
        if let button = statusItem.button {
            button.toolTip = "Phong 3 Bão Táp - Bộ gõ tiếng Việt"
            button.target = self
            button.action = #selector(statusBarClicked(_:))
            button.sendAction(on: [.leftMouseUp, .rightMouseUp])
        }
        updateIcon(vietMode: engine.snapshot().vietMode)
    }

    public func updateIcon(vietMode: Bool) {
        guard let button = statusItem.button else { return }
        let label = vietMode ? "V" : "E"
        let font = NSFont.systemFont(ofSize: 13, weight: .bold)
        let attrs: [NSAttributedString.Key: Any] = [
            .font: font,
            .foregroundColor: vietMode ? NSColor.controlAccentColor : NSColor.labelColor,
        ]
        button.attributedTitle = NSAttributedString(string: label, attributes: attrs)
    }

    @objc private func statusBarClicked(_ sender: NSStatusBarButton) {
        guard let event = NSApp.currentEvent else {
            toggleMode()
            return
        }
        if event.type == .rightMouseUp || event.modifierFlags.contains(.option) {
            showContextMenu()
            return
        }
        // Windows parity (tray.rs): every left click toggles; a double-click toggles again
        // (net zero change from the first click) and opens Config.
        toggleMode()
        if event.clickCount >= 2 {
            onOpenSettings()
        }
    }

    private func toggleMode() {
        let vm = engine.toggleVietMode()
        updateIcon(vietMode: vm)
        configStore.saveDebounced()
    }

    private func showContextMenu() {
        let menu = buildContextMenu()
        statusItem.menu = menu
        statusItem.button?.performClick(nil)
        statusItem.menu = nil
    }

    private func buildContextMenu() -> NSMenu {
        let snap = engine.snapshot()
        let hk = hotkeys.snapshot()
        let shortcut = KeyCodeMap.toggleShortLabel(vk: hk.toggleVk, mods: hk.toggleMods)
        let menu = NSMenu()

        let toggleTitle = snap.vietMode ? "Tiếng Việt (\(shortcut))" : "English (\(shortcut))"
        let toggleItem = NSMenuItem(title: toggleTitle, action: #selector(menuToggleMode), keyEquivalent: "")
        toggleItem.target = self
        menu.addItem(toggleItem)
        menu.addItem(NSMenuItem.separator())

        // Kiểu gõ
        let imItem = NSMenuItem(title: "Kiểu gõ", action: nil, keyEquivalent: "")
        let imMenu = NSMenu()
        for (idx, name) in CharsetCatalog.imNames.enumerated() {
            let item = NSMenuItem(title: name, action: #selector(menuSelectIm(_:)), keyEquivalent: "")
            item.target = self
            item.tag = idx
            item.state = (Int32(idx) == snap.inputMethod) ? .on : .off
            imMenu.addItem(item)
        }
        imItem.submenu = imMenu
        menu.addItem(imItem)

        // Bảng mã
        let csItem = NSMenuItem(title: "Bảng mã", action: nil, keyEquivalent: "")
        let csMenu = NSMenu()
        for (idx, name) in CharsetCatalog.menuNames.enumerated() {
            let id = CharsetCatalog.ids[idx]
            let item = NSMenuItem(title: name, action: #selector(menuSelectCs(_:)), keyEquivalent: "")
            item.target = self
            item.tag = Int(id)
            item.state = (id == snap.outputCharset) ? .on : .off
            csMenu.addItem(item)
        }
        csItem.submenu = csMenu
        menu.addItem(csItem)

        menu.addItem(NSMenuItem.separator())

        let options: [(String, Selector, Bool)] = [
            ("Kiểm tra chính tả", #selector(menuToggleSpell), snap.spellCheck),
            ("Bỏ dấu tự do", #selector(menuToggleFree), snap.freeMarking),
            ("Kiểu mới (oà, uý)", #selector(menuToggleModern), snap.modernStyle),
            ("Gõ tắt (Auto-text)", #selector(menuToggleMacro), snap.macroEnabled),
        ]
        for (title, sel, checked) in options {
            let item = NSMenuItem(title: title, action: sel, keyEquivalent: "")
            item.target = self
            item.state = checked ? .on : .off
            menu.addItem(item)
        }

        menu.addItem(NSMenuItem.separator())

        let actions: [(String, Selector)] = [
            ("⚙ Cấu hình...", #selector(menuOpenConfig)),
            ("🚫 Loại trừ ứng dụng...", #selector(menuOpenBlacklist)),
            ("📝 Gõ tắt...", #selector(menuOpenMacros)),
            ("ℹ Giới thiệu...", #selector(menuOpenConfig)),
            ("⌨ Gán phím...", #selector(menuOpenHotkeys)),
        ]
        for (title, sel) in actions {
            let item = NSMenuItem(title: title, action: sel, keyEquivalent: "")
            item.target = self
            menu.addItem(item)
        }

        menu.addItem(NSMenuItem.separator())

        let exitItem = NSMenuItem(title: "Thoát", action: #selector(menuQuit), keyEquivalent: "")
        exitItem.target = self
        menu.addItem(exitItem)
        return menu
    }

    @objc private func menuToggleMode() { toggleMode() }
    @objc private func menuSelectIm(_ sender: NSMenuItem) {
        engine.setInputMethod(Int32(sender.tag))
        configStore.saveDebounced()
    }
    @objc private func menuSelectCs(_ sender: NSMenuItem) {
        engine.setOutputCharset(Int32(sender.tag))
        configStore.saveDebounced()
    }
    @objc private func menuToggleSpell() {
        let cur = engine.snapshot().spellCheck
        engine.setOptions(spellCheck: !cur)
        configStore.saveDebounced()
    }
    @objc private func menuToggleFree() {
        let cur = engine.snapshot().freeMarking
        engine.setOptions(freeMarking: !cur)
        configStore.saveDebounced()
    }
    @objc private func menuToggleModern() {
        let cur = engine.snapshot().modernStyle
        engine.setOptions(modernStyle: !cur)
        configStore.saveDebounced()
    }
    @objc private func menuToggleMacro() {
        let cur = engine.snapshot().macroEnabled
        engine.setOptions(macroEnabled: !cur)
        configStore.saveDebounced()
    }
    @objc private func menuOpenConfig() { onOpenSettings() }
    @objc private func menuOpenBlacklist() { onOpenBlacklist() }
    @objc private func menuOpenMacros() { onOpenMacros() }
    @objc private func menuOpenHotkeys() { onOpenHotkeys() }
    @objc private func menuQuit() { onQuit() }
}
