# Pulse Atlas on iPhone and iPad

The universal ARM64 app targets iOS and iPadOS 15 or later. It uses the same Rust simulation, bundled models, wgpu renderer and original desktop theme. Rendering runs locally on Metal. Medium is the default quality on a fresh mobile installation. Language and quality preferences live in the app sandbox.

## Touch controls

Drag to orbit, pinch to zoom and move two fingers together to pan. Tap a structure to select it. Large windows show the desktop layout. On narrow screens the top row provides anatomy, heart section, microscopy, pause, controls, settings and presentation. Tap the sliders or the selected name to open the scrollable controls. Tap the sliders again to return. The controls include simulation reset, recentering, circulation options, ECG history and the anatomical index. Tap the exit button to leave presentation mode.

## Apple Silicon Simulator

Install Xcode and an iOS Simulator runtime. Boot an iPhone or iPad in Simulator, extract the Simulator ZIP, then drag PulseAtlas.app into the simulated device. Alternatively, with one simulator booted, run these commands from the extracted directory.

```sh
xcrun simctl install booted PulseAtlas.app
xcrun simctl launch booted com.github.leoleo-fr.pulse-atlas
```

## Build on macOS

Use an Apple Silicon Mac with Xcode selected, Python 3 and stable Rust. Run from the repository root.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
bash packaging/ios/package.sh simulator
bash packaging/ios/package.sh device
```

Outputs go to `target/ios` (or `$CARGO_TARGET_DIR/ios`). The simulator ZIP and device IPA use different Apple SDKs. The default device IPA is **unsigned**. A physical iPhone or iPad needs a valid signature and provisioning profile before installation. There is no App Store or TestFlight submission.

For local development, create an explicit App ID and an Apple Development profile for your registered device. Install the matching certificate and private key in your Mac keychain. Supply these values locally and keep signing materials out of the repository.

```sh
BUNDLE_ID='com.example.pulseatlas' \
IOS_IDENTITY='Apple Development: Your Name (TEAMID)' \
IOS_PROFILE="$HOME/Downloads/PulseAtlas.mobileprovision" \
bash packaging/ios/package.sh device
```

Install the resulting signed IPA using Xcode's Devices and Simulators window. Enable Developer Mode on the device when prompted.

## Verification

The mobile workflow builds the device and simulator packages separately, launches both iPhone and iPad simulators, checks that the process stays alive, and captures screenshots. Use `PULSE_PHONE=portrait` or `PULSE_PHONE=landscape` with the repository's Vulkan capture test to check narrow layouts without Xcode. These layout tests do not verify physical device performance.
