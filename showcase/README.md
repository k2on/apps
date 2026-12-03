# showcase

The shared components on their own, one app per phone, for the docs'
captures (`docs/site`, `.github/workflows/screens.yaml`). Neither has any
app's code in it, nor ArkDB's kernel: each is the shared components and a
screen that draws one shot of them by name.

Both compile ArkUI against the standard theme's tokens, which are written
first and never committed (an app's are written by its prebuild):

```
cargo run --manifest-path rust/Cargo.toml -p ark-ui-gen --bin ark-theme -- library showcase/.theme
```

- `android/` — a Gradle project compiling arkui (`ui/kotlin`, the
  sources harken and money compile too) and `Showcase.kt`. `gradle -p showcase/android
  :app:assembleDebug`; open a shot with
  `adb shell am start -n dev.arkui.showcase/.ShowcaseActivity --es shot lists`.
- `ios/` — an XcodeGen project over ArkUI for SwiftUI (`ui/swift`).
  `xcodegen generate`, build for the simulator, and launch with
  `xcrun simctl launch booted dev.arkui.showcase -showcase art`.

A shot's id is the docs' (`docs/site/src/components.rs`), which also says
which phones it is taken on.
