// The page holds no rules: it shows what Rust sends and sends back what the tester does.
"use strict";
const dawName = (id) => (id === "none" ? "nothing" : (state && state.daw_names[id]) || id);

let nextId = 1;
const pending = new Map();
window.__reply = (id, reply) => { const r = pending.get(id); if (r) { pending.delete(id); r(reply); } };
function call(req) {
  return new Promise((resolve) => {
    const id = nextId++;
    pending.set(id, resolve);
    window.ipc.postMessage(JSON.stringify({ id, ...req }));
  });
}

const app = document.getElementById("app");
function el(tag, attrs, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (k === "class") e.className = v; else if (k.startsWith("on")) e.addEventListener(k.slice(2), v); else if (v !== false && v != null) e.setAttribute(k, v === true ? "" : v);
  }
  for (const kid of kids.flat()) e.append(kid instanceof Node ? kid : document.createTextNode(kid ?? ""));
  return e;
}
// Icons from Bootstrap Icons 1.13.2 (keyboard, list-task, gear), Copyright (c) 2019-2024 The Bootstrap Authors,
// MIT License: the full text is in NOTICE. Each entry is a path, and `true` when it uses the even-odd fill rule.
// They are drawn in the text colour, so they follow light and dark mode. No HTML strings.
const ICONS = {
  shortcuts: [
    ["M14 5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H2a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM2 4a2 2 0 0 0-2 2v5a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2z"],
    ["M13 10.25a.25.25 0 0 1 .25-.25h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5a.25.25 0 0 1-.25-.25zm0-2a.25.25 0 0 1 .25-.25h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5a.25.25 0 0 1-.25-.25zm-5 0A.25.25 0 0 1 8.25 8h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5A.25.25 0 0 1 8 8.75zm2 0a.25.25 0 0 1 .25-.25h1.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-1.5a.25.25 0 0 1-.25-.25zm1 2a.25.25 0 0 1 .25-.25h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5a.25.25 0 0 1-.25-.25zm-5-2A.25.25 0 0 1 6.25 8h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5A.25.25 0 0 1 6 8.75zm-2 0A.25.25 0 0 1 4.25 8h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5A.25.25 0 0 1 4 8.75zm-2 0A.25.25 0 0 1 2.25 8h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5A.25.25 0 0 1 2 8.75zm11-2a.25.25 0 0 1 .25-.25h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5a.25.25 0 0 1-.25-.25zm-2 0a.25.25 0 0 1 .25-.25h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5a.25.25 0 0 1-.25-.25zm-2 0A.25.25 0 0 1 9.25 6h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5A.25.25 0 0 1 9 6.75zm-2 0A.25.25 0 0 1 7.25 6h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5A.25.25 0 0 1 7 6.75zm-2 0A.25.25 0 0 1 5.25 6h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5A.25.25 0 0 1 5 6.75zm-3 0A.25.25 0 0 1 2.25 6h1.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-1.5A.25.25 0 0 1 2 6.75zm0 4a.25.25 0 0 1 .25-.25h.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-.5a.25.25 0 0 1-.25-.25zm2 0a.25.25 0 0 1 .25-.25h5.5a.25.25 0 0 1 .25.25v.5a.25.25 0 0 1-.25.25h-5.5a.25.25 0 0 1-.25-.25z"],
  ],
  activity: [
    ["M2 2.5a.5.5 0 0 0-.5.5v1a.5.5 0 0 0 .5.5h1a.5.5 0 0 0 .5-.5V3a.5.5 0 0 0-.5-.5zM3 3H2v1h1z", true],
    ["M5 3.5a.5.5 0 0 1 .5-.5h9a.5.5 0 0 1 0 1h-9a.5.5 0 0 1-.5-.5M5.5 7a.5.5 0 0 0 0 1h9a.5.5 0 0 0 0-1zm0 4a.5.5 0 0 0 0 1h9a.5.5 0 0 0 0-1z"],
    ["M1.5 7a.5.5 0 0 1 .5-.5h1a.5.5 0 0 1 .5.5v1a.5.5 0 0 1-.5.5H2a.5.5 0 0 1-.5-.5zM2 7h1v1H2zm0 3.5a.5.5 0 0 0-.5.5v1a.5.5 0 0 0 .5.5h1a.5.5 0 0 0 .5-.5v-1a.5.5 0 0 0-.5-.5zm1 .5H2v1h1z", true],
  ],
  settings: [
    ["M8 4.754a3.246 3.246 0 1 0 0 6.492 3.246 3.246 0 0 0 0-6.492M5.754 8a2.246 2.246 0 1 1 4.492 0 2.246 2.246 0 0 1-4.492 0"],
    ["M9.796 1.343c-.527-1.79-3.065-1.79-3.592 0l-.094.319a.873.873 0 0 1-1.255.52l-.292-.16c-1.64-.892-3.433.902-2.54 2.541l.159.292a.873.873 0 0 1-.52 1.255l-.319.094c-1.79.527-1.79 3.065 0 3.592l.319.094a.873.873 0 0 1 .52 1.255l-.16.292c-.892 1.64.901 3.434 2.541 2.54l.292-.159a.873.873 0 0 1 1.255.52l.094.319c.527 1.79 3.065 1.79 3.592 0l.094-.319a.873.873 0 0 1 1.255-.52l.292.16c1.64.893 3.434-.902 2.54-2.541l-.159-.292a.873.873 0 0 1 .52-1.255l.319-.094c1.79-.527 1.79-3.065 0-3.592l-.319-.094a.873.873 0 0 1-.52-1.255l.16-.292c.893-1.64-.902-3.433-2.541-2.54l-.292.159a.873.873 0 0 1-1.255-.52zm-2.633.283c.246-.835 1.428-.835 1.674 0l.094.319a1.873 1.873 0 0 0 2.693 1.115l.291-.16c.764-.415 1.6.42 1.184 1.185l-.159.292a1.873 1.873 0 0 0 1.116 2.692l.318.094c.835.246.835 1.428 0 1.674l-.319.094a1.873 1.873 0 0 0-1.115 2.693l.16.291c.415.764-.42 1.6-1.185 1.184l-.291-.159a1.873 1.873 0 0 0-2.693 1.116l-.094.318c-.246.835-1.428.835-1.674 0l-.094-.319a1.873 1.873 0 0 0-2.692-1.115l-.292.16c-.764.415-1.6-.42-1.184-1.185l.159-.291A1.873 1.873 0 0 0 1.945 8.93l-.319-.094c-.835-.246-.835-1.428 0-1.674l.319-.094A1.873 1.873 0 0 0 3.06 4.377l-.16-.292c-.415-.764.42-1.6 1.185-1.184l.292.159a1.873 1.873 0 0 0 2.692-1.115z"],
  ],
};
function icon(name) {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  for (const [k, v] of Object.entries({ viewBox: "0 0 16 16", width: 16, height: 16, fill: "currentColor", "aria-hidden": "true", class: "icon" })) svg.setAttribute(k, v);
  for (const [d, evenOdd] of ICONS[name]) {
    const part = document.createElementNS(ns, "path");
    part.setAttribute("d", d);
    if (evenOdd) part.setAttribute("fill-rule", "evenodd");
    svg.append(part);
  }
  return svg;
}
function show(...nodes) { app.replaceChildren(...nodes); }

