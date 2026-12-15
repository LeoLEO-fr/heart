# Technology Stack

**Analysis Date:** 2026-12-16

## Languages

**Primary:**
- Rust (edition 2024, workspace `resolver = "3"`) — all three crates: `anatomy`, `simulation`, `app`

**Secondary:**
- Kotlin (Gradle Kotlin DSL) — Android packaging shell: `packaging/android/build.gradle.kts`, `packaging/android/settings.gradle.kts`
- Python 3 — packaging/license collection helper: `packaging/notices.py`
- WGSL — GPU shaders: `app/src/frame.wgsl`, `app/src/scene.wgsl`, `app/src/flow.wgsl`
- Shell/Bash — packaging scripts: `packaging/ios/package.sh`, `packaging/ios/smoke.sh`, `packaging/macos/package.sh`

## Runtime

**Environment:**
- Native desktop binary (`pulse-atlas` bin); Android cdylib (`crate-type = ["cdylib", "lib"]` in `app/Cargo.toml`) and iOS static lib

**Package Manager:**
- Cargo (workspace at `Cargo.toml`)
- Lockfile: present (`Cargo.lock`, committed) — always pass `--locked`
- Android builds additionally use the Gradle wrapper (`packaging/android/gradlew`) and `cargo-ndk` 4.1.2

## Frameworks

**Core:**
- wgpu 24 (`features=["wgsl"]`, default-features off) — GPU rendering; Vulkan on non-Apple, Metal on Apple (`app/src/main.rs` backend selection)
- eframe 0.31 (`features=["wgpu","default_fonts"]` plus platform windowing) — app shell + egui UI
  - Desktop: `x11`, `wayland`
  - Android: `android-native-activity`, plus `winit` 0.30 and `tracing-android` 0.2 (logcat)
  - iOS: `raw-window-handle` 0.6, `objc2-ui-kit` 0.2.2
- egui — immediate-mode UI (`app/src/ui/mod.rs`, `panels.rs`, `widgets.rs`, `viewport.rs`, `directory.rs`, `mobile.rs`)

**Testing:**
- Cargo built-in test harness only — no test-framework dependency
  - Unit tests in `simulation/tests/model.rs`; capture tests marked `#[ignore]` in `app/src/capture.rs` ("needs a Vulkan ICD")
- Dev-dependencies for capture tests: `pollster` 0.4 (async bridging), `png` 0.17 (PNG writing)

**Build/Dev:**
- Cargo workspace with `[profile.dev] debug=0`
- `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`
- Android: cargo-ndk + Gradle (Java 21 Temurin, compileSdk 34, NDK r26)

## Key Dependencies

**Critical:**
- `anatomy` (path dep) — procedural structures, mesh, vessel graph; minimal deps (`glam`, `bytemuck`)
- `simulation` (path dep) — cardiac timing, pressure/flow, ECG; depends on `anatomy` + `tracing`
- `pulse-atlas` (app, version 0.1.9) — window/renderer/shaders/UI; depends on both

**Infrastructure:**
- glam 0.30 — vector/math types (workspace dep, all crates)
- bytemuck 1 (`derive`) — vertex buffer casting (workspace dep, all crates)
- gltf 1.4 (`utils`, default-features off) — GLB asset parsing (`app/src/exterior.rs`)
- image 0.25 (`jpeg` only, default-features off) — texture decode (`app/src/exterior.rs`)
- tracing 0.1 + tracing-subscriber 0.3 (`env-filter`) — logging (`app/src/lib.rs`, `RUST_LOG` override)

**Dependency philosophy:** minimal feature sets everywhere (`default-features=false`); all runtime assets ship inside the binary via `include_str!`/`include_bytes!` (`app/src/renderer.rs`, `app/src/exterior.rs`; assets under `app/assets/`). No runtime asset loading.

## Configuration

**Environment:**
- No .env files. Configuration comes from:
  - CLI flags (argv scan): `--verbose`, `--en`, `--el` (`app/src/config.rs`)
  - Env vars: `PULSE_CPU` (force CPU particle tracing), `RUST_LOG` (log filter override), standard wgpu `WGPU_BACKEND`
  - Android: bundled `assets/config.json` with keys `english`, `verbose`, `cpu_particles`, read through the APK asset manager
  - Persisted desktop preferences (`language`, `theme`) via `app/src/preferences.rs`
  - Test-only env vars: `SMALL`, `PULSE_PHONE`, `PULSE_THEME`, `PULSE_TEST_GREEK` (`app/src/capture.rs`)

**Build:**
- `Cargo.toml` (workspace; `default-members = ["app"]` — bare cargo commands only touch the app crate; use `--workspace`)
- `Cargo.lock` committed — keep `--locked` everywhere
- `packaging/android/build.gradle.kts` + `gradle.properties` for APK assembly
- `packaging/ios/Info.plist`, `packaging/macos/Info.plist` for bundle metadata

## Platform Requirements

**Development:**
- Rust stable toolchain (edition 2024)
- Linux dev: Vulkan driver only needed for capture tests; plain `cargo test --workspace` works without Vulkan
- Android dev: Android SDK (platform 34), NDK r26 (`26.3.11579264`), cargo-ndk, Java 21
- iOS/macOS packaging: Apple toolchain via `packaging/ios/package.sh`, `packaging/macos/package.sh`

**Production:**
- Desktop: native binary; Vulkan backend on Linux/Windows, Metal on Apple (`app/src/main.rs`)
- Android: debug APK via `cargo ndk -t arm64-v8a -t x86_64 -o packaging/android/app/src/main/jniLibs build --release --locked -p pulse-atlas --lib` + `./gradlew assembleDebug` (`.github/workflows/`)

---

*Stack analysis: 2026-12-16*