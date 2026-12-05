import AppKit
import Foundation
import UniformTypeIdentifiers

public final class MacrosWindowController: NSWindowController, NSWindowDelegate, NSTableViewDataSource, NSTableViewDelegate, NSTextFieldDelegate {
    private let engine: EngineBridge
    private let configStore: ConfigStore
    private let onClose: () -> Void

    private var edtKey: NSTextField!
    private var edtVal: NSTextField!
    private var edtSearch: NSTextField!
    private var tableView: NSTableView!
    private var lblCount: NSTextField!
    private var lblStatus: NSTextField!

    private var allRows: [MacroItem] = []
    private var displayedRows: [MacroItem] = []

    public init(
        engine: EngineBridge,
        configStore: ConfigStore,
        onClose: @escaping () -> Void
    ) {
        self.engine = engine
        self.configStore = configStore
        self.onClose = onClose

        let window = UiKitMac.makeWindow(
            title: "Gõ tắt — Phong 3 Bão Táp",
            width: 450,
            height: 470
        )
        super.init(window: window)
        window.delegate = self
        buildUI()
        refreshList()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    public func isTextInputFocused() -> Bool {
        guard let window, window.isKeyWindow else { return false }
        return window.firstResponder is NSTextView
    }

    public func showAndFocus() {
        refreshList()
        NSApp.activate(ignoringOtherApps: true)
        window?.makeKeyAndOrderFront(nil)
    }

    public func windowWillClose(_ notification: Notification) {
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

        let lblHint = UiKitMac.makeWrappingLabel(
            "Chỉ mở rộng khi bật Tiếng Việt (V). Viết hoa: bc → báo cáo, Bc → Báo cáo, BC → BÁO CÁO, T2 → Thứ hai.",
            small: true,
            secondary: true
        )
        root.addArrangedSubview(lblHint)
        lblHint.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true

        // Group 1: Thêm / cập nhật mục gõ tắt
        let (grpAdd, addStack) = UiKitMac.makeGroupBox(title: "Thêm / cập nhật mục gõ tắt", spacing: 6)
        edtKey = NSTextField()
        edtKey.placeholderString = "vd: bc"
        let btnAdd = UiKitMac.makeButton(title: "Thêm", target: self, action: #selector(addClicked))
        let keyRow = NSStackView(views: [UiKitMac.makeLabel("Viết tắt:"), edtKey, btnAdd])
        keyRow.orientation = .horizontal
        keyRow.alignment = .centerY
        keyRow.spacing = 6

        edtVal = NSTextField()
        edtVal.placeholderString = "vd: báo cáo"
        let valRow = UiKitMac.makeLabeledRow(label: "Thay thế:", control: edtVal, labelWidth: 66)

        addStack.addArrangedSubview(keyRow)
        addStack.addArrangedSubview(valRow)
        root.addArrangedSubview(grpAdd)
        grpAdd.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true
        keyRow.widthAnchor.constraint(equalTo: addStack.widthAnchor).isActive = true
        valRow.widthAnchor.constraint(equalTo: addStack.widthAnchor).isActive = true

        // Group 2: Danh sách gõ tắt
        let (grpList, listStack) = UiKitMac.makeGroupBox(title: "Danh sách gõ tắt", spacing: 6)
        edtSearch = NSTextField()
        edtSearch.placeholderString = "Lọc theo từ viết tắt hoặc nội dung..."
        edtSearch.delegate = self
        let searchRow = UiKitMac.makeLabeledRow(label: "Tìm kiếm:", control: edtSearch, labelWidth: 66)
        listStack.addArrangedSubview(searchRow)
        searchRow.widthAnchor.constraint(equalTo: listStack.widthAnchor).isActive = true

        tableView = NSTableView()
        let colKey = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("key"))
        colKey.title = "Viết tắt"
        colKey.width = 110
        let colVal = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("value"))
        colVal.title = "Nội dung thay thế"
        colVal.width = 270
        tableView.addTableColumn(colKey)
        tableView.addTableColumn(colVal)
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
        scroll.heightAnchor.constraint(equalToConstant: 170).isActive = true
        listStack.addArrangedSubview(scroll)
        scroll.widthAnchor.constraint(equalTo: listStack.widthAnchor).isActive = true

        lblCount = UiKitMac.makeLabel("Hiển thị 0/0 mục", small: true, secondary: true)
        let btnDel = UiKitMac.makeButton(title: "Xóa mục chọn", target: self, action: #selector(deleteClicked))
        let countRow = NSStackView(views: [lblCount, NSView(), btnDel])
        countRow.orientation = .horizontal
        countRow.alignment = .centerY
        listStack.addArrangedSubview(countRow)
        countRow.widthAnchor.constraint(equalTo: listStack.widthAnchor).isActive = true

        root.addArrangedSubview(grpList)
        grpList.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true

        // Import / Export / Close
        let btnImport = UiKitMac.makeButton(title: "Nhập EVKey...", target: self, action: #selector(importClicked))
        let btnExport = UiKitMac.makeButton(title: "Xuất EVKey...", target: self, action: #selector(exportClicked))
        let btnClose = UiKitMac.makeButton(title: "Đóng", target: self, action: #selector(closeClicked))
        let ioRow = NSStackView(views: [btnImport, btnExport, NSView(), btnClose])
        ioRow.orientation = .horizontal
        ioRow.alignment = .centerY
        ioRow.spacing = 6
        root.addArrangedSubview(ioRow)
        ioRow.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true

        lblStatus = UiKitMac.makeWrappingLabel("", small: true, secondary: true)
        root.addArrangedSubview(lblStatus)
        lblStatus.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -20).isActive = true
    }

    private func refreshList() {
        allRows = engine.macrosList()
        applyFilter()
    }

    private func applyFilter() {
        let query = edtSearch.stringValue.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if query.isEmpty {
            displayedRows = allRows
        } else {
            displayedRows = allRows.filter {
                $0.key.lowercased().contains(query) || $0.value.lowercased().contains(query)
            }
        }
        tableView.reloadData()
        lblCount.stringValue = "Hiển thị \(displayedRows.count)/\(allRows.count) mục"
    }

    public func controlTextDidChange(_ obj: Notification) {
        if (obj.object as? NSTextField) === edtSearch {
            applyFilter()
        }
    }

    public func numberOfRows(in tableView: NSTableView) -> Int {
        displayedRows.count
    }

    public func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row: Int) -> NSView? {
        guard displayedRows.indices.contains(row) else { return nil }
        let item = displayedRows[row]
        let text = (tableColumn?.identifier.rawValue == "key") ? item.key : item.value
        let cellId = tableColumn?.identifier ?? NSUserInterfaceItemIdentifier("cell")
        let cell = (tableView.makeView(withIdentifier: cellId, owner: self) as? NSTextField)
            ?? NSTextField(labelWithString: "")
        cell.identifier = cellId
        cell.stringValue = text
        cell.lineBreakMode = .byTruncatingTail
        return cell
    }

    @objc private func tableDoubleClicked() {
        let row = tableView.clickedRow
        guard displayedRows.indices.contains(row) else { return }
        let item = displayedRows[row]
        edtKey.stringValue = item.key
        edtVal.stringValue = item.value
    }

    @objc private func addClicked() {
        let key = edtKey.stringValue
        let val = edtVal.stringValue
        let prevEntry = allRows.first { $0.key.caseInsensitiveCompare(key.trimmingCharacters(in: .whitespacesAndNewlines)) == .orderedSame }

        switch engine.addMacroValidated(key: key, value: val) {
        case .failure(let err):
            UiKitMac.setStatus(lblStatus, message: err.message, isError: true)
            return
        case .success:
            break
        }

        do {
            try configStore.saveMacros()
        } catch {
            let trimmedKey = key.trimmingCharacters(in: .whitespacesAndNewlines)
            if let prev = prevEntry {
                _ = engine.addMacroValidated(key: prev.key, value: prev.value)
            } else {
                engine.removeMacro(key: trimmedKey)
            }
            UiKitMac.setStatus(lblStatus, message: "Lỗi lưu tệp macros.txt: \(error.localizedDescription)", isError: true)
            return
        }

        edtKey.stringValue = ""
        edtVal.stringValue = ""
        refreshList()
        UiKitMac.setStatus(lblStatus, message: "Đã lưu: \(key.trimmingCharacters(in: .whitespacesAndNewlines))", isError: false)
        window?.makeFirstResponder(edtKey)
    }

    @objc private func deleteClicked() {
        let row = tableView.selectedRow
        guard displayedRows.indices.contains(row) else {
            UiKitMac.setStatus(lblStatus, message: "Vui lòng chọn một mục để xóa.", isError: true)
            return
        }
        let item = displayedRows[row]
        guard engine.removeMacro(key: item.key) else { return }
        do {
            try configStore.saveMacros()
        } catch {
            _ = engine.addMacroValidated(key: item.key, value: item.value)
            UiKitMac.setStatus(lblStatus, message: "Lỗi lưu tệp macros.txt: \(error.localizedDescription)", isError: true)
            return
        }
        refreshList()
        UiKitMac.setStatus(lblStatus, message: "Đã xóa: \(item.key)", isError: false)
    }

    @objc private func importClicked() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.plainText]
        panel.allowsMultipleSelection = false
        panel.canChooseDirectories = false
        guard panel.runModal() == .OK, let url = panel.url else { return }

        let bytes: Data
        do {
            let attrs = try FileManager.default.attributesOfItem(atPath: url.path)
            let fileSize = (attrs[.size] as? NSNumber)?.intValue ?? 0
            if fileSize > AppConstants.maxEvkeyImportBytes {
                UiKitMac.setStatus(lblStatus, message: "Tệp EVKey quá lớn (> 4 MiB).", isError: true)
                return
            }
            bytes = try Data(contentsOf: url)
        } catch {
            UiKitMac.setStatus(lblStatus, message: "Không thể đọc tệp: \(error.localizedDescription)", isError: true)
            return
        }

        let summary: EvkeyImportSummary
        switch engine.importEvkey(bytes: bytes, commit: false) {
        case .failure(let err):
            UiKitMac.setStatus(lblStatus, message: err.message, isError: true)
            return
        case .success(let stats):
            summary = stats
        }

        let existingCount = engine.macroCount()
        if existingCount > 0 {
            let alert = NSAlert()
            alert.alertStyle = .warning
            alert.messageText = "Xác nhận nhập bảng gõ tắt"
            alert.informativeText = "Thay thế toàn bộ \(existingCount) mục gõ tắt hiện có bằng \(summary.imported) mục từ tệp đã chọn?"
            alert.addButton(withTitle: "Thay thế")
            alert.addButton(withTitle: "Hủy")
            if alert.runModal() != .alertFirstButtonReturn {
                UiKitMac.setStatus(lblStatus, message: "Đã hủy nhập bảng gõ tắt.", isError: false)
                return
            }
        }

        let prevEvkey = Data(engine.exportEvkey(withHeader: true).utf8)
        do {
            try configStore.backupMacrosIfExists()
        } catch {
            UiKitMac.setStatus(lblStatus, message: "Không thể sao lưu macros.txt: \(error.localizedDescription)", isError: true)
            return
        }

        if case .failure(let err) = engine.importEvkey(bytes: bytes, commit: true) {
            UiKitMac.setStatus(lblStatus, message: err.message, isError: true)
            return
        }

        do {
            try configStore.saveMacros()
        } catch {
            if !prevEvkey.isEmpty {
                _ = engine.importEvkey(bytes: prevEvkey, commit: true)
            } else {
                engine.clearMacros()
            }
            UiKitMac.setStatus(lblStatus, message: "Lỗi lưu tệp macros.txt: \(error.localizedDescription)", isError: true)
            return
        }

        refreshList()
        UiKitMac.setStatus(lblStatus, message: "Đã nhập \(summary.imported) mục gõ tắt.", isError: false)
    }

    @objc private func exportClicked() {
        let panel = NSSavePanel()
        panel.allowedContentTypes = [.plainText]
        panel.nameFieldStringValue = "macros-evkey.txt"
        guard panel.runModal() == .OK, let url = panel.url else { return }

        let text = engine.exportEvkey(withHeader: true)
        do {
            try ConfigStore.writeAtomic(to: url, data: Data(text.utf8))
            UiKitMac.setStatus(lblStatus, message: "Đã xuất bảng gõ tắt EVKey.", isError: false)
        } catch {
            UiKitMac.setStatus(lblStatus, message: "Không thể xuất tệp: \(error.localizedDescription)", isError: true)
        }
    }

    @objc private func closeClicked() { window?.close() }
}