let state = null;
let pollTimer = null;
let view = "shortcuts";   // shortcuts | activity | settings
let daw = null;           // the DAW whose native keys the editor shows
let query = "";
let recording = null;     // action id being recorded
let message = null;       // a short status line
let conflict = null;      // { action, chord, other, label }
let setupError = null;    // shown on the last setup page
let hideUnavailable = false; // hide actions the shown DAW does not have
let askLoad = null;       // { type: "daw" | "preset", id } the tester picked while having changes: waiting for a yes
let presetPanel = null;   // "save" | "rename" | "delete": the small form for the saved-preset actions
let askReplace = false;   // the 'Replace your saved shortcuts?' question on the last setup page

async function refresh() {
  state = await call({ cmd: "state" });
  if (pollTimer) { clearInterval(pollTimer); pollTimer = null; }
  if (state.setup_step) return renderSetup(state.setup_step);
  renderEditor();
}

// ---------- setup ----------
let setupChoice = { daw: null, start: "mine", other: null };

function renderSetup(step) {
  const p = state.permissions;
  if (step === "permissions") {
    pollTimer = setInterval(async () => {
      const s = await call({ cmd: "state" });
      if (s.permissions.accessibility !== p.accessibility || s.permissions.input_monitoring !== p.input_monitoring) refresh();
    }, 1500);
    const row = (label, ok, pane) => el("div", { class: "step" },
      el("span", {}, (ok ? "✓ " : "○ ") + label),
      ok ? el("span", { class: "muted" }, "Allowed") : el("button", { onclick: () => call({ cmd: "open_settings", pane }) }, "Open System Settings"));
    const ready = p.accessibility && p.input_monitoring;
    return show(el("div", { class: "page" },
      el("h1", {}, "Welcome to DAW Shortcuts Mapper"),
      el("p", {}, "One set of shortcuts for every DAW. You press your own key; the app sends the shortcut your DAW understands."),
      el("h2", {}, "1. Allow the app to see your keys"),
      el("p", { class: "muted" }, "macOS needs two permissions. Turn on DAW Shortcuts Mapper in both lists. If a switch is already on but it still says not allowed after an update, remove the entry with the − button and add the app again. You may need to reopen the app after allowing."),
      row("Accessibility", p.accessibility, "accessibility"),
      row("Input Monitoring", p.input_monitoring, "input_monitoring"),
      el("div", { class: "actions" },
        el("button", { onclick: () => call({ cmd: "restart" }) }, "Restart the app"),
        el("button", { class: "primary", disabled: !ready, onclick: refresh }, "Continue"))));
  }
  if (step === "daw") {
    return show(el("div", { class: "page" },
      el("h1", {}, "Which DAW do you use most?"),
      state.daws.map((d) => el("label", { class: "choice" },
        el("input", { type: "radio", name: "daw", checked: setupChoice.daw === d, onchange: () => { setupChoice.daw = d; renderSetup("daw"); } }), dawName(d))),
      el("div", { class: "actions" }, el("button", { class: "primary", disabled: !setupChoice.daw, onclick: () => renderSetup("keys") }, "Next"))));
  }
  const main = setupChoice.daw;
  const others = state.daws.filter((d) => d !== main);
  setupChoice.other = setupChoice.other || others[0];
  const radio = (v, label, extra) => el("label", { class: "choice" },
    el("input", { type: "radio", name: "start", checked: setupChoice.start === v, onchange: () => { setupChoice.start = v; renderSetup("keys"); } }), label, extra || "");
  return show(el("div", { class: "page" },
    el("h1", {}, "Which keys do you want?"),
    el("p", { class: "muted" }, "You can change any key later."),
    radio("mine", `Use ${dawName(main)}'s own keys`),
    radio("other", "Use another DAW's keys: ", el("select", { onchange: (e) => { setupChoice.other = e.target.value; } },
      others.map((d) => el("option", { value: d, selected: d === setupChoice.other }, dawName(d))))),
    radio("empty", "Start with no keys and set my own"),
    setupError ? el("p", { class: "bad panel" }, setupError) : "",
    askReplace ? el("div", { class: "dialog panel danger" },
      el("div", {}, "You already have shortcuts saved. Replace them with this choice?"),
      el("div", { class: "btns", style: "margin-top:8px" },
        el("button", { class: "primary", onclick: () => finishSetup(true) }, "Replace them"),
        el("button", { onclick: () => { askReplace = false; renderSetup("keys"); } }, "Keep what I have"))) : "",
    el("div", { class: "actions" },
      el("button", { onclick: () => renderSetup("daw") }, "Back"),
      el("button", { class: "primary", onclick: () => finishSetup(false) }, "Finish"))));
}

