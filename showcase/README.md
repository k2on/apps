# showcase

The shared components on their own, one app per phone, for the docs'
captures (`docs/site`, `.github/workflows/screens.yaml`). Neither has any
app's code in it, nor ArkDB's kernel: each is the shared components and a
screen that draws one shot of them by name.

Both compile ArkUI against the standard theme's tokens, which are written
first and never committed: the showcase is no Ark app and has no generator,
so it takes money's (the same tokens every app's ArkUI has):

```
nix build .#money-ui -o result-ui && cp -r --no-preserve=mode result-ui/theme showcase/.theme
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
