// swift-tools-version: 6.0
import PackageDescription

var products: [Product] = [
    .library(name: "NoTimeBarCore", targets: ["NoTimeBarCore"]),
]

var targets: [Target] = [
    .target(
        name: "NoTimeBarCore",
        path: "Sources/NoTimeBarCore"),
    .testTarget(
        name: "NoTimeBarCoreTests",
        dependencies: ["NoTimeBarCore"],
        path: "Tests/NoTimeBarCoreTests"),
]

#if os(macOS)
products.append(.executable(name: "NoTimeBarApp", targets: ["NoTimeBarRunner"]))
targets.append(contentsOf: [
    .target(
        name: "NoTimeBarApp",
        dependencies: ["NoTimeBarCore"],
        path: "Sources/NoTimeBarApp"),
    .executableTarget(
        name: "NoTimeBarRunner",
        dependencies: ["NoTimeBarApp"],
        path: "Sources/NoTimeBarRunner"),
])
#endif

let package = Package(
    name: "NoTimeBar",
    platforms: [
        .macOS(.v14),
    ],
    products: products,
    targets: targets)
