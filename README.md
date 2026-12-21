<!-- generated-by: gsd-doc-writer -->
# Pulse Atlas

An educational simulator of pulmonary and systemic circulation for native devices and browsers. The same Rust simulation, WGSL shaders and egui interface run through wgpu on Metal, Vulkan or WebGL 2. Native builds embed all geometry and shaders for offline use. The schematic anatomy, hemodynamics, and synthetic ECG are intended for teaching. They have no clinical or diagnostic use.

![Pulse Atlas anatomy, heart section, microscopy and pulmonary circulation](docs/Preview.png)

## Browser

Extract **Pulse-Atlas-web.zip** from the combined release. In the extracted folder, run `python3 -m http.server 8000 --bind 127.0.0.1` and open [localhost:8000](http://localhost:8000/). Use a browser with WebAssembly and WebGL 2 enabled. A static HTTP server delivers the files and all simulation runs locally in the browser.

The [browser guide](packaging/web/README.md) covers building from source, publishing under a subdirectory, controls, hardware requirements and tests.

## iPhone and iPad

[Mobile builds and installation](packaging/ios/README.md) cover iOS and iPadOS 15+, touch controls, Apple Silicon Simulator and device signing. The device IPA requires Apple signing.

## Launch

On first launch the interface opens in Russian. Click the sliders beside Pause, then choose **Язык → Ελληνικά** or **English**. The app saves your choice. Use `--el` or `--en` to start the current session in Greek or English. Add `--verbose` to log everything to the terminal (debug and trace); without it, only normal info and warnings are shown. The standard `RUST_LOG` variable overrides both.

Για ελληνικά, πατήστε το εικονίδιο με τα ρυθμιστικά δίπλα στην παύση και επιλέξτε **Язык → Ελληνικά**. Στην **Τομή καρδιάς**, επιλέξτε μεσαία ή υψηλή ποιότητα γραφικών για το μοντέλο Grab3D.

Язык и качество графики можно изменить в настройках. Нажмите кнопку с ползунками слева от кнопки паузы.

### macOS on Apple Silicon

Open the ARM64 DMG and drag **Pulse Atlas** into **Applications**. The app uses Metal and targets macOS 11 or later. This build is ad hoc signed and has no Apple notarization. macOS may block it on first launch. Verify the checksum and source before deciding whether to open it.

To package locally on an Apple Silicon Mac with Rust and Xcode command line tools, run `bash packaging/macos/package.sh /path/to/THIRD-PARTY.txt` from the repository root with the dependency notices from the release.

### Linux


The prebuilt **Linux x86-64** executable requires glibc 2.39 or newer, a graphical X11 or Wayland session, libxkbcommon, the Vulkan loader, and a working Vulkan driver. Extract the archive and run `./pulse-atlas`. If needed, use `chmod +x pulse-atlas` first. The app expects an adapter capable of 4× MSAA and a depth attachment. Development and testing used stable Rust 1.100.1. On a system with an older glibc, build locally.

From the workspace root with stable Rust, Cargo, a C linker, and desktop graphics drivers installed, run

```sh
cargo run --release --locked
```

Cargo fetches dependencies on the first build. The native app runs locally without a server or runtime asset downloads. Metal is the default backend on macOS and Vulkan is the default on Linux. The standard wgpu environment override `WGPU_BACKEND` is honored for troubleshooting. Set `PULSE_CPU=1` to test CPU particle updates while keeping the wgpu renderer. Software Vulkan is suitable for testing but can be slow.

## Settings

Click the sliders button immediately to the left of Pause, then choose **Language** (**Язык**) or **Graphics quality** (**Качество графики**). Changes apply when the renderer loads the selected meshes. Switching may briefly pause drawing. Camera position, blood particles and physiology are preserved.

| Level | Heart in close views | Blood vessels |
| --- | --- | --- |
| Low · Низкий | Original procedural heart, no Grab3D decoding | Original network |
| Medium · Средний | 56,000 exterior and 111,999 section triangles, 1K maps | Original network |
| High · Высокий | 800,000 exterior and 799,999 section triangles, 4K maps | Detailed arteries, veins and capillaries with textured walls and arterial pulsation |

![Low, Medium and High from left to right](docs/Realism.jpg)

In the browser, Medium is the default and High loads extra assets on demand. On desktop, CPU rendering or up to two available CPU threads selects Low. Three or four threads select Medium. Other machines start on High. This is a heuristic. Your selection overrides it. Preferences are stored in `~/Library/Application Support/pulse-atlas/` on macOS and `$XDG_CONFIG_HOME/pulse-atlas/` (normally `~/.config/pulse-atlas/`) on Linux. The files are `language`, `theme` and `realism`. Delete `realism` to restore automatic quality selection. All levels share the circulation paths, cardiac timing and microscopy.

## Explore

1. **Anatomy** opens on the thorax in anterior view. The patient's right is on the viewer's left. Choose Full body, Thorax, or Heart, or drag to orbit, right/middle-drag to pan and scroll to zoom. The target button recenters. The callout button hides labels.
2. Click a vessel, organ or label to inspect it. Double-click to focus. Open the selected name under **Anatomy** to search the complete list. Try `left radial`, `LAD` or `vena portae`. Use **Blood enters from** and **Blood flows to** to step along the connections. The side panel scrolls on short displays.
3. **Systemic** or **Pulmonary** emphasizes a circuit. **Isolate** hides the other circuit. **Combined** restores both. **Follow flow** starts a tracer in the selected vessel and tracks it through both loops. Drag to stop following.
4. Choose **Heart** and then **Heart section** in the same position. Select a chamber or valve and press **Focus** for a close-up. Choose **Heart section** again to recenter or **Heart** to return to the intact exterior. Turn off **Cells** for a clearer view of the lining and supporting cords. Slow time to compare valve motion with the ECG.
5. Select a vessel and choose **Microscopy**. The cutaway uses its oxygen state, velocity profile, and diameter multiplier. The arrow shows the projected downstream direction. Try Alveolar capillaries and Tissue capillaries to compare oxygen gain and loss. Locate vessel returns to the anatomical location.
6. **More** reveals linked controls and reference pressures. Adjusting cardiac output changes stroke volume at the current heart rate. Adjusting velocity changes vessel caliber. The circular arrow resets physiology and particles. Space pauses or resumes. F toggles presentation mode and Escape exits presentation or tracking.
7. Choose 3, 5 or 8 seconds of ECG history. Hover over the chart for wave definitions. ECG amplitude is normalized.

See [MODEL.md](MODEL.md) for formulas, parameter limits, validation, and simplifying assumptions.

## Workspace

| Path | Responsibility |
| --- | --- |
| anatomy/src | Named structures, directed paths, reference surfaces, vessel tubes, cutaway and cell geometry |
| simulation/src | Cardiac timing, pressure and flow relationships, ECG buffer and reference cell integrator |
| app/src | Window, device, shaders, camera, UI, draw passes and offscreen integration test |
| anatomy/examples/export.rs | Blender-compatible export of resting meshes |

The macro renderer stores indexed meshes and cell buffers on the device. It builds vessel resolutions on first use and reuses the meshes when switching between Low and Medium. Software rendering at those levels only builds the coarse network. The first zoom across a resolution threshold may briefly pause drawing. A compute dispatch updates one entry per tracer before the instanced draw. The CPU integrates a single guide for camera tracking without GPU readback. The fallback handles limited storage/compute capabilities. Microscopic cells use analytic vertex animation. Only the integration test copies GPU state back for comparison.

### Measuring blood flow performance

Each route references shared segment geometry using 32-bit indices. The current atlas stores 50,639 distinct segment records for 546,933 route steps. Together these arrays use 5,428,628 bytes of payload on the CPU and the same on compute-capable GPUs. The compute path needs three storage bindings. Devices with fewer use CPU particle updates.

Run `cargo run --release --locked -p simulation --example performance` to measure flow initialization and 600 CPU simulation steps with 9,244 particles. It prints a checksum of the final particle state for comparisons on the same platform. These timings exclude rendering and asset loading.

## Grab3D heart

On High, choose **Анатомия → Сердце** (Anatomy → Heart) for the textured 800,000-triangle [Grab3D exterior](app/assets/README.md). The shader animates the surface in sync with the simulation. The full-body view uses a reduced mesh. **Разрез сердца** (Heart section / Τομή καρδιάς) uses a [registered derivative](app/assets/README.md) of the Grab3D Human Heart Cutaway with deeper chambers, contact shadows and tissue-specific valve motion on Medium and High. Low retains the original procedural cutaway. Switching between anatomy and the cutaway can briefly pause drawing while the selected mesh and textures load.

![High realism Grab3D cutaway](docs/HeartSection.jpg)

## Vessel names and connections

The [vessel glossary](anatomy/src/vessels.tsv) pairs English names with Latin, Russian and Greek terms. The atlas distinguishes the patient's right and left, numbered intercostal spaces, finger and toe numbers (I–V), lung segments (S1–S10) and kidney territories. A number prefixed with `#` identifies a modeled subdivision or one of several examples in the same bed. Microvessels have descriptive labels based on the feeding artery.

For a guided tour, select **Jejunal veins**, then follow **Blood flows to** through the superior mesenteric vein, hepatic portal vein and liver sinusoids. Continue through the hepatic vein and inferior vena cava to the right atrium. For another two-bed route, search for **Afferent arteriole** in a kidney.

To export a table of every vessel, chamber and valve with its immediate upstream and downstream connections, run

```sh
cargo run --locked -p anatomy --example catalog > circulation.csv
```

Connection columns contain space-separated IDs within this export. The IDs can change between builds. [Model notes](MODEL.md) describe coverage and simplifications.

## Blender

Open `app/assets/human-heart.glb` directly in Blender for the textured exterior. The OBJ export below contains the original schematic anatomy.

```sh
cargo run --locked -p anatomy --example export
```

Import the resulting Wavefront files from `target/atlas/` with Blender's OBJ importer. Keep `atlas.mtl` beside the files. Use Y up, negative Z forward and scale 0.01 for the centimeter-scale body and heart. Import the heart section separately from the intact body. The cell and lumen are separate illustrative local spaces. Enable split by group if desired. Materials are approximate. The exported vessel walls share triangles at branch points. The nine openings into the heart and the section planes remain open. Nearby structures can intersect. They are unsuitable for 3D printing or fluid meshing without additional processing. This is a one-way mesh export. The procedural Rust sources define the animated structures, graph connectivity and motion anchors.

## Verification

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo test --locked capture -- --ignored --nocapture
SMALL=1 PULSE_CPU=1 cargo test --locked capture -- --ignored
SMALL=1 PULSE_JOINTS=1 cargo test --locked capture -- --ignored
```

The last three commands require a Vulkan driver but no window server. They render the actual egui callbacks into textures under `target/`, drive the view tabs, full-body preset, pulmonary isolation, heart-rate slider, pause, all three realism levels and the settings window, and check the UI state. On compute adapters the test compares positions and oxygenation against CPU integration. The first two capture runs overwrite the same eleven PNGs. The junction run saves seven close-ups and checks the red and blue walls at the right shoulder in all three realism levels. The explicit test commands are separate so the ordinary test suite also works on build machines without Vulkan.

## License

This project is licensed under the GNU General Public License v3.0 only (GPL-3.0-only). See [LICENSE](LICENSE) for the full text.

## Automatic releases

Every push to `main` and every `v*` tag runs [Pulse Atlas releases](.github/workflows/continuous-release.yml).
One [GitHub release](https://github.com/LeoLEO-fr/heart/releases/latest) contains all platforms from the same commit.

| Platform | Download |
| --- | --- |
| [Android](packaging/android/README.md) | Debug-signed APK with ARM64 and x86-64 libraries |
| [iOS and iPadOS](packaging/ios/README.md) | Unsigned device IPA and Apple Silicon Simulator ZIP |
| Windows | x86-64 and ARM64 executables |
| Linux | x86-64 and ARM64 tar.gz archives |
| macOS | Apple Silicon DMG, plus an Intel archive on version tags |

Builds use the tag `build-<run number>-<short commit>` or the pushed version tag.
Publishing waits for every package and both Apple simulator launch checks.
Retry failed jobs from Actions. Rerunning the same workflow run updates its release.
The release also includes iPhone and iPad screenshots and one SHA256SUMS file for the application packages.

On Linux, extract the archive and run `./pulse-atlas`. On macOS, open the DMG
and drag Pulse Atlas into Applications. The app is signed ad hoc and has no
Apple notarization. To verify all downloaded packages together, run
`sha256sum -c SHA256SUMS` (macOS uses `shasum -a 256 -c SHA256SUMS`).
