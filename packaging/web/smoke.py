"""Run against the built site with Python Playwright, Pillow and Chromium."""
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from io import BytesIO
import json
import os
from pathlib import Path
import shutil
import threading

from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright


RECIPE = json.loads((Path(__file__).resolve().parents[2] / "app/assets/interior.json").read_text())

# Observe real draws, including the number of instances submitted by the GPU
# callback. No fake clock, graphics context or test-only application hooks.
OBSERVE = """
const gl = WebGL2RenderingContext.prototype;
const draw = gl.drawElementsInstanced;
window.stats = {frames: 0, micro: false, high: false, interior: false, sections: 0};
gl.drawElementsInstanced = function(mode, count, type, offset, instances) {
    const result = draw.apply(this, arguments);
    if (instances > 1) {
        stats.frames++;
        stats.micro = instances === 132;
    }
    if (count === 800000 * 3) stats.high = true;
    if (count === recipe.closed_triangles.interior * 3) stats.interior = true;
    if (count === recipe.triangles.interior * 3) stats.sections++;
    return result;
};
"""


def exercise(browser, url, target):
    errors = []
    downloads = []
    page = browser.new_page(viewport={"width": 1280, "height": 820}, color_scheme="light")
    page.set_default_timeout(90000)
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
    page.on("request", lambda r: downloads.append(r.url) if r.url.endswith(".glb") else None)
    page.add_init_script(f"const recipe = {json.dumps(RECIPE)};\n" + OBSERVE)
    page.goto(url)
    page.wait_for_function("stats.frames >= 2")
    assert page.locator("main").is_hidden()
    assert page.evaluate("document.getElementById('atlas').getContext('webgl2') !== null")
    assert not downloads, "High assets should not be requested at startup"

    def frames(count=2):
        before = page.evaluate("stats.frames")
        page.wait_for_function("n => stats.frames >= n", arg=before + count)

    def capture(name):
        shot = page.screenshot(path=target / f"web-{name}.png")
        return Image.open(BytesIO(shot)).convert("RGB")

    def changed(first, second, box):
        difference = ImageChops.difference(first.crop(box), second.crop(box))
        return sum(difference.convert("L").histogram()[12:])

    anatomy = (230, 160, 750, 540)
    ecg = (226, 680, 918, 760)
    start = capture("anatomy")
    frames()
    running = capture("running")
    assert changed(start, running, anatomy) > 500, "Stationary anatomy"
    assert changed(start, running, ecg) > 50, "Stationary ECG"
    page.keyboard.press("Space")
    frames()
    paused = capture("pause")
    frames()
    still = capture("still")
    assert changed(paused, still, anatomy) < 10, "Pause did not stop the simulation"
    assert changed(paused, still, ecg) < 10, "ECG did not pause"
    page.mouse.move(420, 400)
    page.mouse.down()
    page.mouse.move(550, 385, steps=4)
    page.mouse.up()
    frames()
    assert changed(still, capture("orbit"), anatomy) > 5000, "Camera did not orbit"
    page.keyboard.press("Space")
    page.mouse.click(435, 40)
    page.wait_for_function("stats.micro")
    frames()
    microscopic = capture("micro")
    assert changed(start, microscopic, anatomy) > 10000
    assert changed(still, microscopic, ecg) > 50, "ECG did not resume"
    page.set_viewport_size({"width": 390, "height": 820})
    page.wait_for_function("document.getElementById('atlas').width === 390")
    frames()
    capture("portrait-micro")
    page.mouse.click(292, 25)
    frames(4)
    capture("portrait-settings")
    page.keyboard.press("Escape")
    page.set_viewport_size({"width": 1280, "height": 820})
    page.wait_for_function("document.getElementById('atlas').width === 1280")
    frames()
    page.mouse.click(285, 40)
    page.wait_for_function("!stats.micro")
    page.mouse.click(224, 613)
    page.wait_for_function("stats.high")
    assert len(downloads) == 2, downloads
    frames()
    capture("high")
    page.mouse.move(475, 352)
    page.mouse.wheel(0, -900)
    page.wait_for_function("stats.interior")
    # Open the separate study from the focused Heart preset. Exercise both
    # directions without downloading or initializing the High pair twice.
    page.mouse.click(224, 613)
    page.wait_for_function("stats.sections >= 3")
    frames(8)
    study = capture("section")
    assert changed(start, study, anatomy) > 10000
    page.mouse.click(283, 613)
    frames(8)
    assert changed(study, capture("section-focus"), anatomy) > 10000
    page.mouse.click(70, 613)
    frames(3)
    count = page.evaluate("stats.sections")
    frames()
    assert page.evaluate("stats.sections") == count
    assert len(downloads) == 2, downloads
    page.set_viewport_size({"width": 390, "height": 820})
    page.wait_for_function("document.getElementById('atlas').width === 390")
    frames()
    capture("portrait")
    page.mouse.click(326, 626)
    page.wait_for_function("previous => stats.sections >= previous + 3", arg=count)
    frames(5)
    capture("portrait-section")
    assert len(downloads) == 2, downloads
    assert not errors, errors
    assert page.locator("main").is_hidden()
    print("WebGL 2 verified animation, ECG, pause, orbit, microscopy, High, interior, section, focus and resize.")
    page.close()


def main():
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    handler = partial(SimpleHTTPRequestHandler, directory=str(target / "web"))
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server, sync_playwright() as pw:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        browser = pw.chromium.launch(
            executable_path=shutil.which("chromium") or shutil.which("google-chrome"),
            args=["--enable-unsafe-swiftshader", "--use-angle=swiftshader"],
        )
        try:
            exercise(browser, f"http://127.0.0.1:{server.server_port}/", target)
        finally:
            browser.close()
            server.shutdown()


if __name__ == "__main__":
    main()
