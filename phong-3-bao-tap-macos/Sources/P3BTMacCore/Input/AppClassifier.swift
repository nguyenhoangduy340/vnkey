import AppKit
import Foundation

public struct AppQuirks: Equatable {
    public var bundleId: String
    public var isSelf: Bool
    public var isVmOrRdp: Bool
    public var isBlacklisted: Bool
    public var useBreakCharBeforeDelete: Bool
    public var forcePlainDelete: Bool

    public init(
        bundleId: String = "",
        isSelf: Bool = false,
        isVmOrRdp: Bool = false,
        isBlacklisted: Bool = false,
        useBreakCharBeforeDelete: Bool = false,
        forcePlainDelete: Bool = false
    ) {
        self.bundleId = bundleId
        self.isSelf = isSelf
        self.isVmOrRdp = isVmOrRdp
        self.isBlacklisted = isBlacklisted
        self.useBreakCharBeforeDelete = useBreakCharBeforeDelete
        self.forcePlainDelete = forcePlainDelete
    }
}

public final class BlacklistStore {
    private let lock = NSLock()
    private var entries: [String] = []
    private var lowerSet: Set<String> = []

    public init() {}

    public static func normalize(_ raw: String) -> String? {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return nil }
        return trimmed.lowercased()
    }

    public func allItems() -> [String] {
        lock.lock()
        defer { lock.unlock() }
        return entries
    }

    @discardableResult
    public func add(_ raw: String) -> Bool {
        guard let normalized = Self.normalize(raw) else { return false }
        lock.lock()
        defer { lock.unlock() }
        if lowerSet.contains(normalized) { return false }
        entries.append(normalized)
        lowerSet.insert(normalized)
        return true
    }

    @discardableResult
    public func remove(at index: Int) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        guard entries.indices.contains(index) else { return false }
        let removed = entries.remove(at: index)
        lowerSet.remove(removed.lowercased())
        return true
    }

    public func replaceAll(_ items: [String]) {
        lock.lock()
        defer { lock.unlock() }
        entries.removeAll()
        lowerSet.removeAll()
        for item in items {
            if let norm = Self.normalize(item), !lowerSet.contains(norm) {
                entries.append(norm)
                lowerSet.insert(norm)
            }
        }
    }

    public func contains(_ bundleIdOrName: String) -> Bool {
        let lower = bundleIdOrName.lowercased()
        lock.lock()
        defer { lock.unlock() }
        return lowerSet.contains(lower)
    }

    public func tryContains(_ bundleIdOrName: String) -> Bool? {
        let lower = bundleIdOrName.lowercased()
        guard lock.try() else { return nil }
        defer { lock.unlock() }
        return lowerSet.contains(lower)
    }
}

public final class AppClassifier {
    private static let vmBundlePrefixes: [String] = [
        "com.parallels.desktop.",
    ]
    private static let vmBundleIds: Set<String> = [
        "com.vmware.fusion",
        "com.utmapp.utm",
        "org.virtualbox.app.virtualboxvm",
        "com.microsoft.rdc.macos",
        "com.realvnc.vncviewer",
    ]
    private static let breakCharBrowserIds: Set<String> = [
        "com.google.chrome",
        "com.apple.safari",
        "org.mozilla.firefox",
        "app.zen-browser.zen",
        "com.brave.browser",
        "com.microsoft.edgemac",
        "company.thebrowser.browser",
    ]
    private static let plainDeleteBundleIds: Set<String> = [
        "com.apple.terminal",
        "com.googlecode.iterm2",
        "dev.warp.warp-stable",
        "com.mitchellh.ghostty",
        "com.microsoft.vscode",
        "com.microsoft.word",
        "com.microsoft.excel",
        "com.microsoft.powerpoint",
        "notion.id",
    ]

    private let lock = NSLock()
    private let selfBundleId: String
    private let blacklist: BlacklistStore
    private var cachedQuirks = AppQuirks()
    private var observer: NSObjectProtocol?

    public init(selfBundleId: String = Bundle.main.bundleIdentifier ?? "io.github.phong3baotap.macos", blacklist: BlacklistStore) {
        self.selfBundleId = selfBundleId.lowercased()
        self.blacklist = blacklist
        refreshFromFrontmost()
    }

    deinit {
        if let observer {
            NSWorkspace.shared.notificationCenter.removeObserver(observer)
        }
    }

    public func startObserving() {
        guard observer == nil else { return }
        refreshFromFrontmost()
        observer = NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didActivateApplicationNotification,
            object: nil,
            queue: nil
        ) { [weak self] note in
            let app = note.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
            self?.update(bundleId: app?.bundleIdentifier ?? "", name: app?.localizedName ?? "")
        }
    }

    public func refreshFromFrontmost() {
        let app = NSWorkspace.shared.frontmostApplication
        update(bundleId: app?.bundleIdentifier ?? "", name: app?.localizedName ?? "")
    }

    public func update(bundleId: String, name: String = "") {
        let classified = classify(bundleId: bundleId, name: name)
        lock.lock()
        cachedQuirks = classified
        lock.unlock()
    }

    public func currentQuirks() -> AppQuirks {
        if lock.try() {
            defer { lock.unlock() }
            return cachedQuirks
        }
        return AppQuirks()
    }

    /// Blacklist entries may be a bundle identifier or the app's display name (SPEC.md §7).
    public func classify(bundleId: String, name: String = "") -> AppQuirks {
        let lower = bundleId.lowercased()
        let isSelf = !lower.isEmpty && lower == selfBundleId
        let isVm = Self.vmBundleIds.contains(lower)
            || Self.vmBundlePrefixes.contains(where: { lower.hasPrefix($0) })
        let isBlacklisted = (!lower.isEmpty && (blacklist.tryContains(lower) ?? false))
            || (!name.isEmpty && (blacklist.tryContains(name) ?? false))
        let useBreakChar = Self.breakCharBrowserIds.contains(lower)
        let forcePlain = isSelf || Self.plainDeleteBundleIds.contains(lower)
        return AppQuirks(
            bundleId: bundleId,
            isSelf: isSelf,
            isVmOrRdp: isVm,
            isBlacklisted: isBlacklisted,
            useBreakCharBeforeDelete: useBreakChar,
            forcePlainDelete: forcePlain
        )
    }
}
