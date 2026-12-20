const canvas = document.querySelector("#atlas");
const overlay = document.querySelector("main");
const status = document.querySelector("#status");
const reload = document.querySelector("button");
reload.onclick = () => location.reload();

function fail(message) {
  status.textContent = message;
  overlay.hidden = false;
  overlay.setAttribute("aria-busy", "false");
  reload.hidden = false;
}

canvas.addEventListener("webglcontextlost", () =>
  fail("The graphics context was lost. Reload to restart Pulse Atlas."));
window.addEventListener("error", () =>
  fail("Pulse Atlas stopped unexpectedly. Reload to restart."));
canvas.addEventListener("contextmenu", event => event.preventDefault());

try {
  if (typeof WebAssembly === "undefined" || !window.WebGL2RenderingContext) {
    fail("Pulse Atlas requires WebAssembly and WebGL 2. Try a current browser with hardware acceleration enabled.");
  } else {
    const { default: init, start } = await import("./pulse_atlas.js");
    await init();
    status.textContent = "Preparing the 3D anatomy…";
    await start(canvas);
    if (reload.hidden) {
      overlay.hidden = true;
      canvas.focus();
    }
  }
} catch (error) {
  console.error(error);
  fail("Unable to start Pulse Atlas. Check that WebGL 2 is enabled and all app files are served over HTTP or HTTPS.");
}