async function finishSetup(force) {
  const start = setupChoice.start === "other" ? { type: "other", daw: setupChoice.other } : { type: setupChoice.start };
  setupError = null; askReplace = false;
  const r = await call({ cmd: "setup_apply", main_daw: setupChoice.daw, start, force: force === true });
  if (!r.ok && /already exists/.test(r.error || "")) { askReplace = true; return renderSetup("keys"); }
  if (!r.ok) { setupError = r.error; return renderSetup("keys"); }
  daw = setupChoice.daw;
  show(el("div", { class: "page" },
    el("h1", {}, "You're set"),
    el("p", {}, "The app lives in the menu bar. Press your keys in your DAW as usual."),
    el("p", { class: "muted" }, "If a key's function does not exist in the DAW in front, the key is ignored and the Activity tab shows a note (arrows, Tab, Enter and Esc are left alone). You can change this under Settings."),
    el("div", { class: "actions" }, el("button", { class: "primary", onclick: refresh }, "Open the shortcut editor"))));
}

// ---------- editor ----------
function nativeText(n) {
  if (n.kind === "key") {
    const local = n.local ? ` (your own key in ${dawName(daw)})` : "";
    const only = n.window ? ` (only in "${n.window}", so the app does not send it)` : "";
    return `${dawName(daw)}: ${n.key}${local}${only}`;
  }
  if (n.kind === "menu") return `${dawName(daw)}: menu ${n.path.join(" › ")}`;
  return `not available in ${dawName(daw)}`;
}

