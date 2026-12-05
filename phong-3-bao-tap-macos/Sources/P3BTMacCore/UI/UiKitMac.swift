import AppKit
import Foundation

public enum UiKitMac {
    public static func makeWindow(title: String, width: CGFloat, height: CGFloat) -> NSWindow {
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: width, height: height),
            styleMask: [.titled, .closable, .miniaturizable],
            backing: .buffered,
            defer: false
        )
        window.title = title
        window.isReleasedWhenClosed = false
        window.center()
        return window
    }

    public static func makeRootStack(spacing: CGFloat = 8, padding: CGFloat = 10) -> NSStackView {
        let stack = NSStackView()
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = spacing
        stack.edgeInsets = NSEdgeInsets(top: padding, left: padding, bottom: padding, right: padding)
        stack.translatesAutoresizingMaskIntoConstraints = false
        return stack
    }

    public static func makeGroupBox(title: String, spacing: CGFloat = 6) -> (box: NSBox, content: NSStackView) {
        let box = NSBox()
        box.title = title
        box.titleFont = NSFont.systemFont(ofSize: 12, weight: .medium)
        box.contentViewMargins = NSSize(width: 8, height: 8)
        box.translatesAutoresizingMaskIntoConstraints = false

        let inner = NSStackView()
        inner.orientation = .vertical
        inner.alignment = .leading
        inner.spacing = spacing
        inner.translatesAutoresizingMaskIntoConstraints = false
        box.contentView = inner
        return (box, inner)
    }

    public static func makeLabel(_ text: String, small: Bool = false, secondary: Bool = false) -> NSTextField {
        let lbl = NSTextField(labelWithString: text)
        lbl.font = NSFont.systemFont(ofSize: small ? 11 : 12)
        if secondary {
            lbl.textColor = .secondaryLabelColor
        }
        return lbl
    }

    public static func makeWrappingLabel(_ text: String, small: Bool = true, secondary: Bool = true) -> NSTextField {
        let lbl = NSTextField(wrappingLabelWithString: text)
        lbl.font = NSFont.systemFont(ofSize: small ? 11 : 12)
        if secondary {
            lbl.textColor = .secondaryLabelColor
        }
        lbl.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        return lbl
    }

    public static func setStatus(_ label: NSTextField, message: String, isError: Bool) {
        label.stringValue = message
        if message.isEmpty {
            label.textColor = .secondaryLabelColor
        } else {
            label.textColor = isError ? .systemRed : .systemGreen
        }
    }

    public static func makeButton(title: String, target: AnyObject, action: Selector) -> NSButton {
        let btn = NSButton(title: title, target: target, action: action)
        btn.bezelStyle = .rounded
        btn.controlSize = .regular
        return btn
    }

    public static func makeCheckbox(title: String, checked: Bool, target: AnyObject, action: Selector) -> NSButton {
        let chk = NSButton(checkboxWithTitle: title, target: target, action: action)
        chk.state = checked ? .on : .off
        return chk
    }

    public static func makePopup(items: [String], selectedIndex: Int, target: AnyObject, action: Selector) -> NSPopUpButton {
        let popup = NSPopUpButton(frame: .zero, pullsDown: false)
        popup.addItems(withTitles: items)
        if items.indices.contains(selectedIndex) {
            popup.selectItem(at: selectedIndex)
        }
        popup.target = target
        popup.action = action
        return popup
    }

    public static func makeLabeledRow(label: String, control: NSView, labelWidth: CGFloat = 76) -> NSStackView {
        let lbl = makeLabel(label)
        lbl.translatesAutoresizingMaskIntoConstraints = false
        lbl.widthAnchor.constraint(equalToConstant: labelWidth).isActive = true

        let row = NSStackView(views: [lbl, control])
        row.orientation = .horizontal
        row.alignment = .centerY
        row.spacing = 6
        return row
    }
}
