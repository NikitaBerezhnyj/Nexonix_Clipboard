const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const search = document.getElementById("search");
const list = document.getElementById("clip-list");
const empty = document.getElementById("empty");

let clips = [];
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

function actionButton(cls, label, glyph, handler) {
  const b = document.createElement("button");
  b.className = cls;
  b.type = "button";
  b.tabIndex = -1;
  b.title = label;
  b.setAttribute("aria-label", label);
  b.textContent = glyph;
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
      actionButton("pin", clip.pinned ? "Unpin" : "Pin", "📌", () => togglePin(clip.id)),
      actionButton("delete", "Delete", "✕", () => remove(clip.id)),
    );
    li.appendChild(actions);
    li.addEventListener("click", () => copy(clip.id));
    li.addEventListener("mousemove", () => select(i, false));
    list.appendChild(li);
  });
  empty.hidden = clips.length > 0;
  empty.textContent = search.value.trim() ? "No matches" : "Nothing copied yet";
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

document.addEventListener("keydown", (e) => {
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