async function renderEditor() {
  daw = daw || state.main_daw || state.daws[0];
  const tabs = el("div", { class: "tabs btns" }, ["shortcuts", "activity", "settings"].map((t) =>
    el("button", { class: `tab-${t}` + (view === t ? " on" : ""), onclick: () => { view = t; renderEditor(); } }, icon(t), t[0].toUpperCase() + t.slice(1))));
  const bar = el("div", { class: "bar" }, tabs);
  const notice = el("div", { id: "notice", class: "notice" });
  bar.append(notice);
  if (view === "shortcuts") {
    const search = el("input", { type: "search", placeholder: "Search actions or keys", value: query, id: "q" });
    let t = null;
    search.addEventListener("input", () => { clearTimeout(t); t = setTimeout(() => { query = search.value; renderList(); }, 120); });
    const sel = el("select", { onchange: (e) => { daw = e.target.value; renderList(); } },
      state.daws.map((d) => el("option", { value: d, selected: d === daw }, `Show ${dawName(d)}`)));
    const keysSel = el("select", { id: "keys", onchange: (e) => chooseKeys(e.target.value) });
    fillKeys(keysSel);
    const hide = el("label", { class: "check" },
      el("input", { type: "checkbox", checked: hideUnavailable, onchange: (e) => { hideUnavailable = e.target.checked; renderList(); } }),
      " Hide actions this DAW doesn't have");
    const presetButtons = state.active_preset ? [
      el("button", { onclick: () => { presetPanel = "rename"; renderEditor(); } }, "Rename"),
      el("button", { onclick: () => { presetPanel = "delete"; renderEditor(); } }, "Delete")] : [];
    bar.append(el("div", { class: "line" }, search, sel, hide),
      el("div", { class: "line" }, el("label", { class: "muted", for: "keys" }, "Load Preset:"), keysSel, ...presetButtons));
  }
  const body = el("div", { id: "body" });
  show(bar, body);
  renderNotice();
  if (view === "shortcuts") return renderList();
  if (view === "activity") return renderActivity(body);
  renderSettings(body);
}

