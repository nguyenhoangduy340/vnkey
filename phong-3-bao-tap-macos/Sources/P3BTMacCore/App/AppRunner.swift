import AppKit
import Foundation

public enum AppRunner {
    private static var lockFd: Int32 = -1
    public static let showConfigNotification = Notification.Name("io.github.phong3baotap.showConfig")

    private static func acquireSingleInstanceLock() -> Bool {
        let dir = ConfigStore.defaultConfigDir()
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let lockPath = dir.appendingPathComponent(".lock").path
        let fd = open(lockPath, O_CREAT | O_RDWR, S_IRUSR | S_IWUSR)
        guard fd >= 0 else { return true }
        if flock(fd, LOCK_EX | LOCK_NB) != 0 {
            close(fd)
            return false
        }
        lockFd = fd
        return true
    }

    public static func run() {
        guard acquireSingleInstanceLock() else {
            DistributedNotificationCenter.default().postNotificationName(
                showConfigNotification,
                object: nil,
                userInfo: nil,
                deliverImmediately: true
            )
            return
        }

        let app = NSApplication.shared
        app.setActivationPolicy(.accessory)
        let delegate = AppDelegate()
        app.delegate = delegate
        app.run()
    }
}
