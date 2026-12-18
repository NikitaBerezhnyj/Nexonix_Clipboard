const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const search = document.getElementById("search");
const list = document.getElementById("clip-list");
const empty = document.getElementById("empty");
const emptyTitle = document.getElementById("empty-title");
const emptySub = document.getElementById("empty-sub");

const historyView = document.getElementById("history");
const settingsView = document.getElementById("settings");
const hotkeyButton = document.getElementById("hotkey");
const hotkeyError = document.getElementById("hotkey-error");
const settingsError = document.getElementById("settings-error");
const limitInput = document.getElementById("limit");
const autostartInput = document.getElementById("autostart");

let clips = [];
let settings = null;
let hotkey = "";
let recording = false;
let selected = 0;
let seq = 0;

function previewNode(content) {
  const el = document.createElement("div");
  el.className = "preview";
  switch (content.kind) {
    case "text":
      el.textContent = content.text;
      break;
    case "html":
      el.textContent = content.text;
      break;
    case "files":
      el.classList.add("files");
      el.textContent = content.paths.map((p) => p.split(/[\\/]/).pop()).join(", ");
      break;
    case "image": {
      const img = document.createElement("img");
      img.alt = "Image";
      img.src = "data:image/png;base64," + toBase64(content.png);
      el.appendChild(img);
      break;
    }
  }
  return el;
}

function toBase64(bytes) {
  let bin = "";
  for (let i = 0; i < bytes.length; i += 0x8000) {
    bin += String.fromCharCode.apply(null, bytes.slice(i, i + 0x8000));
  }
  return btoa(bin);
}

const ICONS = {
  pin: '<path d="M12 17v5M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/>',
  delete: '<path d="M18 6 6 18M6 6l12 12"/>',
};

function actionButton(cls, label, handler) {
  const b = document.createElement("button");
  b.className = cls;
  b.type = "button";
  b.tabIndex = -1;
  b.title = label;
  b.setAttribute("aria-label", label);
  b.innerHTML = `<svg class="icon" viewBox="0 0 24 24" aria-hidden="true">${ICONS[cls]}</svg>`;
  b.addEventListener("click", (e) => {
    e.stopPropagation();
    handler();
  });
  return b;
}

function render() {
  list.replaceChildren();
  clips.forEach((clip, i) => {
    const li = document.createElement("li");
    li.className = "clip" + (clip.pinned ? " pinned" : "");
    li.setAttribute("role", "option");
    li.appendChild(previewNode(clip.content));
    const actions = document.createElement("div");
    actions.className = "actions";
    actions.append(
      actionButton("pin", clip.pinned ? "Unpin" : "Pin", () => togglePin(clip.id)),
      actionButton("delete", "Delete", () => remove(clip.id)),
    );
    li.appendChild(actions);
    li.addEventListener("click", () => copy(clip.id));
    li.addEventListener("mousemove", () => select(i, false));
    list.appendChild(li);
  });
  empty.hidden = clips.length > 0;
  const searching = search.value.trim() !== "";
  emptyTitle.textContent = searching ? "No matches" : "Nothing copied yet";
  emptySub.textContent = searching ? "Try a different search" : "Copy something and it appears here";
  select(Math.min(selected, clips.length - 1), true);
}

function select(i, scroll) {
  selected = Math.max(i, 0);
  [...list.children].forEach((li, j) => {
    li.classList.toggle("selected", j === selected);
    li.setAttribute("aria-selected", j === selected);
  });
  if (scroll) list.children[selected]?.scrollIntoView({ block: "nearest" });
}

async function refresh() {
  const mine = ++seq;
  try {
    const result = await invoke("list_clips", { query: search.value });
    if (mine !== seq) return;
    clips = result;
    render();
  } catch (e) {
    console.error("list_clips failed", e);
  }
}

const copy = (id) => invoke("copy_clip", { id }).catch(console.error);
const togglePin = (id) => invoke("toggle_pin", { id }).catch(console.error);
const remove = (id) => invoke("delete_clip", { id }).catch(console.error);