async function renderList() {
  const body = document.getElementById("body");
  if (!body) return;
  const r = await call({ cmd: "catalogue", query, daw, hide_unavailable: hideUnavailable });
  if (!r.ok) return body.replaceChildren(el("p", { class: "bad panel" }, r.error));
  renderNotice();
  const out = [];
  let last = null;
  for (const row of r.rows) {
    const g = row.common ? "Common" : row.group_name;
    if (g !== last) { out.push(el("div", { class: "group" }, g)); last = g; }
    const isRec = recording === row.id;
    const chip = isRec ? el("span", { class: "chip recording" }, "Press a key… (Esc cancels)")
      : el("span", { class: "chip" + (row.key ? "" : " empty") }, row.key || "no key");
    const note = row.context ? el("div", { class: "warn" }, `only in "${row.context}" — not active yet`) : "";
    out.push(el("div", { class: "row" },
      el("div", {}, el("div", { class: "name" }, row.label), state.advanced ? el("div", { class: "id" }, row.id) : "", el("div", { class: "native" }, nativeText(row.native)), note),
      chip,
      el("div", { class: "btns" },
        el("button", { onclick: () => startRecording(row.id) }, "Change"),
        row.is_default ? "" : el("button", { onclick: () => edit({ type: "reset", action: row.id }) }, "Reset"),
        row.key ? el("button", { onclick: () => edit({ type: "remove", action: row.id }) }, "Remove") : "")));
  }
  body.replaceChildren(el("div", { class: "list" }, out));
}

// Messages live in the sticky bar, so they are visible wherever the list is scrolled to.
function renderNotice() {
  const n = document.getElementById("notice");
  if (!n) return;
  const parts = [];
  if (state && state.engine_error) {
    parts.push(el("div", { class: "dialog panel" },
      el("div", {}, `The key listener is not running (${state.engine_error}). Check the two permissions in System Settings, then restart the app.`),
      el("div", { class: "btns", style: "margin-top:8px" },
        el("button", { onclick: () => call({ cmd: "open_settings", pane: "accessibility" }) }, "Open Accessibility"),
        el("button", { onclick: () => call({ cmd: "open_settings", pane: "input_monitoring" }) }, "Open Input Monitoring"),
        el("button", { class: "primary", onclick: () => call({ cmd: "restart" }) }, "Restart the app"))));
  }
  if (message) parts.push(el("p", { class: "panel bad" }, message));
  if (askLoad) {
    const what = askLoad.type === "preset" ? `your preset "${askLoad.id}"`
      : askLoad.id === "none" ? "an empty set" : `${dawName(askLoad.id)}'s own keys`;
    const go = () => (askLoad.type === "preset" ? switchPreset(askLoad.id, true) : loadPreset(askLoad.id, true));
    parts.push(el("div", { class: "dialog panel danger" },
      el("div", {}, `Replace your changes with ${what}? Your current shortcuts are saved to usermap.backup.json in the config folder.`),
      el("div", { class: "btns", style: "margin-top:8px" },
        el("button", { class: "primary", onclick: go }, "Replace my changes"),
        el("button", { onclick: () => { askLoad = null; renderEditor(); } }, "Cancel"))));
  }
  if (presetPanel === "save" || presetPanel === "rename") {
    const input = el("input", { type: "text", maxlength: "60", value: presetPanel === "rename" ? state.active_preset : "", placeholder: "Preset name", id: "preset-name" });
    const go = () => (presetPanel === "save" ? savePreset(input.value) : renamePreset(input.value));
    input.addEventListener("keydown", (e) => { if (e.key === "Enter") go(); });
    parts.push(el("div", { class: "dialog panel" },
      el("div", {}, presetPanel === "save" ? "Save your current keys as a preset. Name:" : `Rename "${state.active_preset}" to:`),
      el("div", { class: "btns", style: "margin-top:8px" }, input,
        el("button", { class: "primary", onclick: go }, presetPanel === "save" ? "Save" : "Rename"),
        el("button", { onclick: () => { presetPanel = null; renderEditor(); } }, "Cancel"))));
    setTimeout(() => input.focus(), 0);
  }
  if (presetPanel === "delete") {
    parts.push(el("div", { class: "dialog panel danger" },
      el("div", {}, `Delete the preset "${state.active_preset}"? Your keys stay as they are now, but they are no longer saved under this name.`),
      el("div", { class: "btns", style: "margin-top:8px" },
        el("button", { class: "primary", onclick: deletePreset }, "Delete"),
        el("button", { onclick: () => { presetPanel = null; renderEditor(); } }, "Cancel"))));
  }
  if (conflict) {
    parts.push(el("div", { class: "dialog panel danger" },
      el("div", {}, `${conflict.chord} is already used by "${conflict.label}".`),
      el("div", { class: "btns", style: "margin-top:8px" },
        el("button", { class: "primary", onclick: () => setKey(conflict.action, conflict.chord, true) }, `Use it here and remove it from "${conflict.label}"`),
        el("button", { onclick: () => { conflict = null; renderList(); } }, "Cancel"))));
  }
  n.replaceChildren(...parts);
}

