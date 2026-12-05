import assert from "node:assert/strict";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { createServer } from "node:http";
import { spawnSync } from "node:child_process";

// Exercises the existing movie transport with generated media, without game inputs/assets.
const root = await mkdtemp(join(tmpdir(), "tenchu-sound-media-"));
let browser, server;
try {
  const fixture = join(root, "sound.webm");
  const encoded = spawnSync(process.env.TENCHU_FFMPEG || "ffmpeg", [
    "-v", "error", "-f", "lavfi", "-i", "color=c=black:s=320x240:r=15:d=2",
    "-f", "lavfi", "-i", "sine=frequency=440:duration=2", "-c:v", "libvpx-vp9",
    "-deadline", "realtime", "-c:a", "libopus", "-y", fixture,
  ], { encoding: "utf8" });
  assert.equal(encoded.status, 0, encoded.stderr);
  const [media, host, recording] = await Promise.all([readFile(fixture), readFile(new URL("../crates/tenchu-pc/web/host.js", import.meta.url)), readFile(new URL("../crates/tenchu-pc/web/recording.js", import.meta.url))]);
  server = createServer((request, response) => {
    if (request.url === "/host.js") { response.setHeader("Content-Type", "text/javascript"); response.end(host); }
    else if (request.url === "/recording.js") { response.setHeader("Content-Type", "text/javascript"); response.end(recording); }
    else if (request.url === "/data/sound.webm") { response.setHeader("Content-Type", "video/webm"); response.end(media); }
    else { response.setHeader("Content-Type", "text/html"); response.end('<div id="status"></div><button id="game">Start</button>'); }
  });
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  const { chromium } = await import(pathToFileURL(process.env.PLAYWRIGHT_MODULE).href);
  browser = await chromium.launch({ headless: true, executablePath: process.env.BROWSER_EXECUTABLE || undefined, args: ["--no-sandbox", "--autoplay-policy=no-user-gesture-required"] });
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", error => errors.push(String(error)));
  await page.goto(`http://127.0.0.1:${server.address().port}`);
  await page.evaluate(async () => {
    window.host = await import("/host.js");
    window.video = host.movie_create("sound.webm");
  });
  await page.waitForFunction(() => video.decodedAudio !== undefined && video.readyState >= 2, null, { timeout: 15000 });
  const audio = await page.evaluate(() => {
    const audio = host.movie_audio(video);
    return { rate: audio.rate, length: audio.left.length, audible: audio.left.some(n => Math.abs(n) > 0.001), muted: video.muted, paused: video.paused, twice: host.movie_audio(video) === undefined };
  });
  assert.equal(audio.rate, 37800); assert(audio.length >= 37800); assert(audio.audible);
  assert(audio.muted && audio.paused && audio.twice, "Browser video must wait for the mixer and never play its own soundtrack");
  await page.evaluate(() => host.movie_start(video));
  await page.waitForFunction(() => video.currentTime > 0.15);
  const stopped = await page.evaluate(() => { host.media_pause(true); return video.currentTime; });
  await page.waitForTimeout(150);
  assert.equal(await page.evaluate(() => video.currentTime), stopped);
  await page.evaluate(() => host.media_pause(false));
  await page.waitForFunction(time => video.currentTime > time + 0.1, stopped);
  await page.evaluate(() => host.movie_close(video));
  assert(await page.evaluate(() => video.paused && video.dataset.active === "false" && video.decodedAudio === undefined));
  await page.evaluate(async () => {
    window.recording = await import("/recording.js");
    document.querySelector("button").onclick = () => {
      window.imported = recording.import_recording(".webm", 1024 * 1024);
    };
  });
  const chooser = page.waitForEvent("filechooser");
  await page.locator("button").click();
  await (await chooser).setFiles({ name: "Custom sound.webm", mimeType: "video/webm", buffer: media });
  assert.deepEqual(await page.evaluate(async () => {
    const result = await imported;
    return { name: result.name, size: result.bytes.length };
  }), { name: "Custom sound.webm", size: media.length });
  assert.deepEqual(errors, []);
  console.log("Browser movie soundtrack handoff, decode, pause/resume, cleanup and imported filenames passed.");
} finally {
  await browser?.close();
  if (server) await new Promise(resolve => server.close(resolve));
  await rm(root, { recursive: true, force: true });
}
