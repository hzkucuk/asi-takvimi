// swift-tools-version:5.9
import PackageDescription

let package = Package(
  name: "tauri-plugin-asi-native",
  platforms: [
    .macOS(.v10_13),
    .iOS(.v17),
  ],
  products: [
    .library(
      name: "tauri-plugin-asi-native",
      type: .static,
      targets: ["tauri-plugin-asi-native"])
  ],
  dependencies: [
    .package(name: "Tauri", path: "../.tauri/tauri-api")
  ],
  targets: [
    .target(
      name: "tauri-plugin-asi-native",
      dependencies: [
        .byName(name: "Tauri")
      ],
      path: "Sources")
  ]
)