// The "Load Preset" picker: your saved presets, then the DAW keys and "Empty", then "Save current keys as…".
// "My preset (based on …)" shows while there are changes that no saved preset holds.
const PRESET = "preset:";
function fillKeys(sel) {
  const active = state.active_preset;
  const based = `My preset (based on ${state.base === "none" ? "an empty set" : dawName(state.base)})`;
  const saved = state.presets.map((p) => el("option", { value: PRESET + p.name, selected: p.name === active, disabled: !!p.problem },
    p.problem ? `${p.name} (problem: ${p.problem})` : p.name));
  sel.replaceChildren(
    state.customized ? el("option", { value: "", selected: true, disabled: true }, based) : "",
    saved.length ? el("optgroup", { label: "My presets" }, ...saved) : "",
    el("optgroup", { label: "DAW keys" },
      ...state.daws.map((d) => el("option", { value: d, selected: !active && !state.customized && d === state.base }, dawName(d))),
      el("option", { value: "none", selected: !active && !state.customized && state.base === "none" }, "Empty")),
    el("option", { value: "__save__" }, "Save current keys as…"));
}
async function refreshKeys() {
  state = await call({ cmd: "state" });
  const sel = document.getElementById("keys");
  if (sel) fillKeys(sel);
}

function chooseKeys(value) {
  conflict = null; message = null; recording = null;
  if (value === "__save__") { presetPanel = "save"; return renderEditor(); }
  if (value.startsWith(PRESET)) return switchPreset(value.slice(PRESET.length), false);
  loadPreset(value, false);
}
// The core decides whether unsaved changes would be lost: it answers `needs_discard` and the page asks.
async function switchPreset(name, discard) {
  askLoad = null; presetPanel = null; message = null;
  const r = await call({ cmd: "switch_preset", name, discard });
  if (!r.ok && r.needs_discard) askLoad = { type: "preset", id: name };
  else if (!r.ok) message = r.error;
  await refresh();
}
async function savePreset(name) {
  const r = await call({ cmd: "save_preset", name });
  if (r.ok) presetPanel = null; else message = r.error;
  await refresh();
}
async function renamePreset(to) {
  const r = await call({ cmd: "rename_preset", name: state.active_preset, to });
  if (r.ok) presetPanel = null; else message = r.error;
  await refresh();
}
async function deletePreset() {
  const r = await call({ cmd: "delete_preset", name: state.active_preset });
  presetPanel = null;
  if (!r.ok) message = r.error;
  await refresh();
}
async function loadPreset(base, discard) {
  askLoad = null; presetPanel = null; message = null;
  const r = await call({ cmd: "load_preset", base, discard });
  if (!r.ok && r.needs_discard) askLoad = { type: "daw", id: base };
  else if (!r.ok) message = r.error;
  await refresh();
}

async function edit(e) {
  conflict = null; message = null; recording = null;
  const r = await call({ cmd: "edit", edit: e });
  if (!r.ok) message = r.error;
  await refreshKeys();
  renderList();
}
async function setKey(action, chord, replace) {
  conflict = null; message = null; recording = null;
  const r = await call({ cmd: "edit", edit: { type: "set_key", action, chord, replace: !!replace } });
  if (!r.ok && r.conflict) conflict = { action, chord: r.conflict.chord, other: r.conflict.other, label: r.conflict.other_label || r.conflict.other };
  else if (!r.ok) message = r.error;
  await refreshKeys();
  renderList();
}
function startRecording(id) { recording = id; conflict = null; message = null; renderList(); }

