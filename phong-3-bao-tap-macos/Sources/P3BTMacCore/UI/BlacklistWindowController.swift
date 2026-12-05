import AppKit
import CoreGraphics
import Foundation

public final class BlacklistWindowController: NSWindowController, NSWindowDelegate, NSTableViewDataSource, NSTableViewDelegate {
    private let blacklist: BlacklistStore
    private let configStore: ConfigStore
    private let appClassifier: AppClassifier
    private let onClose: () -> Void

    private var tableView: NSTableView!
    private var edtApp: NSTextField!
    private var btnPick: NSButton!
    private var lblStatus: NSTextField!
    private var items: [String] = []
    private var isPicking = false

    public init(
        blacklist: BlacklistStore,
        configStore: ConfigStore,
        appClassifier: AppClassifier,
        onClose: @escaping () -> Void
    ) {
        self.blacklist = blacklist
        self.configStore = configStore
        self.appClassifier = appClassifier
        self.onClose = onClose

        let window = UiKitMac.makeWindow(
            title: "Loại trừ ứng dụng — Phong 3 Bão Táp",
            width: 390,
            height: 360
        )
        super.init(window: window)
        window.delegate = self
        buildUI()
        refreshList()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    public func showAndFocus() {
        refreshList()
        NSApp.activate(ignoringOtherApps: true)
        window?.makeKeyAndOrderFront(nil)
    }

    public func windowWillClose(_ notification: Notification) {
        isPicking = false
        onClose()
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

        let (grpList, listStack) = UiKitMac.makeGroupBox(title: "Danh sách ứng dụng loại trừ", spacing: 6)
        tableView = NSTableView()
        tableView.headerView = nil
        let col = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("app"))
        col.width = 340
        tableView.addTableColumn(col)
        tableView.dataSource = self
        tableView.delegate = self
        tableView.usesAlternatingRowBackgroundColors = true

        let scroll = NSScrollView()
        scroll.documentView = tableView
        scroll.hasVerticalScroller = true
        scroll.borderType = .bezelBorder
        scroll.translatesAutoresizingMaskIntoConstraints = false
        scroll.heightAnchor.constraint(equalToConstant: 150).isActive = true
        listStack.addArrangedSubview(scroll)
        scroll.widthAnchor.constraint(equalTo: listStack.widthAnchor).isActive = true

        let btnRemove = UiKitMac.makeButton(title: "Xóa mục chọn", target: self, action: #selector(removeClicked))
        listStack.addArrangedSubview(btnRemove)

        root.addArrangedSubview(grpList)
        grpList.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true

        let (grpAdd, addStack) = UiKitMac.makeGroupBox(title: "Thêm ứng dụng", spacing: 6)
        edtApp = NSTextField()
        edtApp.placeholderString = "vd: com.apple.Terminal"
        let btnAdd = UiKitMac.makeButton(title: "Thêm", target: self, action: #selector(addClicked))
        let addRow = NSStackView(views: [edtApp, btnAdd])
        addRow.orientation = .horizontal
        addRow.alignment = .centerY
        addRow.spacing = 6
        addStack.addArrangedSubview(addRow)
        addRow.widthAnchor.constraint(equalTo: addStack.widthAnchor).isActive = true

        btnPick = UiKitMac.makeButton(title: "Chọn bằng chuột (1.5s)", target: self, action: #selector(pickClicked))
        addStack.addArrangedSubview(btnPick)

        root.addArrangedSubview(grpAdd)
        grpAdd.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true

        lblStatus = UiKitMac.makeWrappingLabel("", small: true, secondary: true)
        let btnClose = UiKitMac.makeButton(title: "Đóng", target: self, action: #selector(closeClicked))
        let bottomRow = NSStackView(views: [lblStatus, btnClose])
        bottomRow.orientation = .horizontal
        bottomRow.alignment = .centerY
        bottomRow.spacing = 8
        root.addArrangedSubview(bottomRow)
        bottomRow.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true
    }

    private func refreshList() {
        items = blacklist.allItems()
        tableView.reloadData()
    }

    public func numberOfRows(in tableView: NSTableView) -> Int {
        items.count
    }

    public func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {
        guard items.indices.contains(row) else { return nil }
        let id = NSUserInterfaceItemIdentifier("blCell")
        let cell = (tableView.makeView(withIdentifier: id, owner: self) as? NSTextField)
            ?? NSTextField(labelWithString: "")
        cell.identifier = id
        cell.stringValue = items[row]
        return cell
    }

    @objc private func addClicked() {
        let raw = edtApp.stringValue
        guard let norm = BlacklistStore.normalize(raw) else {
            UiKitMac.setStatus(lblStatus, message: "Vui lòng nhập Bundle ID ứng dụng.", isError: true)
            return
        }
        if blacklist.add(norm) {
            appClassifier.refreshFromFrontmost()
            configStore.saveDebounced()
            refreshList()
            edtApp.stringValue = ""
            UiKitMac.setStatus(lblStatus, message: "Đã thêm: \(norm)", isError: false)
        } else {
            UiKitMac.setStatus(lblStatus, message: "Đã có trong danh sách: \(norm)", isError: false)
        }
    }

    @objc private func removeClicked() {
        let row = tableView.selectedRow
        guard items.indices.contains(row) else {
            UiKitMac.setStatus(lblStatus, message: "Vui lòng chọn một mục để xóa.", isError: true)
            return
        }
        let removed = items[row]
        if blacklist.remove(at: row) {
            appClassifier.refreshFromFrontmost()
            configStore.saveDebounced()
            refreshList()
            UiKitMac.setStatus(lblStatus, message: "Đã xóa: \(removed)", isError: false)
        }
    }

    @objc private func pickClicked() {
        guard !isPicking else { return }
        isPicking = true
        btnPick.isEnabled = false
        UiKitMac.setStatus(lblStatus, message: "Đang chờ 1.5s — di chuột tới cửa sổ cần loại trừ...", isError: false)

        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(1500)) { [weak self] in
            guard let self, self.isPicking else { return }
            self.isPicking = false
            self.btnPick.isEnabled = true

            guard let bundleId = self.resolveBundleIdUnderCursor() else {
                UiKitMac.setStatus(self.lblStatus, message: "Không nhận diện được ứng dụng dưới con trỏ.", isError: true)
                return
            }
            if let norm = BlacklistStore.normalize(bundleId) {
                if self.blacklist.add(norm) {
                    self.appClassifier.refreshFromFrontmost()
                    self.configStore.saveDebounced()
                    self.refreshList()
                    UiKitMac.setStatus(self.lblStatus, message: "Đã thêm: \(norm)", isError: false)
                } else {
                    UiKitMac.setStatus(self.lblStatus, message: "Đã có trong danh sách: \(norm)", isError: false)
                }
            }
        }
    }

    private func resolveBundleIdUnderCursor() -> String? {
        let mouse = NSEvent.mouseLocation
        let primaryHeight = NSScreen.screens.first?.frame.height ?? 0
        let quartzPoint = CGPoint(x: mouse.x, y: primaryHeight - mouse.y)
        let selfPid = ProcessInfo.processInfo.processIdentifier

        if let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] {
            for info in list {
                let layer = (info[kCGWindowLayer as String] as? Int) ?? 0
                if layer != 0 { continue }
                guard let pid = info[kCGWindowOwnerPID as String] as? pid_t, pid != selfPid else { continue }
                guard let boundsDict = info[kCGWindowBounds as String] as? NSDictionary,
                      let rect = CGRect(dictionaryRepresentation: boundsDict),
                      rect.contains(quartzPoint) else {
                    continue
                }
                if let bundleId = NSRunningApplication(processIdentifier: pid)?.bundleIdentifier, !bundleId.isEmpty {
                    return bundleId
                }
            }
        }
        if let front = NSWorkspace.shared.frontmostApplication,
           front.processIdentifier != selfPid {
            return front.bundleIdentifier
        }
        return nil
    }

    @objc private func closeClicked() { window?.close() }
}
