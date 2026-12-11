// Optional multiplayer integration checks; this is not a retail input/parity recording.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, writeFile, rm } from "node:fs/promises";
import { spawn, execFile } from "node:child_process";
import { promisify } from "node:util";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import { sceneImage } from "./browser-image.mjs";

const { chromium } = await import(pathToFileURL(process.env.PLAYWRIGHT_MODULE).href);
const base = process.env.TENCHU_WEB_URL ?? "http://127.0.0.1:44110";
const relay = process.env.TENCHU_NETWORK_RELAY ?? "ws://127.0.0.1:44111";
const output = resolve(process.env.TENCHU_WEB_CAPTURES ?? "private/network-verification");
const native = resolve(process.env.TENCHU_NETWORK_NATIVE ?? "target/release/tenchu-native");
const room = process.env.TENCHU_NETWORK_ROOM ?? `browser-${Date.now()}`;
const android = process.env.TENCHU_NETWORK_ANDROID;
const players = android ? 3 : 4;
await mkdir(output, { recursive: true });
assert(process.env.TENCHU_DISC, "Set TENCHU_DISC to your Gaisen disc");
await rm(`${output}/native.json`, { force: true });
await writeFile(`${output}/settings.json`, JSON.stringify({ pause_on_defocus: true, show_fps: true,
  navigation: { camera_relative: true }, graphics: { interpolation: true } }));
console.log(`Room ${room}: ${players} players${android ? " (including Android)" : ""}`);
const host = spawn(native, ["play", process.env.TENCHU_DISC, "--relay", relay, "--room", room, "--players", String(players), "--name", "Desktop", "--mode", process.env.TENCHU_NETWORK_MODE ?? "coop"], {
  env: { ...process.env, TENCHU_NETWORK_STATUS: `${output}/native.json`,
    TENCHU_SETTINGS: `${output}/settings.json`, TENCHU_SAVE: `${output}/progress.sav`,
    TENCHU_LAST_DISC: `${output}/disc.json` }, stdio: ["ignore", "pipe", "pipe"],
});
let nativeLog = "", hostLeft = false;
host.stdout.on("data", data => { nativeLog += data; });
host.stderr.on("data", data => { nativeLog += data; });
const browserArguments = ["--no-sandbox", "--mute-audio", "--enable-unsafe-webgpu", "--ignore-gpu-blocklist",
    ...(process.env.TENCHU_WEBGPU_SOFTWARE === "1" ? ["--use-webgpu-adapter=swiftshader"] : []),
    ...(process.platform === "linux" ? ["--ozone-platform=x11", "--enable-gpu", "--use-angle=vulkan", "--enable-features=Vulkan,VulkanFromANGLE", "--disable-vulkan-surface"] : [])];
const profile = await mkdtemp(`${output}/chromium-`);
let browser, browserProcess, browserLog = "";
const pages = [], errors = [], evidence = [];
const state = page => page.evaluate(() => JSON.parse(window.port.snapshot()));
const nativeState = async () => JSON.parse(await readFile(`${output}/native.json`, "utf8"));
const androidState = async () => JSON.parse((await promisify(execFile)(process.env.ADB ?? "adb",
  ["-s", android, "exec-out", "run-as", "org.tenchu.nativeport", "cat", "files/network-status.json"])).stdout);
