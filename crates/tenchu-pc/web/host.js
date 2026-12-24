const cached = new Map();
let currentMovie, paused = false, decoder;
const canvas = document.createElement("canvas");
canvas.width = 320;
canvas.height = 240;
const drawing = canvas.getContext("2d", { willReadFrequently: true });
let editing = false, pasted = "";
const gameEditing = () => editing && document.activeElement?.id === "game";
document.addEventListener("keydown", event => {
  if (gameEditing() && (event.ctrlKey || event.metaKey) && event.code === "KeyV") {
    // Let the browser issue Paste before winit prevents the default key action.
    event.stopPropagation();
  }
}, true);
document.addEventListener("paste", event => {
  if (!gameEditing()) return;
  pasted = event.clipboardData?.getData("text/plain") ?? "";
  if (pasted.length > 65536) {
    pasted = "";
    status("Clipboard text exceeds 64 KiB");
  }
  event.preventDefault();
});
export function clipboard_editing(value) { editing = value; }
export function clipboard_paste() {
  const text = pasted;
  pasted = "";
  return text;
}
export function clipboard_copy(text) {
  const fallback = () => window.prompt("Copy this text:", text);
  if (navigator.clipboard?.writeText) navigator.clipboard.writeText(text).catch(fallback);
  else fallback();
}

export function graphics_backend(name, adapter) {
  document.body.dataset.renderer = name;
  document.body.dataset.adapter = adapter;
  const label = document.getElementById("graphics-info");
  label.textContent = name;
  label.title = adapter;
}

export function graphics_preference() { return document.getElementById("renderer").value; }

function media(path) {
  if (!cached.has(path)) {
    const request = fetch(path).then(response => {
      if (!response.ok) throw new Error(`${path}: HTTP ${response.status}`);
      return response.blob();
    }).catch(error => { cached.delete(path); throw error; });
    cached.set(path, request);
  }
  return cached.get(path);
}

