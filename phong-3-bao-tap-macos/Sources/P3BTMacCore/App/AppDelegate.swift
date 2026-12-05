import AppKit
import ApplicationServices
import Foundation

public final class AppDelegate: NSObject, NSApplicationDelegate, EventTapDelegate {
    public let engine = EngineBridge()
    public let hotkeys = HotkeySettingsStore()
    public let blacklist = BlacklistStore()
    public private(set) lazy var configStore = ConfigStore(engine: engine, hotkeys: hotkeys, blacklist: blacklist)
    public private(set) lazy var appClassifier = AppClassifier(blacklist: blacklist)
    public private(set) lazy var eventTap = EventTapManager(
        engine: engine,
        configStore: configStore,
        hotkeys: hotkeys,
        appClassifier: appClassifier
    )

    private var menuBar: MenuBarController?
    private var osdPanel: OsdPanel?
    private var settingsController: SettingsWindowController?
    private var macrosController: MacrosWindowController?
    private var blacklistController: BlacklistWindowController?
    private var hotkeysController: HotkeysWindowController?

    private var axObserver: NSObjectProtocol?
    private var activeObserver: NSObjectProtocol?
    private var reopenObserver: NSObjectProtocol?

    public func applicationDidFinishLaunching(_ notification: Notification) {
        setupMainMenu()
        configStore.load()
        appClassifier.startObserving()

        eventTap.delegate = self
        menuBar = MenuBarController(
            engine: engine,
            hotkeys: hotkeys,
            configStore: configStore,
            onOpenSettings: { [weak self] in self?.openSettingsWindow() },
            onOpenBlacklist: { [weak self] in self?.openBlacklistWindow() },
            onOpenMacros: { [weak self] in self?.openMacrosWindow() },
            onOpenHotkeys: { [weak self] in self?.openHotkeysWindow() },
            onQuit: { NSApp.terminate(nil) }
        )

        setupAccessibilityObservers()
        setupSingleInstanceObserver()

        if !eventTap.installIfTrusted() {
            AccessibilityPrompt.showPromptIfNeeded()
        }

        // Windows v4 parity: open Config window on launch.
        openSettingsWindow()
    }

    public func applicationWillTerminate(_ notification: Notification) {
        eventTap.uninstall()
        configStore.saveNow()
        if let axObserver { DistributedNotificationCenter.default().removeObserver(axObserver) }
        if let activeObserver { NotificationCenter.default.removeObserver(activeObserver) }
        if let reopenObserver { DistributedNotificationCenter.default().removeObserver(reopenObserver) }
    }

    public func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        openSettingsWindow()
        return true
    }

    private func setupMainMenu() {
        let mainMenu = NSMenu()
        let appItem = NSMenuItem()
        mainMenu.addItem(appItem)

        let editItem = NSMenuItem(title: "Edit", action: nil, keyEquivalent: "")
        let editMenu = NSMenu(title: "Edit")
        editMenu.addItem(withTitle: "Undo", action: Selector(("undo:")), keyEquivalent: "z")
        editMenu.addItem(NSMenuItem.separator())
        editMenu.addItem(withTitle: "Cut", action: #selector(NSText.cut(_:)), keyEquivalent: "x")
        editMenu.addItem(withTitle: "Copy", action: #selector(NSText.copy(_:)), keyEquivalent: "c")
        editMenu.addItem(withTitle: "Paste", action: #selector(NSText.paste(_:)), keyEquivalent: "v")
        editMenu.addItem(withTitle: "Select All", action: #selector(NSText.selectAll(_:)), keyEquivalent: "a")
        editItem.submenu = editMenu
        mainMenu.addItem(editItem)

        NSApp.mainMenu = mainMenu
    }

    private func setupAccessibilityObservers() {
        axObserver = DistributedNotificationCenter.default().addObserver(
            forName: Notification.Name("com.apple.accessibility.api"),
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.retryEventTapInstallation()
        }

        activeObserver = NotificationCenter.default.addObserver(
            forName: NSApplication.didBecomeActiveNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.retryEventTapInstallation()
        }
    }

    private func setupSingleInstanceObserver() {
        reopenObserver = DistributedNotificationCenter.default().addObserver(
            forName: AppRunner.showConfigNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.openSettingsWindow()
        }
    }

    @discardableResult
    public func retryEventTapInstallation() -> Bool {
        let installed = eventTap.installIfTrusted()
        settingsController?.refreshAccessibilityStatus(isTrusted: installed)
        return installed
    }

    // MARK: - Windows (Lazy & Released on Close)

    public func openSettingsWindow() {
        if let existing = settingsController {
            existing.refreshFromState()
            existing.showAndFocus()
            return
        }
        let vc = SettingsWindowController(
            engine: engine,
            configStore: configStore,
            isAccessibilityTrusted: { [weak self] in self?.eventTap.isInstalled ?? AXIsProcessTrusted() },
            onRetryAccessibility: { [weak self] in _ = self?.retryEventTapInstallation() },
            onOpenBlacklist: { [weak self] in self?.openBlacklistWindow() },
            onOpenHotkeys: { [weak self] in self?.openHotkeysWindow() },
            onOpenMacros: { [weak self] in self?.openMacrosWindow() },
            onQuit: { NSApp.terminate(nil) },
            onClose: { [weak self] in DispatchQueue.main.async { self?.settingsController = nil } }
        )
        settingsController = vc
        vc.showAndFocus()
    }

    public func openMacrosWindow() {
        if let existing = macrosController {
            existing.showAndFocus()
            return
        }
        let vc = MacrosWindowController(
            engine: engine,
            configStore: configStore,
            onClose: { [weak self] in DispatchQueue.main.async { self?.macrosController = nil } }
        )
        macrosController = vc
        vc.showAndFocus()
    }

    public func openBlacklistWindow() {
        if let existing = blacklistController {
            existing.showAndFocus()
            return
        }
        let vc = BlacklistWindowController(
            blacklist: blacklist,
            configStore: configStore,
            appClassifier: appClassifier,
            onClose: { [weak self] in DispatchQueue.main.async { self?.blacklistController = nil } }
        )
        blacklistController = vc
        vc.showAndFocus()
    }

    public func openHotkeysWindow() {
        if let existing = hotkeysController {
            existing.showAndFocus()
            return
        }
        let vc = HotkeysWindowController(
            hotkeys: hotkeys,
            configStore: configStore,
            onClose: { [weak self] in DispatchQueue.main.async { self?.hotkeysController = nil } }
        )
        hotkeysController = vc
        vc.showAndFocus()
    }

    // MARK: - EventTapDelegate

    public func eventTapDidToggleVietMode(_ vietMode: Bool) {
        menuBar?.updateIcon(vietMode: vietMode)
        showOsd(vietMode ? "Tiếng Việt" : "English")
    }

    public func eventTapDidSwitchCharset(_ charsetId: Int32, name: String) {
        settingsController?.refreshFromState()
        showOsd("Bảng mã: \(name)")
    }

    public func eventTapDidSwitchInputMethod(_ imId: Int32, name: String) {
        settingsController?.refreshFromState()
        showOsd("Kiểu gõ: \(name)")
    }

    public func isMacroEditorFocused() -> Bool {
        macrosController?.isTextInputFocused() ?? false
    }

    private func showOsd(_ text: String) {
        osdPanel?.dismissNow()
        let panel = OsdPanel(text: text) { [weak self] in
            self?.osdPanel = nil
        }
        osdPanel = panel
        panel.showBriefly()
    }
}
