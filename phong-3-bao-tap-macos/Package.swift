// swift-tools-version: 5.9
import Foundation
import PackageDescription

let packageDir = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
let engineLibDir = packageDir
    .appendingPathComponent("../phong-3-bao-tap-engine/target/aarch64-apple-darwin/release")
    .standardizedFileURL
    .path

let package = Package(
    name: "Phong3BaoTapMac",
    platforms: [
        .macOS(.v13),
    ],
    products: [
        .library(name: "P3BTMacCore", targets: ["P3BTMacCore"]),
        .executable(name: "P3BTMac", targets: ["P3BTMac"]),
    ],
    targets: [
        .target(
            name: "CP3btEngine",
            path: "Sources/CP3btEngine",
            publicHeadersPath: "include"
        ),
        .target(
            name: "P3BTMacCore",
            dependencies: ["CP3btEngine"],
            path: "Sources/P3BTMacCore",
            linkerSettings: [
                .unsafeFlags(["-L\(engineLibDir)", "-lphong_3_bao_tap_engine"]),
                // Rust std on Apple targets may need these (see `--print native-static-libs`).
                .linkedLibrary("iconv"),
                .linkedFramework("Security"),
                .linkedFramework("CoreFoundation"),
                .linkedFramework("AppKit"),
                .linkedFramework("Carbon"),
                .linkedFramework("CoreGraphics"),
                .linkedFramework("ApplicationServices"),
                .linkedFramework("ServiceManagement"),
            ]
        ),
        .executableTarget(
            name: "P3BTMac",
            dependencies: ["P3BTMacCore"],
            path: "Sources/P3BTMac"
        ),
        .testTarget(
            name: "P3BTMacTests",
            dependencies: ["P3BTMacCore"],
            path: "Tests/P3BTMacTests"
        ),
    ]
)
