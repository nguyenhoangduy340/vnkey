import XCTest
@testable import P3BTMacCore

final class ConfigStoreTests: XCTestCase {
    private func makeTempDir() throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("p3bt-config-tests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    func testDefaultsAndSaveLoadRoundTrip() throws {
        let dir = try makeTempDir()
        defer { try? FileManager.default.removeItem(at: dir) }

        let engine = EngineBridge()
        let hotkeys = HotkeySettingsStore()
        let blacklist = BlacklistStore()
        let store = ConfigStore(configDir: dir, engine: engine, hotkeys: hotkeys, blacklist: blacklist)

        store.load()
        XCTAssertEqual(engine.snapshot().inputMethod, 1)
        XCTAssertEqual(engine.snapshot().outputCharset, 1)
        XCTAssertTrue(engine.snapshot().vietMode)

        engine.setInputMethod(2)
        engine.setOutputCharset(40)
        engine.setOptions(spellCheck: false, macroEnabled: true)
        hotkeys.setToggle(vk: 0x56, mods: 6)
        _ = blacklist.add("com.apple.Terminal")
        store.saveNow()

        let engine2 = EngineBridge()
        let hotkeys2 = HotkeySettingsStore()
        let blacklist2 = BlacklistStore()
        let store2 = ConfigStore(configDir: dir, engine: engine2, hotkeys: hotkeys2, blacklist: blacklist2)
        store2.load()

        XCTAssertEqual(engine2.snapshot().inputMethod, 2)
        XCTAssertEqual(engine2.snapshot().outputCharset, 40)
        XCTAssertFalse(engine2.snapshot().spellCheck)
        XCTAssertTrue(engine2.snapshot().macroEnabled)
        XCTAssertEqual(hotkeys2.snapshot().toggleVk, 0x56)
        XCTAssertEqual(hotkeys2.snapshot().toggleMods, 6)
        XCTAssertTrue(blacklist2.contains("com.apple.terminal"))
    }

    func testLegacyMigrationAndHealing() throws {
        let dir = try makeTempDir()
        defer { try? FileManager.default.removeItem(at: dir) }

        let legacyJson = """
        {
          "input_method": 4,
          "output_charset": 0,
          "run_as_admin": true,
          "macros": [{"key": "bc", "value": "báo cáo"}],
          "cs_hotkeys": [
            {"k": "im", "cs": 3, "vk": 65, "mods": 2},
            {"k": "cs", "cs": 0, "vk": 85, "mods": 3}
          ]
        }
        """
        try Data(legacyJson.utf8).write(to: dir.appendingPathComponent("config.json"))

        let engine = EngineBridge()
        let hotkeys = HotkeySettingsStore()
        let blacklist = BlacklistStore()
        let store = ConfigStore(configDir: dir, engine: engine, hotkeys: hotkeys, blacklist: blacklist)
        store.load()

        // Unsupported input_method=4 healed to 1 (SimpleTelex)
        XCTAssertEqual(engine.snapshot().inputMethod, 1)
        // Legacy macros migrated to macros.txt and loaded
        XCTAssertTrue(FileManager.default.fileExists(atPath: store.macrosFileURL.path))
        XCTAssertEqual(engine.macroCount(), 1)
        // Obsolete im=3 hotkey pruned, cs=0 kept
        let hk = hotkeys.snapshot().custom
        XCTAssertEqual(hk.count, 1)
        XCTAssertEqual(hk.first?.kind, .cs)
        XCTAssertEqual(hk.first?.id, 0)

        // Legacy keys stripped from rewritten config.json
        let rewritten = try String(contentsOf: store.configFileURL, encoding: .utf8)
        XCTAssertFalse(rewritten.contains("\"macros\""))
        XCTAssertFalse(rewritten.contains("run_as_admin"))
    }
}
