// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathPhysStats",
    products: [
        .library(name: "RiceMathPhysStats", targets: ["RiceMathPhysStats"]),
        .executable(name: "RiceMathPhysStatsExample", targets: ["RiceMathPhysStatsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathPhysStats", path: "Sources/CRiceMathPhysStats"),
        .target(name: "RiceMathPhysStats", dependencies: ["CRiceMathPhysStats"]),
        .executableTarget(
            name: "RiceMathPhysStatsExample",
            dependencies: ["RiceMathPhysStats"]
        ),
        .testTarget(
            name: "RiceMathPhysStatsTests",
            dependencies: ["RiceMathPhysStats"],
            path: "tests/RiceMathPhysStatsTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
