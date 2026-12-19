// The page holds no rules: it shows what Rust sends and sends back what the tester does.
"use strict";
const NAMES = { "ableton-live": "Ableton Live", "reaper": "Reaper", "logic-pro": "Logic Pro", "none": "nothing" };
const dawName = (id) => NAMES[id] || id;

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
function show(...nodes) { app.replaceChildren(...nodes); }

let state = null;
let pollTimer = null;
let view = "shortcuts";   // shortcuts | activity | settings
let daw = null;           // the DAW whose native keys the editor shows
let query = "";
let recording = null;     // action id being recorded
let message = null;       // a short status line
let conflict = null;      // { action, chord, other }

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
      el("h1", {}, "Welcome to DAW Shortcut Mapper"),
      el("p", {}, "One set of shortcuts for every DAW. You press your own key; the app sends the shortcut your DAW understands."),
      el("h2", {}, "1. Allow the app to see your keys"),
      el("p", { class: "muted" }, "macOS needs two permissions. Turn on DAW Shortcut Mapper in both lists. If a switch is already on but it still says not allowed after an update, remove the entry with the − button and add the app again. You may need to reopen the app after allowing."),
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
    el("div", { class: "actions" },
      el("button", { onclick: () => renderSetup("daw") }, "Back"),
      el("button", { class: "primary", onclick: finishSetup }, "Finish"))));
}

async function finishSetup() {
  const start = setupChoice.start === "other" ? { type: "other", daw: setupChoice.other } : { type: setupChoice.start };
  let r = await call({ cmd: "setup_apply", main_daw: setupChoice.daw, start });
  if (!r.ok && /already exists/.test(r.error || "")) {
    if (confirm("You already have shortcuts saved. Replace them?")) r = await call({ cmd: "setup_apply", main_daw: setupChoice.daw, start, force: true });
  }
  if (!r.ok) return alert(r.error);
  daw = setupChoice.daw;
  show(el("div", { class: "page" },
    el("h1", {}, "You're set"),
    el("p", {}, "The app lives in the menu bar. Press your keys in your DAW as usual."),
    el("p", { class: "muted" }, "If a key's function does not exist in the DAW in front, the key is ignored and a note appears in the menu bar (arrows, Tab, Enter and Esc are left alone). You can change this under Settings."),
    el("div", { class: "actions" }, el("button", { class: "primary", onclick: refresh }, "Open the shortcut editor"))));
}

// ---------- editor ----------
function nativeText(n) {
  if (n.kind === "key") return `${dawName(daw)}: ${n.key}`;
  if (n.kind === "menu") return `${dawName(daw)}: menu ${n.path.join(" › ")}`;
  return `not available in ${dawName(daw)}`;
}

async function renderEditor() {
  daw = daw || state.main_daw || state.daws[0];
  const tabs = el("div", { class: "tabs btns" }, ["shortcuts", "activity", "settings"].map((t) =>
    el("button", { class: view === t ? "on" : "", onclick: () => { view = t; renderEditor(); } }, t[0].toUpperCase() + t.slice(1))));
  const bar = el("div", { class: "bar" }, tabs);
  if (view === "shortcuts") {
    const search = el("input", { type: "search", placeholder: "Search actions or keys", value: query, id: "q" });
    let t = null;
    search.addEventListener("input", () => { clearTimeout(t); t = setTimeout(() => { query = search.value; renderList(); }, 120); });
    const sel = el("select", { onchange: (e) => { daw = e.target.value; renderList(); } },
      state.daws.map((d) => el("option", { value: d, selected: d === daw }, `Show ${dawName(d)}`)));
    bar.append(search, sel);
  }
  const body = el("div", { id: "body" });
  show(bar, body);
  if (view === "shortcuts") return renderList();
  if (view === "activity") return renderActivity(body);
  renderSettings(body);
}