const session = data => data.network?.client?.session;
async function until(check, message, timeout = 90000) {
  const deadline = Date.now() + timeout;
  while (!await check()) {
    if (!hostLeft && host.exitCode !== null) throw new Error(`Native client exited: ${nativeLog}`);
    assert(Date.now() < deadline, message);
    await new Promise(resolve => setTimeout(resolve, 100));
  }
}
async function checkpoint(label, includeAndroid = true) {
  const states = [...(hostLeft ? [] : [await nativeState()]), ...await Promise.all(pages.map(state))];
  if (android && includeAndroid) states.push(await androidState());
  for (const data of states) assert(!data.network.error && session(data)?.running, JSON.stringify(data.network));
  const frames = Object.keys(session(states[0]).checksums).map(Number).reverse();
  const frame = frames.find(frame => states.every(data => session(data).checksums[frame]));
  assert(frame > 0, "Clients must expose a shared confirmed checkpoint");
  for (const data of states) assert.equal(session(data).checksums[frame], session(states[0]).checksums[frame], `Cross-platform mismatch at ${frame}`);
  evidence.push({ label, frame, states });
  console.log(`${label}: all ${states.length} clients agree at ${frame}; ping ${states.map(s => session(s).ping_ms).join("/")} ms`);
  return states;
}
try {
  browserProcess = spawn(process.env.BROWSER_EXECUTABLE ?? chromium.executablePath(),
    [...browserArguments, "--no-first-run", "--no-default-browser-check", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "about:blank"],
    { stdio: ["ignore", "ignore", "pipe"] });
  browserProcess.stderr.on("data", data => { browserLog += data; });
  let endpoint;
  await until(async () => {
    try { const [port, path] = (await readFile(`${profile}/DevToolsActivePort`, "utf8")).trim().split("\n"); endpoint = `ws://127.0.0.1:${port}${path}`; return true; }
    catch { return false; }
  }, "Chromium did not expose its test connection", 15000);
  // The default context must have no Playwright focus/visibility overrides.
  browser = await chromium.connectOverCDP(endpoint, { noDefaults: true });
  await until(async () => { try { return (await nativeState()).network.client?.id === 0; } catch { return false; } }, "Native room did not start");
  const context = browser.contexts()[0];
  await context.addInitScript(() => {
    const settings = { pause_on_defocus: true, show_fps: true, navigation: { camera_relative: true }, graphics: { interpolation: true } };
    localStorage.setItem("tenchu-native/settings.json", JSON.stringify(Array.from(new TextEncoder().encode(JSON.stringify(settings)))));
  });
  for (let i = 0; i < (android ? 1 : 3); i++) {
    const page = await context.newPage();
    await page.setViewportSize({ width: 1100, height: 740 });
    pages.push(page);
    page.on("pageerror", error => { errors.push(String(error)); console.error(error); });
    page.on("console", message => { if (message.type() === "error") { errors.push(message.text()); console.error(message.text()); } });
    await page.goto(`${base}/?renderer=${process.env.TENCHU_WEBGL === "1" ? "webgl2" : "webgpu"}&relay=${encodeURIComponent(relay)}&room=${room}&name=Browser${i+1}`);
    await page.click("#quick");
    await page.waitForFunction(() => document.body.dataset.ready === "true", null, { timeout: 90000 });
    await page.evaluate(async () => { window.port = await import("./pkg/tenchu_pc.js"); });
    console.log(`Browser ${i + 1} loaded`);
  }
  await until(async () => (await Promise.all(pages.map(state))).every(data => session(data)?.confirmed > 120), "Browser clients did not synchronize");
  await checkpoint("initial");
  if (android) {
    // The verification AVD uses a 1280x720 landscape display.
    const before = await androidState();
    await promisify(execFile)(process.env.ADB ?? "adb", ["-s", android, "shell", "input", "swipe", "142", "570", "142", "485", "1200"]);
    await pages[0].waitForTimeout(500);
    const after = await androidState();
    assert.notDeepEqual(after.position, before.position, "Android touch controls must move the local player");
    await checkpoint("Android touch movement");
  }
  for (const [i, page] of pages.entries()) {
    await page.bringToFront();
    await page.locator("#game").click();
    const before = await state(page);
    await page.keyboard.down("w"); await page.waitForTimeout(750); await page.keyboard.up("w");
    await page.keyboard.down("Space"); await page.waitForTimeout(120); await page.keyboard.up("Space");
    await page.keyboard.down("j"); await page.waitForTimeout(120); await page.keyboard.up("j");
    await page.waitForTimeout(1000);
    const after = await state(page);
    assert.notDeepEqual(after.position, before.position, `Browser player ${i + 1} must move`);
    assert.equal(after.network.client.slot, i + 1);
    const png = await page.screenshot({ path: `${output}/player-${i + 1}.png` });
    assert((await page.evaluate(sceneImage, png.toString("base64"))).colors > 64);
  }
  await checkpoint("independent controls");
  console.log("Checking room panel");
  const active = pages.at(-1);
  await active.keyboard.press("F1");
  const menuTick = (await state(active)).tick;
  await active.waitForTimeout(2200);
  assert((await state(active)).tick > menuTick + 40, "A room menu must not pause the mission");
  await active.screenshot({ path: `${output}/room-menu.png` });
  await active.keyboard.press("Escape");
  console.log("Checking room chat");
  await active.keyboard.press("Enter");
  await active.waitForTimeout(200);
  await active.locator("#native-text-editor").waitFor({ state: "visible" });
  const ime = await context.newCDPSession(active);
  await ime.send("Input.imeSetComposition", { text: "にんじゃ", selectionStart: 4, selectionEnd: 4 });
  await active.keyboard.press("Enter");
  assert(await active.locator("#native-text-editor").isVisible(), "IME confirmation must not close or send chat");
  await ime.send("Input.insertText", { text: "忍者" });
  const greeting = "忍者 · 你好 · 안녕하세요 · café 🥷 " + "Unicode chat travels together. ".repeat(20).trimEnd();
  assert(Buffer.byteLength(greeting, "utf8") > 240 && Buffer.byteLength(greeting, "utf8") <= 1024);
  await active.locator("#native-text-value").fill(greeting);
  await active.getByRole("button", { name: "Apply", exact: true }).click();
  await active.waitForTimeout(250);
  assert(!(await nativeState()).network.client.history.some(entry => entry.text === greeting), "Applying native text must not send it");
  await active.keyboard.press("Enter");
  await until(async () => (await nativeState()).network.client.history.some(entry => entry.text === greeting), "Browser chat did not reach the native player");
  assert((await nativeState()).network.client.history.find(entry => entry.text === greeting).utc_ms > 1700000000000);
  await active.locator("#native-text-editor").waitFor({ state: "visible" });
  await active.getByRole("button", { name: "Cancel", exact: true }).click();
  await active.screenshot({ path: `${output}/chat-panel.png` });
  await active.keyboard.press("F1");
  console.log("Minimizing browser windows");
  const unfocusedContext = await browser.newContext();
  const hidden = await unfocusedContext.newPage();
  await hidden.goto("about:blank"); await hidden.bringToFront();
  const windows = [];
  for (const page of pages) {
    const cdp = await context.newCDPSession(page);
    // Playwright normally emulates a visible, focused page even when minimized.
    await cdp.send("Emulation.setFocusEmulationEnabled", { enabled: false });
    const { windowId } = await cdp.send("Browser.getWindowForTarget");
    await cdp.send("Browser.setWindowBounds", { windowId, bounds: { windowState: "minimized" } });
    windows.push({ cdp, windowId });
  }
  await hidden.bringToFront();
  console.log("Background windows", windows.map(w => w.windowId), await Promise.all(pages.map(page => page.evaluate(() => ({ hidden: document.hidden, state: document.visibilityState, focused: document.hasFocus() })))));
  await until(async () => (await Promise.all(pages.map(page => page.evaluate(() => document.hidden)))).every(Boolean), "Game tabs did not become hidden", 10000);
  const before = await checkpoint("hidden start");
  await hidden.waitForTimeout(65000);
  const after = await checkpoint("hidden for 65 seconds");
  for (let i = 0; i < after.length; i++) {
    assert(session(after[i]).frame - session(before[i]).frame > 1700, "Unfocused clients must retain nominal simulation cadence");
    assert(session(after[i]).prediction_stalls - session(before[i]).prediction_stalls < 10, "Hidden tabs must not repeatedly stall the room");
  }
  assert.equal(after[0].focused, false, "The native window must also be unfocused");
  const lastWindow = windows.at(-1);
  await lastWindow.cdp.send("Browser.setWindowBounds", { windowId: lastWindow.windowId, bounds: { windowState: "normal" } });
  await active.bringToFront(); await active.waitForTimeout(1000);
  await active.screenshot({ path: `${output}/after-hidden.png` });
  if (android) {
    const adb = promisify(execFile);
    const png = (await adb(process.env.ADB ?? "adb", ["-s", android, "exec-out", "screencap", "-p"],
      { encoding: "buffer", maxBuffer: 32 * 1024 * 1024 })).stdout;
    await writeFile(`${output}/android-playing.png`, png);
    await adb(process.env.ADB ?? "adb", ["-s", android, "shell", "input", "keyevent", "3"]);
    await until(async () => session(await nativeState()).disconnected.includes(2)
      && session(await state(active)).disconnected.includes(2), "Android suspension did not leave the room");
    await active.waitForTimeout(3000);
    const remaining = await checkpoint("Android suspended; other clients continue", false);
    assert(session(remaining[0]).frame > session(after[0]).frame + 60);
  }
  console.log("Checking creator departure");
  const departedFrame = session(await state(active)).frame;
  hostLeft = true;
  host.kill("SIGTERM");
  await until(async () => (await Promise.all(pages.map(state))).every(data => session(data)?.disconnected.includes(0) && session(data).confirmed > departedFrame + 90), "Remaining clients did not continue after the creator left");
  await checkpoint("Creator left; remaining clients continue", false);
  await active.screenshot({ path: `${output}/creator-left.png` });
  assert.deepEqual(errors, []);
} finally {
  const finalStates = await Promise.all(pages.map(page => state(page).catch(error => ({ error: String(error) }))));
  await writeFile(`${output}/final-states.json`, JSON.stringify(finalStates, null, 2));
  await writeFile(`${output}/browser-evidence.json`, JSON.stringify({ evidence, errors }, null, 2));
  await writeFile(`${output}/native.log`, nativeLog);
  await writeFile(`${output}/chromium.log`, browserLog);
  await browser?.close();
  browserProcess?.kill("SIGTERM");
  host.kill("SIGTERM");
  if (browserProcess && browserProcess.exitCode === null) await new Promise(resolve => browserProcess.once("exit", resolve));
  await rm(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
}
