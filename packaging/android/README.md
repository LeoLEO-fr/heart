# Android packaging

Gradle project that packages the `pulse-atlas` cdylib into a sideloadable
debug APK. The Rust workspace itself is built by cargo; Gradle only assembles
the APK around the prebuilt native library.

## Requirements

- Rust with the `aarch64-linux-android` target (`rustup target add aarch64-linux-android`)
- `cargo-ndk` (`cargo install cargo-ndk`)
- Android SDK: platform-tools, platforms;android-34, NDK r26 (e.g. 26.3.11579264)
  - export `ANDROID_HOME` and `ANDROID_NDK_HOME` pointing at the SDK/NDK
- JDK 17–21 (Gradle 8.7 does not run on JDK 22+; on this machine:
  `export JAVA_HOME=/usr/lib/jvm/java-21-openjdk`)

## Build

Step 1 — build the native library (from the workspace root):

```sh
export ANDROID_HOME=~/Android/Sdk
export ANDROID_NDK_HOME=~/Android/Sdk/ndk/26.3.11579264
cargo ndk -t arm64-v8a -o packaging/android/app/src/main/jniLibs \
  build --release --locked -p pulse-atlas --lib
```

Note: if `~/.cargo/config.toml` sets global `rustflags` with a host CPU
target (e.g. `-C target-cpu=native`), those x86 features leak into the
aarch64 codegen and crash rustc. Override for this command:

```sh
RUSTFLAGS="-C code-model=small" cargo ndk -t arm64-v8a -o ... 
```

Step 2 — assemble the APK:

```sh
cd packaging/android
./gradlew assembleDebug
```

Output: `app/build/outputs/apk/debug/app-debug.apk` (auto-signed with the
debug keystore).

## Install & run

```sh
adb install -r packaging/android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n atlas.pulse/android.app.NativeActivity
adb logcat -s pulse_atlas   # tracing-android logs (verbose=true in config)
```

## Runtime configuration

`app/src/main/assets/config.json` is shipped inside the APK and read once at
startup (no settings UI yet):

| key            | default | meaning                          |
|----------------|---------|----------------------------------|
| `english`      | false   | UI language (false = Russian)    |
| `verbose`      | false   | trace-level logcat logging       |
| `cpu_particles`| true    | CPU particle integration (mobile-GPU-safe default) |

Edit and re-run steps 1–2 to change it. Theme is always dark on Android.

## Emulator testing (Waydroid)

Waydroid runs the APK in an LXC container sharing the host kernel — no QEMU.
Waydroid 1.6.3 is in Arch's official `extra` repo; the stock Arch `linux` /
`linux-zen` kernels ship the `rust_binder` module, so no DKMS is needed:

```sh
sudo pacman -S waydroid
sudo waydroid init                      # downloads the system image
sudo systemctl enable --now waydroid-container.service
waydroid session start
waydroid app install app-debug.apk
waydroid app launch atlas.pulse
```

Two host-specific caveats:

1. **ARM translation.** Waydroid does not emulate foreign ABIs on an x86_64
   host. The shipped APK is arm64-only, so either install casualsnek's
   translation layer (`waydroid-script-git` AUR → `waydroid-extras install
   libndk` on AMD CPUs), or build an x86_64 test variant for emulator runs:
   `rustup target add x86_64-linux-android` and repeat step 1 with
   `-t x86_64` (jniLibs then carries both ABIs).
2. **NVIDIA GPU.** Vulkan on NVIDIA under Waydroid is unreliable out of the
   box. Fallbacks, in order: software rendering via `/var/lib/waydroid/waydroid.cfg`
   with `[properties]` `ro.hardware.gralloc=default` and
   `ro.hardware.egl=swiftshader`, then `sudo waydroid upgrade --offline` and
   restart the container; or the `waydroid-nvidia-bin` AUR package (NVK +
   Rust RM backend in the container).

If Vulkan is unavailable the app fails at wgpu init; capture `adb logcat -s
pulse_atlas` (or `waydroid shell` output) as evidence. If `/dev/binder` dies
mid-session, add `psi=1` to the kernel command line.