async function renderList() {
  const body = document.getElementById("body");
  if (!body) return;
  const r = await call({ cmd: "catalogue", query, daw });
  if (!r.ok) return body.replaceChildren(el("p", { class: "bad panel" }, r.error));
  const out = [];
  if (message) out.push(el("p", { class: "panel muted" }, message));
  if (conflict) {
    out.push(el("div", { class: "dialog panel" },
      el("div", {}, `${conflict.chord} is already used by ${conflict.other}.`),
      el("div", { class: "btns", style: "margin-top:8px" },
        el("button", { class: "primary", onclick: () => setKey(conflict.action, conflict.chord, true) }, `Use it here and remove it from ${conflict.other}`),
        el("button", { onclick: () => { conflict = null; renderList(); } }, "Cancel"))));
  }
  let last = null;
  for (const row of r.rows) {
    const g = row.common ? "Common" : row.group_name;
    if (g !== last) { out.push(el("div", { class: "group" }, g)); last = g; }
    const isRec = recording === row.id;
    const chip = isRec ? el("span", { class: "chip recording" }, "Press a key… (Esc cancels)")
      : el("span", { class: "chip" + (row.key ? "" : " empty") }, row.key || "no key");
    const note = row.context ? el("div", { class: "warn" }, `only in "${row.context}" — not active yet`) : "";
    out.push(el("div", { class: "row" },
      el("div", {}, el("div", { class: "name" }, row.label), el("div", { class: "id" }, row.id), el("div", { class: "native" }, nativeText(row.native)), note),
      chip,
      el("div", { class: "btns" },
        el("button", { onclick: () => startRecording(row.id) }, "Change"),
        row.is_default ? "" : el("button", { onclick: () => edit({ type: "reset", action: row.id }) }, "Reset"),
        row.key ? el("button", { onclick: () => edit({ type: "remove", action: row.id }) }, "Remove") : "")));
  }
  body.replaceChildren(el("div", { class: "list" }, out));
}

async function edit(e) {
  conflict = null; message = null; recording = null;
  const r = await call({ cmd: "edit", edit: e });
  if (!r.ok) message = r.error;
  renderList();
}
async function setKey(action, chord, replace) {
  conflict = null; message = null; recording = null;
  const r = await call({ cmd: "edit", edit: { type: "set_key", action, chord, replace: !!replace } });
  if (!r.ok && r.conflict) conflict = { action, chord: r.conflict.chord, other: r.conflict.other };
  else if (!r.ok) message = r.error;
  renderList();
}
function startRecording(id) { recording = id; conflict = null; message = null; renderList(); }

window.addEventListener("keydown", async (e) => {
  if (!recording) return;
  e.preventDefault(); e.stopPropagation();
  if (e.key === "Escape" && !e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey) { recording = null; return renderList(); }
  const r = await call({ cmd: "record", key: { key: e.key, code: e.code, meta: e.metaKey, ctrl: e.ctrlKey, alt: e.altKey, shift: e.shiftKey } });
  if (!r.ok) { message = r.error; recording = null; return renderList(); }
  if (r.chord) setKey(recording, r.chord, false);   // a modifier alone keeps waiting
}, true);

async function renderActivity(body) {
  const r = await call({ cmd: "activity" });
  body.replaceChildren(el("div", { class: "panel" },
    el("h2", {}, "Recent notices"),
    r.entries.length ? el("pre", {}, r.entries.join("\n")) : el("p", { class: "muted" }, "Nothing yet.")));
}

function renderSettings(body) {
  const sel = el("select", { onchange: async (e) => { await call({ cmd: "edit", edit: { type: "set_on_unavailable", value: e.target.value } }); refresh(); } },
    el("option", { value: "swallow", selected: state.on_unavailable === "swallow" }, "Ignore the key and tell me (default)"),
    el("option", { value: "pass", selected: state.on_unavailable === "pass" }, "Let the DAW in front handle the key"));
  const copyBtn = el("button", { onclick: async () => {
    const d = await call({ cmd: "diagnostics" });
    try { await navigator.clipboard.writeText(d.text); copyBtn.textContent = "Copied"; } catch (_) { copyBtn.textContent = "Could not copy"; }
  } }, "Copy diagnostic information");
  const open = (which) => async () => { await call({ cmd: "open_url", which }); };
  body.replaceChildren(el("div", { class: "panel" },
    el("h2", {}, "When the DAW in front has no such function"), sel,
    el("p", { class: "muted" }, "Tab, Enter, Esc, the arrows, Page Up/Down, Home and End always reach the DAW."),
    el("h2", {}, "Help"),
    el("div", { class: "btns" }, copyBtn, el("button", { onclick: open("feedback") }, "Send feedback"), el("button", { onclick: open("releases") }, "Check for updates")),
    el("p", { class: "muted" }, `Version ${state.version}`)));
}

window.__refresh = refresh;
refresh();
