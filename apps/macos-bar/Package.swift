// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "NoTimeBar",
    platforms: [
        .macOS(.v14),
    ],
    products: [
        .executable(name: "NoTimeBarApp", targets: ["NoTimeBarRunner"]),
    ],
    targets: [
        .target(
            name: "NoTimeBarApp",
            path: "Sources/NoTimeBarApp"),
        .executableTarget(
            name: "NoTimeBarRunner",
            dependencies: ["NoTimeBarApp"],
            path: "Sources/NoTimeBarRunner"),
        .testTarget(
            name: "NoTimeBarAppTests",
            dependencies: ["NoTimeBarApp"],
            path: "Tests/NoTimeBarAppTests"),
    ])
