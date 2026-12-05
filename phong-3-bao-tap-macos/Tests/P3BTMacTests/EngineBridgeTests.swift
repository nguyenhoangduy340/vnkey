import XCTest
@testable import P3BTMacCore

final class EngineBridgeTests: XCTestCase {
    private func typeWord(_ bridge: EngineBridge, _ word: String) -> String {
        bridge.reset()
        var text = ""
        for scalar in word.unicodeScalars {
            let res = bridge.process(ascii: scalar.value)
            if res.processed {
                let backCount = min(res.backspaces, text.count)
                if backCount > 0 {
                    text.removeLast(backCount)
                }
                text += String(decoding: res.bytes, as: UTF8.self)
            } else {
                text.append(Character(scalar))
            }
        }
        return text
    }

    func testDefaultsMatchWindowsV4() {
        let bridge = EngineBridge()
        let snap = bridge.snapshot()
        XCTAssertEqual(snap.inputMethod, 1) // SimpleTelex
        XCTAssertEqual(snap.outputCharset, 1) // UTF-8
        XCTAssertTrue(snap.vietMode)
        XCTAssertTrue(snap.spellCheck)
        XCTAssertTrue(snap.freeMarking)
        XCTAssertTrue(snap.modernStyle)
        XCTAssertFalse(snap.macroEnabled)

        // Simple Telex default: w -> ư, ww -> w, literal [ ]
        XCTAssertEqual(typeWord(bridge, "w"), "ư")
        XCTAssertEqual(typeWord(bridge, "ww"), "w")
        XCTAssertEqual(typeWord(bridge, "[a]"), "[a]")

        // Double tone key reverts the tone ("ss" -> plain "s"), verified against the Rust engine.
        XCTAssertEqual(typeWord(bridge, "tesst"), "test")
    }

    func testTelexVniBackspaceAndSoftReset() {
        let bridge = EngineBridge()
        bridge.setInputMethod(0) // Telex
        XCTAssertEqual(typeWord(bridge, "vieejt"), "việt")

        bridge.setInputMethod(2) // VNI
        XCTAssertEqual(typeWord(bridge, "vie65t"), "việt")

        bridge.setInputMethod(1) // Simple Telex
        _ = typeWord(bridge, "na")
        bridge.softReset()
        let bs = bridge.backspace()
        XCTAssertTrue(bs.processed)
    }

    func testMacrosValidatedEvkeyImportExportAndLegacyCharsets() {
        let bridge = EngineBridge()
        XCTAssertTrue(bridge.addMacroValidated(key: "a b", value: "test").isFailure)
        XCTAssertTrue(bridge.addMacroValidated(key: "bc", value: "báo\tcáo").isSuccess)
        XCTAssertEqual(bridge.macroCount(), 1)
        XCTAssertEqual(bridge.macrosList(), [MacroItem(key: "bc", value: "báo\tcáo")])

        bridge.setOptions(macroEnabled: true)
        XCTAssertEqual(typeWord(bridge, "bc "), "báo\tcáo ")

        // Dry-run import must not mutate existing table
        let evkeyData = Data("t2||Thứ hai\nvn||Việt Nam\n".utf8)
        let preview = bridge.importEvkey(bytes: evkeyData, commit: false)
        XCTAssertEqual(try? preview.get().imported, 2)
        XCTAssertEqual(bridge.macroCount(), 1)

        // Commit import
        let committed = bridge.importEvkey(bytes: evkeyData, commit: true)
        XCTAssertEqual(try? committed.get().imported, 2)
        XCTAssertEqual(bridge.macroCount(), 2)
        XCTAssertTrue(bridge.exportEvkey(withHeader: true).contains("t2||Thứ hai"))

        // Legacy 2-byte charset (VNI Windows = 40) uses backspacesBytes
        let out = ProcessOutput(locked: true, processed: true, backspaces: 1, backspacesBytes: 2, bytes: Array("á".utf8))
        let prepared = bridge.prepareOutput(out, charsetId: 40)
        XCTAssertEqual(prepared.backspaces, 2)
        XCTAssertFalse(prepared.payload.isEmpty)
    }
}

private extension Result {
    var isSuccess: Bool {
        if case .success = self { return true }
        return false
    }

    var isFailure: Bool { !isSuccess }
}