search.addEventListener("input", () => {
  selected = 0;
  refresh();
});

function showView(name) {
  const inSettings = name === "settings";
  settingsView.hidden = !inSettings;
  historyView.hidden = inSettings;
  if (!inSettings) search.focus();
}

function keycaps(combo) {
  if (!combo) return ["Not set"];
  return combo.split("+").map((part) => {
    const k = document.createElement("kbd");
    k.textContent = part;
    return k;
  });
}

function setHotkey(value) {
  hotkey = value;
  hotkeyButton.replaceChildren(...keycaps(value));
}

function showError(el, message) {
  el.hidden = !message;
  el.textContent = message ?? "";
}

function applySettings(view) {
  settings = view;
  setHotkey(view.hotkey);
  limitInput.value = view.history_limit;
  autostartInput.checked = view.autostart;
  showError(hotkeyError, view.hotkey_error);
}

async function openSettings() {
  try {
    applySettings(await invoke("get_settings"));
    showError(settingsError, null);
    showView("settings");
  } catch (e) {
    console.error("get_settings failed", e);
  }
}

function comboFrom(e) {
  if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return null;
  if (!(e.ctrlKey || e.altKey || e.shiftKey || e.metaKey)) return null;
  const key = e.code.replace(/^Key|^Digit/, "");
  const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"];
  return [...mods.filter(Boolean), key].join("+");
}

function stopRecording() {
  recording = false;
  hotkeyButton.classList.remove("recording");
  setHotkey(hotkey);
}

hotkeyButton.addEventListener("click", () => {
  recording = true;
  hotkeyButton.classList.add("recording");
  hotkeyButton.replaceChildren("Press a key combination");
});
hotkeyButton.addEventListener("blur", stopRecording);

settingsView.addEventListener("keydown", (e) => {
  if (!recording) return;
  e.preventDefault();
  e.stopPropagation();
  if (e.key === "Escape") return stopRecording();
  const combo = comboFrom(e);
  if (combo) {
    setHotkey(combo);
    stopRecording();
  }
});

settingsView.addEventListener("submit", async (e) => {
  e.preventDefault();
  try {
    const view = await invoke("save_settings", {
      settings: {
        hotkey,
        history_limit: Math.max(1, parseInt(limitInput.value, 10) || settings.history_limit),
        autostart: autostartInput.checked,
        paused: settings.paused,
      },
    });
    applySettings(view);
    showError(settingsError, null);
    if (!view.hotkey_error) showView("history");
  } catch (err) {
    showError(settingsError, String(err));
  }
});

document.getElementById("open-settings").addEventListener("click", openSettings);
document.getElementById("back").addEventListener("click", () => showView("history"));
document.getElementById("cancel").addEventListener("click", () => showView("history"));
listen("open-settings", openSettings);
window.addEventListener("blur", () => showView("history"));

document.addEventListener("keydown", (e) => {
  if (!settingsView.hidden) {
    if (e.key === "Escape") {
      e.preventDefault();
      showView("history");
    }
    return;
  }
  switch (e.key) {
    case "ArrowDown":
      e.preventDefault();
      select(Math.min(selected + 1, clips.length - 1), true);
      break;
    case "ArrowUp":
      e.preventDefault();
      select(Math.max(selected - 1, 0), true);
      break;
    case "Enter":
      e.preventDefault();
      if (clips[selected]) copy(clips[selected].id);
      break;
    case "Escape":
      e.preventDefault();
      invoke("hide_popup");
      break;
    case "Delete":
      if (e.ctrlKey && clips[selected]) remove(clips[selected].id);
      break;
    case "p":
      if (e.ctrlKey && clips[selected]) {
        e.preventDefault();
        togglePin(clips[selected].id);
      }
      break;
  }
});

function onShown() {
  search.value = "";
  selected = 0;
  search.focus();
  refresh();
}

listen("history-changed", refresh);
window.addEventListener("focus", onShown);
onShown();
