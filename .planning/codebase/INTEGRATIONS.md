# External Integrations

**Analysis Date:** 2026-12-16

## APIs & External Services

**None.** Pulse Atlas is a fully offline simulator — no external HTTP APIs, SDKs, or cloud services are referenced anywhere in the crates (`anatomy/`, `simulation/`, `app/`). All geometry, textures, and fonts ship inside the binary via `include_bytes!`/`include_str!` (`app/src/exterior.rs`, `app/src/renderer.rs`; assets under `app/assets/`).

## Data Storage

**Databases:**
- None. No database client, ORM, or connection strings exist.

**File Storage:**
- Local filesystem only, one-way: OBJ export from `anatomy/examples/export.rs` writes to `target/atlas/` for Blender import (never reads back).
- Desktop preference persistence (`app/src/preferences.rs`) reads/writes local `language` and `theme` preference files.
- Android config is read-only from APK assets (`assets/config.json` via `AndroidApp::asset_manager`, `app/src/config.rs`).

**Caching:**
- None.

## Authentication & Identity

**Auth Provider:**
- None — no user accounts, no auth flow of any kind.

## Monitoring & Observability

**Error Tracking:**
- None (no Sentry or similar).

**Logs:**
- `tracing` 0.1 + `tracing-subscriber` 0.3 with env-filter (`app/src/lib.rs`, `app/src/main.rs`)
  - Default: info/warnings to terminal; `--verbose` enables everything; `RUST_LOG` overrides both
  - Android: `tracing-android` 0.2 routes logs to logcat

## CI/CD & Deployment

**Hosting:**
- None — distributed as native binary / APK / platform bundle; GPL-3.0-only (`LICENSE`, workspace license)

**CI Pipeline:**
- GitHub Actions (`.github/workflows/`):
  - `ci.yml` — push/PR to main: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`
  - Android APK workflow — rust-toolchain with `aarch64-linux-android`/`x86_64-linux-android` targets, `cargo-ndk` 4.1.2, NDK 26.3.11579264, Java 21 (Temurin), SDK platform 34, then `./gradlew assembleDebug` under `packaging/android`; uploads `android-apk` artifact
  - Release workflow — tag-triggered (`v*`) releases

**Platform packaging (manual scripts):**
- iOS: `packaging/ios/package.sh`, `packaging/ios/smoke.sh`
- macOS: `packaging/macos/package.sh` (`PulseAtlas.icns`)
- License/credits collection: `packaging/notices.py` (Python, runs `cargo metadata --locked`)

## Environment Configuration

**Required env vars:**
- None required for the app itself. Development-time knobs: `PULSE_CPU`, `WGPU_BACKEND` (troubleshooting), `SMALL`, `PULSE_PHONE`, `PULSE_THEME`, `PULSE_TEST_GREEK` (capture tests). CI-time: `ANDROID_HOME`/`ANDROID_NDK_HOME` set by the APK workflow.

**Secrets location:**
- No secrets. No `.env` files present.

## Webhooks & Callbacks

**Incoming:**
- None.

**Outgoing:**
- None.

## Notable Platform Bridges (not services, but integration points)

- **Vulkan/Metal backends:** selected in `app/src/main.rs` — Vulkan on non-Apple, Metal on Apple (`target_vendor = "apple"`), with `.with_env()` allowing `WGPU_BACKEND` override.
- **GPU shaders:** compiled at build time by concatenating `app/src/frame.wgsl` with `scene.wgsl` and `flow.wgsl` (`app/src/renderer.rs`) — edits to the prelude affect both passes.
- **Blender:** one-way OBJ export (`anatomy/examples/export.rs`), documented in `README.md`.

---

*Integration audit: 2026-12-16*