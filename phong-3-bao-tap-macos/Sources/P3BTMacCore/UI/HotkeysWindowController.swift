import AppKit
import Carbon.HIToolbox
import Foundation

public final class HotkeysWindowController: NSWindowController, NSWindowDelegate, NSTableViewDataSource, NSTableViewDelegate {
    private enum CaptureTarget: Equatable {
        case toggle
        case custom(Int)
    }

    private let hotkeys: HotkeySettingsStore
    private let configStore: ConfigStore
    private let onClose: () -> Void

    private var txtToggle: NSTextField!
    private var tableView: NSTableView!
    private var cbAdd: NSPopUpButton!
    private var lblHint: NSTextField!

    private var comboEntries: [(kind: HkKind, id: Int32, title: String)] = []
    private var customItems: [CustomHotkey] = []
    private var capturing: CaptureTarget?
    private var peakCaptureMods: UInt32 = 0
    private var eventMonitor: Any?

    public init(
        hotkeys: HotkeySettingsStore,
        configStore: ConfigStore,
        onClose: @escaping () -> Void
    ) {
        self.hotkeys = hotkeys
        self.configStore = configStore
        self.onClose = onClose

        let window = UiKitMac.makeWindow(
            title: "Gán phím tắt — Phong 3 Bão Táp",
            width: 440,
            height: 410
        )
        super.init(window: window)
        window.delegate = self
        buildComboEntries()
        buildUI()
        refreshViews()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    public func showAndFocus() {
        refreshViews()
        NSApp.activate(ignoringOtherApps: true)
        window?.makeKeyAndOrderFront(nil)
    }

    public func windowDidResignKey(_ notification: Notification) {
        cancelCapture(message: "Đã hủy gán phím (mất tiêu điểm).")
    }

    public func windowWillClose(_ notification: Notification) {
        stopMonitor()
        hotkeys.setCapturing(false)
        onClose()
    }

    private func buildComboEntries() {
        comboEntries.removeAll()
        for (idx, name) in CharsetCatalog.names.enumerated() {
            comboEntries.append((.cs, CharsetCatalog.ids[idx], "Bảng mã: \(name)"))
        }
        for (idx, name) in CharsetCatalog.imNames.enumerated() {
            comboEntries.append((.im, Int32(idx), "Kiểu gõ: \(name)"))
        }
    }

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

        // 1. Chung
        let (grpCommon, commonStack) = UiKitMac.makeGroupBox(title: "Chung", spacing: 6)
        txtToggle = NSTextField()
        txtToggle.isEditable = false
        txtToggle.isSelectable = false
        txtToggle.alignment = .center
        let btnTogSet = UiKitMac.makeButton(title: "Gán", target: self, action: #selector(assignToggleClicked))
        let btnTogClr = UiKitMac.makeButton(title: "Xóa", target: self, action: #selector(clearToggleClicked))
        let togRow = NSStackView(views: [UiKitMac.makeLabel("Chuyển Việt/Anh:"), txtToggle, btnTogSet, btnTogClr])
        togRow.orientation = .horizontal
        togRow.alignment = .centerY
        togRow.spacing = 6
        commonStack.addArrangedSubview(togRow)
        togRow.widthAnchor.constraint(equalTo: commonStack.widthAnchor).isActive = true

        root.addArrangedSubview(grpCommon)
        grpCommon.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true

        // 2. Phím tắt chuyển nhanh
        let (grpCustom, customStack) = UiKitMac.makeGroupBox(title: "Phím tắt chuyển nhanh", spacing: 6)
        tableView = NSTableView()
        let colFn = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("fn"))
        colFn.title = "Chức năng"
        colFn.width = 230
        let colHk = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("hk"))
        colHk.title = "Phím tắt"
        colHk.width = 145
        tableView.addTableColumn(colFn)
        tableView.addTableColumn(colHk)
        tableView.dataSource = self
        tableView.delegate = self
        tableView.doubleAction = #selector(tableDoubleClicked)
        tableView.target = self
        tableView.usesAlternatingRowBackgroundColors = true

        let scroll = NSScrollView()
        scroll.documentView = tableView
        scroll.hasVerticalScroller = true
        scroll.borderType = .bezelBorder
        scroll.translatesAutoresizingMaskIntoConstraints = false
        scroll.heightAnchor.constraint(equalToConstant: 150).isActive = true
        customStack.addArrangedSubview(scroll)
        scroll.widthAnchor.constraint(equalTo: customStack.widthAnchor).isActive = true

        let btnCustSet = UiKitMac.makeButton(title: "Gán phím", target: self, action: #selector(assignCustomClicked))
        let btnCustDel = UiKitMac.makeButton(title: "Xóa mục", target: self, action: #selector(deleteCustomClicked))
        let actRow = NSStackView(views: [btnCustSet, btnCustDel, NSView()])
        actRow.orientation = .horizontal
        actRow.spacing = 6
        customStack.addArrangedSubview(actRow)
        actRow.widthAnchor.constraint(equalTo: customStack.widthAnchor).isActive = true

        var popupTitles = ["Chọn bảng mã / kiểu gõ..."]
        popupTitles.append(contentsOf: comboEntries.map(\.title))
        cbAdd = UiKitMac.makePopup(items: popupTitles, selectedIndex: 0, target: self, action: #selector(noopPopup))
        let btnAdd = UiKitMac.makeButton(title: "Thêm", target: self, action: #selector(addCustomClicked))
        let addRow = NSStackView(views: [cbAdd, btnAdd])
        addRow.orientation = .horizontal
        addRow.spacing = 6
        customStack.addArrangedSubview(addRow)
        addRow.widthAnchor.constraint(equalTo: customStack.widthAnchor).isActive = true

        root.addArrangedSubview(grpCustom)
        grpCustom.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true

        lblHint = UiKitMac.makeWrappingLabel("Chọn nút Gán rồi nhấn tổ hợp phím mới (Esc để hủy).", small: true, secondary: true)
        let btnClose = UiKitMac.makeButton(title: "Đóng", target: self, action: #selector(closeClicked))
        let botRow = NSStackView(views: [lblHint, btnClose])
        botRow.orientation = .horizontal
        botRow.alignment = .centerY
        botRow.spacing = 8
        root.addArrangedSubview(botRow)
        botRow.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true
    }

    private func refreshViews() {
        let snap = hotkeys.snapshot()
        txtToggle.stringValue = KeyCodeMap.toggleDisplayText(vk: snap.toggleVk, mods: snap.toggleMods)
        customItems = snap.custom
        tableView.reloadData()
    }

    public func numberOfRows(in tableView: NSTableView) -> Int {
        customItems.count
    }

    public func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {
        guard customItems.indices.contains(row) else { return nil }
        let item = customItems[row]
        let text: String
        if tableColumn?.identifier.rawValue == "fn" {
            switch item.kind {
            case .cs: text = "Bảng mã: \(CharsetCatalog.tryCsName(item.id) ?? "?")"
            case .im: text = "Kiểu gõ: \(CharsetCatalog.imName(item.id) ?? "?")"
            }
        } else {
            text = KeyCodeMap.hotkeyDisplayText(vk: item.vk, mods: item.mods)
        }
        let id = tableColumn?.identifier ?? NSUserInterfaceItemIdentifier("hkCell")
        let cell = (tableView.makeView(withIdentifier: id, owner: self) as? NSTextField)
            ?? NSTextField(labelWithString: "")
        cell.identifier = id
        cell.stringValue = text
        return cell
    }

    private func startCapture(target: CaptureTarget) {
        capturing = target
        peakCaptureMods = 0
        hotkeys.setCapturing(true)
        if target == .toggle {
            txtToggle.stringValue = "Nhấn tổ hợp phím mới..."
        }
        UiKitMac.setStatus(lblHint, message: "Đang chờ nhấn tổ hợp phím (Esc để hủy)...", isError: false)
        installMonitorIfNeeded()
    }

    private func cancelCapture(message: String) {
        guard capturing != nil else { return }
        capturing = nil
        peakCaptureMods = 0
        hotkeys.setCapturing(false)
        stopMonitor()
        refreshViews()
        if !message.isEmpty {
            UiKitMac.setStatus(lblHint, message: message, isError: false)
        }
    }

    private func installMonitorIfNeeded() {
        guard eventMonitor == nil else { return }
        eventMonitor = NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .flagsChanged]) { [weak self] event in
            guard let self, let target = self.capturing else { return event }
            return self.handleCaptureEvent(event, target: target)
        }
    }

    private func stopMonitor() {
        if let monitor = eventMonitor {
            NSEvent.removeMonitor(monitor)
            eventMonitor = nil
        }
    }

    private func modsFromNSEvent(_ flags: NSEvent.ModifierFlags) -> UInt32 {
        var mods: UInt32 = 0
        if flags.contains(.option) { mods |= 1 }
        if flags.contains(.control) { mods |= 2 }
        if flags.contains(.shift) { mods |= 4 }
        if flags.contains(.command) { mods |= 8 }
        return mods
    }

    private func handleCaptureEvent(_ event: NSEvent, target: CaptureTarget) -> NSEvent? {
        if event.type == .flagsChanged {
            let mods = modsFromNSEvent(event.modifierFlags)
            if mods != 0 {
                peakCaptureMods |= mods
            } else if peakCaptureMods != 0 && target == .toggle {
                let capturedMods = peakCaptureMods
                finishCapture(target: target, vk: 0, mods: capturedMods)
            }
            return nil
        }

        if event.type == .keyDown {
            if event.keyCode == UInt16(kVK_Escape) {
                cancelCapture(message: "Đã hủy gán phím.")
                return nil
            }
            let vk = KeyCodeMap.canonicalVk(fromMacKeyCode: event.keyCode)
            let mods = modsFromNSEvent(event.modifierFlags)
            guard vk != 0 else {
                UiKitMac.setStatus(lblHint, message: "Phím này chưa được hỗ trợ.", isError: true)
                return nil
            }
            if target != .toggle && mods == 0 {
                UiKitMac.setStatus(lblHint, message: "Phím tắt chuyển nhanh cần ít nhất một phím bổ trợ (Ctrl/Option/Shift/Cmd).", isError: true)
                return nil
            }
            finishCapture(target: target, vk: vk, mods: mods)
            return nil
        }
        return event
    }

    private func finishCapture(target: CaptureTarget, vk: UInt32, mods: UInt32) {
        capturing = nil
        peakCaptureMods = 0
        hotkeys.setCapturing(false)
        stopMonitor()

        switch target {
        case .toggle:
            hotkeys.setToggle(vk: vk, mods: mods)
        case .custom(let idx):
            hotkeys.updateCustom(at: idx, vk: vk, mods: mods)
        }
        configStore.saveDebounced()
        refreshViews()
        UiKitMac.setStatus(lblHint, message: "Đã gán: \(KeyCodeMap.hotkeyDisplayText(vk: vk, mods: mods))", isError: false)
    }

    @objc private func assignToggleClicked() {
        startCapture(target: .toggle)
    }

    @objc private func clearToggleClicked() {
        cancelCapture(message: "")
        hotkeys.setToggle(vk: 0, mods: 0)
        configStore.saveDebounced()
        refreshViews()
        UiKitMac.setStatus(lblHint, message: "Đã khôi phục mặc định Ctrl+Shift.", isError: false)
    }

    @objc private func assignCustomClicked() {
        let row = tableView.selectedRow
        guard customItems.indices.contains(row) else {
            UiKitMac.setStatus(lblHint, message: "Vui lòng chọn một dòng để gán phím.", isError: true)
            return
        }
        startCapture(target: .custom(row))
    }

    @objc private func tableDoubleClicked() {
        let row = tableView.clickedRow
        guard customItems.indices.contains(row) else { return }
        startCapture(target: .custom(row))
    }

    @objc private func deleteCustomClicked() {
        cancelCapture(message: "")
        let row = tableView.selectedRow
        guard customItems.indices.contains(row) else {
            UiKitMac.setStatus(lblHint, message: "Vui lòng chọn một mục để xóa.", isError: true)
            return
        }
        hotkeys.removeCustom(at: row)
        configStore.saveDebounced()
        refreshViews()
        UiKitMac.setStatus(lblHint, message: "Đã xóa phím tắt.", isError: false)
    }

    @objc private func addCustomClicked() {
        cancelCapture(message: "")
        let sel = cbAdd.indexOfSelectedItem
        guard sel > 0, comboEntries.indices.contains(sel - 1) else {
            UiKitMac.setStatus(lblHint, message: "Vui lòng chọn bảng mã hoặc kiểu gõ.", isError: true)
            return
        }
        let entry = comboEntries[sel - 1]
        if hotkeys.addCustom(kind: entry.kind, id: entry.id) {
            configStore.saveDebounced()
            cbAdd.selectItem(at: 0)
            refreshViews()
            UiKitMac.setStatus(lblHint, message: "Đã thêm mục mới — chọn dòng và nhấn Gán phím.", isError: false)
        } else {
            UiKitMac.setStatus(lblHint, message: "Đã có trong danh sách.", isError: true)
        }
    }

    @objc private func noopPopup() {}
    @objc private func closeClicked() { window?.close() }
}
