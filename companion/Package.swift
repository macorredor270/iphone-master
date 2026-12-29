// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "Companion",
    platforms: [.iOS("26.0")],
    products: [.library(name: "Companion", targets: ["Companion"])],
    targets: [.target(name: "Companion")]
)
