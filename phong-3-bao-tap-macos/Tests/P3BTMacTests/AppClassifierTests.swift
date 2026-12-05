import XCTest
@testable import P3BTMacCore

final class AppClassifierTests: XCTestCase {
    func testVmBrowserBlacklistAndSelfClassification() {
        let blacklist = BlacklistStore()
        XCTAssertTrue(blacklist.add("  com.example.App "))
        XCTAssertFalse(blacklist.add("com.example.app")) // duplicate case-insensitive

        let classifier = AppClassifier(selfBundleId: "io.github.phong3baotap.macos", blacklist: blacklist)

        let selfQuirks = classifier.classify(bundleId: "io.github.phong3baotap.macos")
        XCTAssertTrue(selfQuirks.isSelf)
        XCTAssertTrue(selfQuirks.forcePlainDelete)

        let vmQuirks = classifier.classify(bundleId: "com.parallels.desktop.console")
        XCTAssertTrue(vmQuirks.isVmOrRdp)

        let utmQuirks = classifier.classify(bundleId: "com.utmapp.UTM")
        XCTAssertTrue(utmQuirks.isVmOrRdp)

        let safariQuirks = classifier.classify(bundleId: "com.apple.Safari")
        XCTAssertTrue(safariQuirks.useBreakCharBeforeDelete)
        XCTAssertFalse(safariQuirks.forcePlainDelete)

        let termQuirks = classifier.classify(bundleId: "com.apple.Terminal")
        XCTAssertTrue(termQuirks.forcePlainDelete)

        let blQuirks = classifier.classify(bundleId: "com.example.app")
        XCTAssertTrue(blQuirks.isBlacklisted)

        XCTAssertTrue(blacklist.add("My Editor"))
        XCTAssertTrue(classifier.classify(bundleId: "com.other.editor", name: "my editor").isBlacklisted)
        XCTAssertFalse(classifier.classify(bundleId: "com.other.editor", name: "Other").isBlacklisted)
    }
}
