# Pulse Atlas in a browser

The WebAssembly build runs the Rust simulator, egui controls and 3D scene on a WebGL 2 canvas. WebGL 2 has no compute shaders, so the existing Rust tracer advances cells on the CPU. The GPU renders the indexed meshes and cell instances using the shared wgpu shaders. The web canvas uses a single sample per pixel. Native builds keep their original backends and 4× MSAA.

## Run the release

1. Download **Pulse-Atlas-web.zip** and extract it into a folder.
2. Open a terminal in that folder and run `python3 -m http.server 8000 --bind 127.0.0.1` with Python 3.
3. Visit [http://localhost:8000/](http://localhost:8000/) in a browser with WebAssembly and WebGL 2 enabled. Keep the server running while you explore. Opening the HTML directly via `file://` can block modules and downloads.

The initial language is Russian. Open the sliders icon beside Pause and choose **Язык → English** or **Ελληνικά**. The app stores language, theme and quality under `pulse-atlas.*` in the current site's local storage. With storage disabled these changes last for the current session.

Drag to orbit, right-drag to pan and scroll to zoom. Touchscreens support one-finger orbit and two-finger pan and zoom. Click a vessel to select it, double-click to focus, and switch to Microscopy to inspect cell motion. Space pauses or resumes. F toggles presentation mode and Escape exits it.

## Build from source

Use current stable Rust, Python 3.11+ and the wasm-bindgen CLI version from Cargo.lock. Run these commands from the workspace root.

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.130
python3 packaging/web/build.py
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/web
```

The build produces `target/web/` and `target/Pulse-Atlas-web.zip`. If you set `CARGO_TARGET_DIR`, both paths use that directory instead of `target`. The packaging script also builds the high-detail GLB material and sets the asset integrity hashes before compiling. Run it after changing assets.

## Host the files

Serve the entire extracted folder over HTTP or HTTPS. All URLs are relative, so a subdirectory works. Configure `.wasm` as `application/wasm` and `.js` as JavaScript. Enable gzip or Brotli for WebAssembly. Publish all files together and refresh caches after an update. No application server, external CDN, WebGPU, cross-origin isolation or simulation API is required.

Low and Medium are embedded. Medium is the initial level. High and the desktop-layout Heart preset download the 800,000-triangle exterior and the fitted interior with the original cutaway maps. Medium remains active during transfer. Choose **Heart** and then **Heart section** in the same position to enter the cutaway. Select a chamber or valve and choose **Focus**. Choose **Heart** to return to the intact model. If a file is missing or fails the build's integrity check, restore the matching GLBs and press Retry. The app keeps the downloaded pair for the page lifetime and uploads the interior when needed. On devices limited to textures smaller than 4096 pixels, High uses the 1K maps. High needs substantially more memory and can briefly pause during mesh and texture decoding.

## Verify the browser build

With Python Playwright, Pillow and Chromium installed, run `python3 packaging/web/smoke.py` from the workspace root after building. If there is no system Chromium or Chrome, run `python3 -m playwright install chromium` first. The test starts a temporary loopback HTTP server, exercises the packaged app headlessly and writes captures to the target directory. SwiftShader provides WebGL 2 on CPU-only machines, so this test checks functionality rather than hardware performance.
