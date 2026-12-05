import AppKit
import Foundation

public final class OsdPanel {
    private var panel: NSPanel?
    private var dismissWork: DispatchWorkItem?
    private let onDismissed: () -> Void

    public init(text: String, onDismissed: @escaping () -> Void) {
        self.onDismissed = onDismissed

        let label = NSTextField(labelWithString: text)
        label.font = NSFont.systemFont(ofSize: 20, weight: .semibold)
        label.textColor = .white
        label.alignment = .center
        label.sizeToFit()

        let padX: CGFloat = 28
        let padY: CGFloat = 14
        let width = max(140, label.frame.width + padX * 2)
        let height = label.frame.height + padY * 2

        let screenFrame = NSScreen.main?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1280, height: 800)
        let x = screenFrame.midX - width / 2
        let y = screenFrame.minY + screenFrame.height * 0.66 - height / 2

        let panel = NSPanel(
            contentRect: NSRect(x: x, y: y, width: width, height: height),
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        panel.isReleasedWhenClosed = false
        panel.level = .floating
        panel.collectionBehavior = [.canJoinAllSpaces, .transient, .ignoresCycle]
        panel.ignoresMouseEvents = true
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = false

        let container = NSView(frame: NSRect(x: 0, y: 0, width: width, height: height))
        container.wantsLayer = true
        container.layer?.backgroundColor = NSColor.black.withAlphaComponent(0.78).cgColor
        container.layer?.cornerRadius = 10

        label.frame = NSRect(x: padX, y: padY, width: width - padX * 2, height: label.frame.height)
        container.addSubview(label)
        panel.contentView = container
        self.panel = panel
    }

    public func showBriefly() {
        panel?.orderFrontRegardless()
        let work = DispatchWorkItem { [weak self] in
            self?.dismissNow()
        }
        dismissWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(1500), execute: work)
    }

    public func dismissNow() {
        dismissWork?.cancel()
        dismissWork = nil
        panel?.orderOut(nil)
        panel?.close()
        panel = nil
        onDismissed()
    }
}