export async function fetch_asset(path, compressed) {
  const response = await fetch(path);
  if (!response.ok) throw new Error(`${path}: HTTP ${response.status}`);
  if (!compressed) return response.arrayBuffer();
  return new Response(response.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
}

export async function fetch_artwork(paths) {
  return Promise.all(paths.map(path =>
    fetch_asset(`data/pack/${path.split("/").map(encodeURIComponent).join("/")}`, false)));
}

export async function prefetch_media(paths) {
  let next = 0, complete = 0;
  await Promise.all(Array.from({ length: Math.min(6, paths.length) }, async () => {
    while (next < paths.length) {
      await media(paths[next++]);
      status(`Preparing media in the background: ${++complete}/${paths.length}`);
    }
  }));
}

export function status(message) { document.getElementById("status").textContent = message; }
export function ready() {
  document.body.dataset.ready = "true";
  document.getElementById("welcome").hidden = true;
  document.getElementById("game").focus();
}
export function error(message) {
  document.getElementById("retry").hidden = false;
  document.getElementById("welcome").hidden = false;
  document.getElementById("message").textContent = message;
  document.body.dataset.error = message;
  console.error(message);
}
export function media_pause(value) {
  paused = value;
  if (!currentMovie) return;
  if (paused) currentMovie.pause();
  else if (currentMovie.readyState >= 2 && currentMovie.dataset.audioStarted === "true") play_movie(currentMovie);
}
function audio_context() { return decoder ??= new AudioContext({ sampleRate: 37800 }); }
export function configure_game_audio(context) {
  // CPAL reads this on every buffer for timestamps our mixer ignores. Firefox's
  // synchronous audio-device IPC can deadlock here. Scheduling uses currentTime.
  Object.defineProperty(context, "outputLatency", { value: 0 });
}
function play_movie(video) {
  audio_context().resume().catch(cause => { video.dataset.error = String(cause); });
  video.play().catch(cause => { if (video.dataset.active === "true" && cause.name !== "AbortError") video.dataset.error = String(cause); });
}
export function movie_error(video) { return video.dataset.error || video.error?.message || ""; }

export async function audio_clip(path) {
  const sound = await audio_context().decodeAudioData(await (await media(`data/${path}`)).arrayBuffer());
  return { rate: sound.sampleRate, left: sound.getChannelData(0), right: sound.getChannelData(Math.min(1, sound.numberOfChannels - 1)) };
}
export function movie_create(path) {
  const video = document.createElement("video");
  video.playsInline = true;
  video.muted = true;
  video.preload = "auto";
  video.dataset.active = "true";
  currentMovie = video;
  media(`data/${path}`).then(blob => {
    if (video.dataset.active !== "true") return;
    video.src = URL.createObjectURL(blob);
    return audio_clip(path).then(audio => {
      if (video.dataset.active === "true") video.decodedAudio = audio;
    });
  }).catch(cause => { video.dataset.error = String(cause); });
  return video;
}
export function movie_audio(video) {
  const audio = video.decodedAudio;
  video.decodedAudio = undefined;
  return audio;
}
export function movie_start(video) {
  if (video.dataset.active !== "true") return;
  video.dataset.audioStarted = "true";
  if (!paused) play_movie(video);
}
export function movie_pixels(video) {
  drawing.drawImage(video, 0, 0, 320, 240);
  return drawing.getImageData(0, 0, 320, 240).data;
}
export function movie_close(video) {
  video.dataset.active = "false";
  video.pause();
  if (video.src) URL.revokeObjectURL(video.src);
  video.removeAttribute("src");
  video.load();
  video.decodedAudio = undefined;
  if (currentMovie === video) currentMovie = undefined;
}

export function frame(tick, playing, fault) {
  document.body.dataset.tick = String(tick);
  document.body.dataset.playing = String(playing);
  document.body.dataset.fault = fault;
}

export function loading_state(ready) { document.body.dataset.assetsReady = String(ready); }
export function closed() {
  document.body.dataset.ready = "false";
  document.getElementById("welcome").hidden = false;
  document.getElementById("message").textContent = "Game closed. Your progress is saved in this browser.";
  document.querySelectorAll(".actions button").forEach(button => { button.disabled = false; });
}

export function download_frame() {
  document.getElementById("game").toBlob(blob => {
    if (!blob) { status("Screenshot capture failed"); return; }
    const url = URL.createObjectURL(blob), link = document.createElement("a");
    link.href = url;
    link.download = `tenchu-${new Date().toISOString().replaceAll(":", "-")}.png`;
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }, "image/png");
}

export function download_report(name, json) {
  const url = URL.createObjectURL(new Blob([json], {type: "application/json;charset=utf-8"}));
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export function diagnostic_platform() {
  return JSON.stringify({user_agent: navigator.userAgent, language: navigator.language,
    hardware_concurrency: navigator.hardwareConcurrency, device_pixel_ratio: devicePixelRatio});
}

let trialImport = "";
export function import_trial() {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = ".msn,.mcs";
  input.onchange = async () => {
    const file = input.files?.[0];
    if (!file) return;
    if (![7484, 8192].includes(file.size)) {
      status("Select a single .msn mission or 8 KiB .mcs memory-card block");
      return;
    }
    try {
      const bytes = new Uint8Array(await file.arrayBuffer());
      trialImport = Array.from(bytes, b => b.toString(16).padStart(2, "0")).join("");
    } catch (error) { status(`Mission import failed: ${error}`); }
  };
  input.click();
}
export function take_trial_import() {
  const value = trialImport;
  trialImport = "";
  return value;
}
export function export_trial(bytes) {
  const url = URL.createObjectURL(new Blob([bytes], {type: "application/octet-stream"}));
  const link = document.createElement("a");
  link.href = url;
  link.download = "mission.msn";
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

let textDialog, textField, editedText = "", composingText = false;
export function text_edit(value) {
  if (!textDialog) {
    textDialog = document.createElement("dialog");
    textDialog.id = "native-text-editor";
    textDialog.style.cssText = "color:#dee5ee;background:#171b21;border:1px solid #626975;border-radius:8px;padding:24px;width:min(560px,80vw);font:16px system-ui";
    const title = document.createElement("label");
    title.textContent = "Edit text";
    title.htmlFor = "native-text-value";
    textField = document.createElement("textarea");
    textField.id = "native-text-value";
    textField.rows = 4;
    textField.style.cssText = "box-sizing:border-box;width:100%;margin:12px 0;padding:10px;font:inherit;color:inherit;background:#252c36;border:1px solid #626975;resize:vertical";
    const actions = document.createElement("div");
    const finish = accepted => {
      editedText = JSON.stringify(accepted ? textField.value : null);
      textDialog.close();
      document.getElementById("game")?.focus();
    };
    for (const [label, accepted] of [["Apply", true], ["Cancel", false]]) {
      const button = document.createElement("button");
      button.textContent = label;
      button.type = "button";
      button.style.cssText = "padding:8px 18px;margin-right:8px;font:inherit";
      button.onclick = () => finish(accepted);
      actions.append(button);
    }
    textField.addEventListener("compositionstart", () => { composingText = true; });
    textField.addEventListener("compositionend", () => { composingText = false; });
    textField.addEventListener("keydown", event => {
      event.stopPropagation();
      if (event.key === "Enter" && (event.ctrlKey || event.metaKey) && !event.isComposing && !composingText) {
        event.preventDefault(); finish(true);
      }
    });
    textDialog.addEventListener("cancel", event => {
      event.preventDefault();
      if (!composingText) finish(false);
    });
    textDialog.append(title, textField, actions);
    document.body.append(textDialog);
  }
  textField.value = value;
  composingText = false;
  textDialog.showModal();
  textField.focus();
  textField.setSelectionRange(value.length, value.length);
}
export function text_result() {
  const value = editedText;
  editedText = "";
  return value;
}

export function wasm_backtrace() {
  // Never copy the URL, which may contain the user's local path or a query.
  return (new Error().stack ?? "").split("\n")
    .map(line => line.match(/wasm-function\[\d+\]:0x[0-9a-f]+/i)?.[0])
    .filter(Boolean).slice(0, 96).join("\n");
}

export function show_crash_report(data) {
  const dialog = document.createElement("dialog");
  dialog.style.cssText = "max-width:min(28em,80vw);padding:1.6em;color:#fff;background:#242424;border:1px solid #777;font:16px/1.5 system-ui";
  const heading = document.createElement("strong");
  heading.textContent = "Tenchu Native stopped unexpectedly";
  const message = document.createElement("p");
  message.textContent = "Download the report and send it to the developer with a description of what happened. It includes settings and recent gameplay inputs. Review it before sharing. Nothing has been uploaded.";
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([data.slice()], {type: "application/gzip"}));
  link.download = `tenchu-crash-${Date.now()}.json.gz`;
  link.textContent = "Download " + link.download;
  link.style.color = "#87dafa";
  dialog.append(heading, message, link);
  document.body.append(dialog);
  dialog.showModal();
}