// Clicking into the search box means "I want to type", not "record this key".
document.addEventListener("focusin", (e) => {
  if (recording && e.target && e.target.id === "q") { recording = null; renderList(); }
}, true);

window.addEventListener("keydown", async (e) => {
  if (!recording) return;
  e.preventDefault(); e.stopPropagation();
  if (e.repeat) return;                      // holding a combo must not record it again
  if (e.key === "Escape" && !e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey) { recording = null; return renderList(); }
  const target = recording;                  // the await below must not lose which action this is for
  const r = await call({ cmd: "record", key: { key: e.key, code: e.code, meta: e.metaKey, ctrl: e.ctrlKey, alt: e.altKey, shift: e.shiftKey } });
  if (recording !== target) return;          // cancelled or finished meanwhile
  if (!r.ok) { message = r.error; recording = null; return renderList(); }
  if (r.chord) setKey(target, r.chord, false);   // a modifier alone keeps waiting
}, true);

async function renderActivity(body) {
  const r = await call({ cmd: "activity" });
  body.replaceChildren(el("div", { class: "panel wide" },
    el("h2", {}, "Recent notices"),
    r.entries.length ? el("pre", {}, r.entries.join("\n")) : el("p", { class: "muted" }, "Nothing yet."),
    r.entries.length ? el("button", { onclick: async () => { await call({ cmd: "activity_clear" }); renderEditor(); } }, "Clear all") : ""));
}

function renderSettings(body) {
  const sel = el("select", { onchange: async (e) => { await call({ cmd: "edit", edit: { type: "set_on_unavailable", value: e.target.value } }); refresh(); } },
    el("option", { value: "swallow", selected: state.on_unavailable === "swallow" }, "Ignore the key (default)"),
    el("option", { value: "pass", selected: state.on_unavailable === "pass" }, "Let the DAW in front handle the key"));
  const copyBtn = el("button", { onclick: async () => {
    const r = await call({ cmd: "copy_diagnostics" });   // the app copies it; the page may not touch the clipboard
    copyBtn.textContent = r.ok ? "Copied" : "Could not copy";
  } }, "Copy diagnostic information");
  const open = (which) => async () => { await call({ cmd: "open_url", which }); };
  body.replaceChildren(el("div", { class: "panel" },
    el("h2", {}, "When the DAW in front has no such function"), sel,
    el("p", { class: "muted" }, "Tab, Enter, Esc, the arrows, Page Up/Down, Home, End and the numeric keypad reach the DAW in both cases, when you press them without a modifier."),
    el("h2", {}, "Advanced mode"),
    el("label", { class: "check" },
      el("input", { type: "checkbox", checked: state.advanced === true, onchange: async (e) => {
        await call({ cmd: "set_setting", key: "advanced", value: e.target.checked });
        state = await call({ cmd: "state" });
      } }), " Show technical details (action ids such as transport.play_stop)"),
    el("h2", {}, "Help"),
    el("div", { class: "btns" }, copyBtn, el("button", { onclick: open("feedback") }, "Send feedback"), el("button", { onclick: open("releases") }, "Check for updates")),
    el("h2", {}, "About"),
    el("p", {}, "DAW Shortcuts Mapper is made by federico-pepe. It is free and open source, under the MIT License."),
    el("p", { class: "muted" }, "Icons in this window: Bootstrap Icons, by The Bootstrap Authors (MIT License)."),
    el("div", { class: "btns" },
      el("button", { onclick: open("author") }, "Author on GitHub"),
      el("button", { onclick: open("source") }, "Source code"),
      el("button", { onclick: open("licenses") }, "Licenses")),
    el("p", { class: "muted" }, `Version ${state.version}`)));
}

window.__refresh = refresh;
// The menu bar has no room for questions and errors, so the app opens this window for them.
window.__choose = async (value) => { view = "shortcuts"; await refresh(); if (!state.setup_step) chooseKeys(value); };
window.__activity = () => { view = "activity"; refresh(); };
refresh();
