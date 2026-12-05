import AppKit
import Foundation
import ServiceManagement

public final class SettingsWindowController: NSWindowController, NSWindowDelegate {
    private let engine: EngineBridge
    private let configStore: ConfigStore
    private let isAccessibilityTrusted: () -> Bool
    private let onRetryAccessibility: () -> Void
    private let onOpenBlacklist: () -> Void
    private let onOpenHotkeys: () -> Void
    private let onOpenMacros: () -> Void
    private let onQuit: () -> Void
    private let onClose: () -> Void

    private var cbCharset: NSPopUpButton!
    private var cbInputMethod: NSPopUpButton!
    private var chkSpell: NSButton!
    private var chkFree: NSButton!
    private var chkModern: NSButton!
    private var chkMacro: NSButton!
    private var chkAutoStart: NSButton!
    private var lblNotice: NSTextField!
    private var btnGrantAx: NSButton!

    public init(
        engine: EngineBridge,
        configStore: ConfigStore,
        isAccessibilityTrusted: @escaping () -> Bool,
        onRetryAccessibility: @escaping () -> Void,
        onOpenBlacklist: @escaping () -> Void,
        onOpenHotkeys: @escaping () -> Void,
        onOpenMacros: @escaping () -> Void,
        onQuit: @escaping () -> Void,
        onClose: @escaping () -> Void
    ) {
        self.engine = engine
        self.configStore = configStore
        self.isAccessibilityTrusted = isAccessibilityTrusted
        self.onRetryAccessibility = onRetryAccessibility
        self.onOpenBlacklist = onOpenBlacklist
        self.onOpenHotkeys = onOpenHotkeys
        self.onOpenMacros = onOpenMacros
        self.onQuit = onQuit
        self.onClose = onClose

        let window = UiKitMac.makeWindow(
            title: "Phong 3 Bão Táp \(AppConstants.version)",
            width: 340,
            height: 360
        )
        super.init(window: window)
        window.delegate = self
        buildUI()
        refreshFromState()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    private func buildUI() {
        guard let contentView = window?.contentView else { return }
        let root = UiKitMac.makeRootStack(spacing: 8, padding: 10)
        contentView.addSubview(root)
        NSLayoutConstraint.activate([
            root.topAnchor.constraint(equalTo: contentView.topAnchor),
            root.leadingAnchor.constraint(equalTo: contentView.leadingAnchor),
            root.trailingAnchor.constraint(equalTo: contentView.trailingAnchor),
            root.bottomAnchor.constraint(lessThanOrEqualTo: contentView.bottomAnchor),
        ])

        // 1. Bảng mã & Kiểu gõ
        let (grpTyping, typingStack) = UiKitMac.makeGroupBox(title: "Bảng mã & Kiểu gõ")
        cbCharset = UiKitMac.makePopup(
            items: CharsetCatalog.names,
            selectedIndex: 1,
            target: self,
            action: #selector(charsetChanged(_:))
        )
        cbInputMethod = UiKitMac.makePopup(
            items: CharsetCatalog.imNames,
            selectedIndex: 1,
            target: self,
            action: #selector(inputMethodChanged(_:))
        )
        let rowCs = UiKitMac.makeLabeledRow(label: "Bảng mã:", control: cbCharset)
        let rowIm = UiKitMac.makeLabeledRow(label: "Kiểu gõ:", control: cbInputMethod)
        typingStack.addArrangedSubview(rowCs)
        typingStack.addArrangedSubview(rowIm)
        root.addArrangedSubview(grpTyping)
        grpTyping.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true
        rowCs.widthAnchor.constraint(equalTo: typingStack.widthAnchor).isActive = true
        rowIm.widthAnchor.constraint(equalTo: typingStack.widthAnchor).isActive = true

        // 2. Tùy chọn (5 checkboxes)
        let (grpOpts, optsStack) = UiKitMac.makeGroupBox(title: "Tùy chọn", spacing: 4)
        chkSpell = UiKitMac.makeCheckbox(title: "Kiểm tra chính tả", checked: true, target: self, action: #selector(optionToggled(_:)))
        chkFree = UiKitMac.makeCheckbox(title: "Bỏ dấu tự do", checked: true, target: self, action: #selector(optionToggled(_:)))
        chkModern = UiKitMac.makeCheckbox(title: "Kiểu mới (oà, uý)", checked: true, target: self, action: #selector(optionToggled(_:)))
        chkMacro = UiKitMac.makeCheckbox(title: "Gõ tắt (Auto-text)", checked: false, target: self, action: #selector(optionToggled(_:)))
        chkAutoStart = UiKitMac.makeCheckbox(title: "Khởi động cùng macOS", checked: false, target: self, action: #selector(autoStartToggled(_:)))
        for chk in [chkSpell!, chkFree!, chkModern!, chkMacro!, chkAutoStart!] {
            optsStack.addArrangedSubview(chk)
        }
        root.addArrangedSubview(grpOpts)
        grpOpts.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true

        // 3. Công cụ (3 buttons + Accessibility notice)
        let (grpTools, toolsStack) = UiKitMac.makeGroupBox(title: "Công cụ", spacing: 6)
        let btnBl = UiKitMac.makeButton(title: "Loại trừ", target: self, action: #selector(openBlacklist))
        let btnHk = UiKitMac.makeButton(title: "Gán phím", target: self, action: #selector(openHotkeys))
        let btnMc = UiKitMac.makeButton(title: "Gõ tắt...", target: self, action: #selector(openMacros))
        let toolRow = NSStackView(views: [btnBl, btnHk, btnMc])
        toolRow.orientation = .horizontal
        toolRow.distribution = .fillEqually
        toolRow.spacing = 6
        toolsStack.addArrangedSubview(toolRow)
        toolRow.widthAnchor.constraint(equalTo: toolsStack.widthAnchor).isActive = true

        lblNotice = UiKitMac.makeWrappingLabel("", small: true, secondary: true)
        toolsStack.addArrangedSubview(lblNotice)
        lblNotice.widthAnchor.constraint(equalTo: toolsStack.widthAnchor).isActive = true

        btnGrantAx = UiKitMac.makeButton(title: "Kiểm tra / Bật quyền", target: self, action: #selector(grantAxClicked))
        toolsStack.addArrangedSubview(btnGrantAx)

        root.addArrangedSubview(grpTools)
        grpTools.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true

        // 4. Hành động (Đóng / Thoát)
        let btnClose = UiKitMac.makeButton(title: "Đóng", target: self, action: #selector(closeClicked))
        let btnExit = UiKitMac.makeButton(title: "Thoát", target: self, action: #selector(exitClicked))
        let actionsRow = NSStackView(views: [btnClose, btnExit])
        actionsRow.orientation = .horizontal
        actionsRow.distribution = .fillEqually
        actionsRow.spacing = 8
        root.addArrangedSubview(actionsRow)
        actionsRow.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true
    }

    public func refreshFromState() {
        let snap = engine.snapshot()
        cbCharset.selectItem(at: CharsetCatalog.csIndex(snap.outputCharset))
        let imIdx = max(0, min(Int(snap.inputMethod), CharsetCatalog.imNames.count - 1))
        cbInputMethod.selectItem(at: imIdx)
        chkSpell.state = snap.spellCheck ? .on : .off
        chkFree.state = snap.freeMarking ? .on : .off
        chkModern.state = snap.modernStyle ? .on : .off
        chkMacro.state = snap.macroEnabled ? .on : .off
        chkAutoStart.state = (SMAppService.mainApp.status == .enabled) ? .on : .off
        refreshAccessibilityStatus(isTrusted: isAccessibilityTrusted())
    }

    public func refreshAccessibilityStatus(isTrusted: Bool) {
        if isTrusted {
            lblNotice.stringValue = "Quyền Trợ năng (Accessibility): Đã bật — Bộ gõ đang hoạt động."
            lblNotice.textColor = .secondaryLabelColor
            btnGrantAx.isHidden = true
        } else {
            lblNotice.stringValue = "Chưa cấp quyền Trợ năng (Accessibility): Cần bật trong System Settings để gõ tiếng Việt."
            lblNotice.textColor = .systemOrange
            btnGrantAx.isHidden = false
        }
    }

    public func showAndFocus() {
        NSApp.activate(ignoringOtherApps: true)
        window?.makeKeyAndOrderFront(nil)
    }

    public func windowWillClose(_ notification: Notification) {
        onClose()
    }

    @objc private func charsetChanged(_ sender: NSPopUpButton) {
        let id = CharsetCatalog.csValue(sender.indexOfSelectedItem)
        engine.setOutputCharset(id)
        configStore.saveDebounced()
    }

    @objc private func inputMethodChanged(_ sender: NSPopUpButton) {
        engine.setInputMethod(Int32(sender.indexOfSelectedItem))
        configStore.saveDebounced()
    }

    @objc private func optionToggled(_ sender: NSButton) {
        engine.setOptions(
            spellCheck: chkSpell.state == .on,
            freeMarking: chkFree.state == .on,
            modernStyle: chkModern.state == .on,
            macroEnabled: chkMacro.state == .on
        )
        configStore.saveDebounced()
    }

    @objc private func autoStartToggled(_ sender: NSButton) {
        let enable = sender.state == .on
        do {
            if enable {
                try SMAppService.mainApp.register()
            } else {
                try SMAppService.mainApp.unregister()
            }
        } catch {
            sender.state = (SMAppService.mainApp.status == .enabled) ? .on : .off
            let alert = NSAlert()
            alert.alertStyle = .warning
            alert.messageText = "Không thể thay đổi Khởi động cùng macOS"
            alert.informativeText = "Vui lòng đặt Phong 3 Bão Táp trong thư mục /Applications để bật tùy chọn này.\nChi tiết: \(error.localizedDescription)"
            alert.runModal()
        }
    }

    @objc private func grantAxClicked() {
        AccessibilityPrompt.openAccessibilitySettings()
        onRetryAccessibility()
    }

    @objc private func openBlacklist() { onOpenBlacklist() }
    @objc private func openHotkeys() { onOpenHotkeys() }
    @objc private func openMacros() { onOpenMacros() }
    @objc private func closeClicked() { window?.close() }
    @objc private func exitClicked() { onQuit() }
}
