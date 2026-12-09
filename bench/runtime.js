// bench/runtime.js — the runtime view (LAB-BENCH.2 slice d). Steps one rv64gc program in the wasm
// session (a tracked guest, `bench_gc_open`, or an ELF, `bench_gc_input` + `bench_gc_open_elf`; then
// `bench_gc_step` and `bench_gc_registers`) or replays a stream recorded with
// `semulith run … --events FILE`, and draws who talks to whom as it happens. Every node comes
// from the stream's header, so a device a board adds to the region map appears here with no change.
// No framework, no build step: this file is the whole client.

"use strict";

const S = {
  ex: null, read: null, header: null, replay: null, at: 0, timer: null,
  counts: new Map(), modes: {}, mode: "M", log: [], step: 0, nodes: {},
};

const MODE_COLOUR = { M: "var(--m)", S: "var(--s)", U: "var(--u)" };
const SVG = "http://www.w3.org/2000/svg";

async function load() {
  const response = await fetch("semulith_verify.wasm");
  if (!response.ok) {
    throw new Error(`semulith_verify.wasm: ${response.status} — run make bench first`);
  }
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {});
  S.ex = instance.exports;
  S.read = (ptr) => {
    if (ptr === 0) return "";
    const bytes = new Uint8Array(S.ex.memory.buffer, ptr);
    let end = 0;
    while (bytes[end] !== 0) end += 1;
    return new TextDecoder().decode(bytes.subarray(0, end));
  };
  const guest = document.getElementById("guest");
  for (let i = 0; i < S.ex.bench_gc_guest_count(); i += 1) {
    guest.append(new Option(S.read(S.ex.bench_gc_guest_name(i)), i));
  }
  const preferred = [...guest.options].findIndex((o) => o.textContent === "svade-forms");
  if (preferred >= 0) guest.selectedIndex = preferred;
  guest.addEventListener("change", open);
  document.getElementById("open").addEventListener("click", open);
  document.getElementById("step").addEventListener("click", () => advance(1));
  document.getElementById("play").addEventListener("click", toggle);
  const speed = document.getElementById("speed");
  speed.addEventListener("input", () => { document.getElementById("speed-value").textContent = speed.value; });
  document.getElementById("replay").addEventListener("change", replay);
  document.getElementById("elf").addEventListener("change", openElf);
  open();
}

function open() {
  pause();
  S.replay = null;
  const index = Number(document.getElementById("guest").value);
  start(JSON.parse(S.read(S.ex.bench_gc_open(index))));
  status(`live session: ${S.header.guest}`);
}

/// A live session over an ELF of the reader's own: its name's bytes, then its bytes, through the
/// input buffer; a refusal is shown as the engine names it.
async function openElf(event) {
  const file = event.target.files[0];
  if (!file) return;
  pause();
  const name = new TextEncoder().encode(file.name);
  const bytes = new Uint8Array(await file.arrayBuffer());
  const ptr = S.ex.bench_gc_input(name.length + bytes.length);
  const input = new Uint8Array(S.ex.memory.buffer, ptr, name.length + bytes.length);
  input.set(name);
  input.set(bytes, name.length);
  const header = JSON.parse(S.read(S.ex.bench_gc_open_elf(name.length)));
  if (header.error) {
    status(header.error);
    return;
  }
  S.replay = null;
  start(header);
  status(`live session: ${file.name}`);
}

async function replay(event) {
  const file = event.target.files[0];
  if (!file) return;
  pause();
  const lines = (await file.text()).split("\n").filter((l) => l.trim());
  const header = JSON.parse(lines[0]);
  if (header.format !== "semulith-events-v1") {
    status(`${file.name}: not a semulith-events-v1 stream`);
    return;
  }
  S.replay = lines.slice(1).map((l) => JSON.parse(l));
  S.at = 0;
  start(header);
  status(`replay: ${file.name} (${S.replay.length} events)`);
}

function start(header) {
  S.header = header;
  S.counts = new Map();
  S.modes = {};
  S.mode = "M";
  S.log = [];
  S.step = 0;
  drawTopology(header);
  render([]);
}

/// The next `n` steps' events: from the live session, or from the recorded stream.
function next(n) {
  if (!S.replay) {
    return S.read(S.ex.bench_gc_step(n)).split("\n").filter((l) => l).map((l) => JSON.parse(l));
  }
  const out = [];
  let retired = 0;
  while (S.at < S.replay.length && retired < n) {
    const e = S.replay[S.at];
    S.at += 1;
    out.push(e);
    if (e.event === "retire" || e.event === "failed") retired += 1;
  }
  return out;
}

function advance(n) {
  const events = next(n);
  if (!events.length) {
    pause();
    status(`${S.header.guest}: the run has run its course at step ${S.step}`);
    return;
  }
  for (const e of events) apply(e);
  render(events.filter((e) => e.step === events[events.length - 1].step));
}

function apply(e) {
  let key = null;
  if (e.event === "crossing") key = `${e.from} -> ${e.to}: ${e.kind}`;
  else if (e.event === "trap" || e.event === "interrupt") key = `${e.event} ${e.from}->${e.to}: ${causeName(e.cause)}`;
  else if (e.event === "xret") key = `xret ${e.from}->${e.to}`;
  else if (e.event === "wait" || e.event === "wake" || e.event === "failed") key = e.event;
  if (e.event === "retire") {
    S.mode = e.mode;
    S.modes[e.mode] = (S.modes[e.mode] || 0) + 1;
    S.step = e.step + 1;
  }
  if (key) S.counts.set(key, (S.counts.get(key) || 0) + 1);
  S.log.push(e);
  if (S.log.length > 60) S.log.shift();
}

/// An xcause value's name, from the engine's own table (`semulith events summary` names it the same way).
function causeName(cause) {
  return S.read(S.ex.bench_gc_cause_name(BigInt(cause)));
}

/// A region's extent for its node: the base without leading zeros, the size in KiB or MiB.
function extent(region) {
  const size = BigInt(region.size);
  const unit = size % (1n << 20n) === 0n ? `${size >> 20n} MiB` : size % 1024n === 0n ? `${size >> 10n} KiB` : `${size} B`;
  return `0x${BigInt(region.base).toString(16)}, ${unit}`;
}

function toggle() {
  if (S.timer) { pause(); return; }
  document.getElementById("play").textContent = "pause";
  S.timer = setInterval(() => advance(Number(document.getElementById("speed").value)), 120);
}

function pause() {
  if (S.timer) clearInterval(S.timer);
  S.timer = null;
  document.getElementById("play").textContent = "play";
}

function status(text) {
  document.getElementById("status").textContent = text;
}

function el(name, attrs, text) {
  const node = document.createElementNS(SVG, name);
  for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, v);
  if (text !== undefined) node.textContent = text;
  return node;
}

/// The topology, laid out from the header: the hart on the left, its traps and returns above it,
/// one node per participant of the region map on the right, an edge from the hart to each.
function drawTopology(header) {
  const svg = document.getElementById("topology");
  svg.replaceChildren();
  svg.setAttribute("viewBox", "0 0 640 340");
  const regions = Object.fromEntries((header.regions || []).map((r) => [r.name, r]));
  const others = header.participants.filter((p) => p !== "hart");
  S.nodes = {};
  const box = (id, x, y, title, sub) => {
    const g = el("g", { class: "node", id: `node-${id}` });
    g.append(el("rect", { x, y, width: 190, height: 54 }));
    g.append(el("text", { x: x + 12, y: y + 22 }, title));
    g.append(el("text", { x: x + 12, y: y + 40, class: "sub" }, sub));
    svg.append(g);
    S.nodes[id] = { x, y, g };
  };
  others.forEach((name, i) => {
    const y = 40 + i * (260 / Math.max(others.length, 1));
    const edge = el("path", { class: "edge", id: `edge-${name}`, d: `M 210 213 C 330 213, 330 ${y + 27}, 420 ${y + 27}` });
    svg.append(edge);
    svg.append(el("text", { class: "edge-label", id: `label-${name}`, x: 300, y: y + 20 }, ""));
    const r = regions[name];
    box(name, 420, y, name, r ? extent(r) : "outside every region");
  });
  svg.append(el("path", { class: "edge", id: "edge-traps", d: "M 115 186 L 115 104" }));
  box("traps", 20, 50, "traps and returns", "the hart's own events");
  box("hart", 20, 186, "hart", "mode M");
}

function render(last) {
  for (const id of Object.keys(S.nodes)) S.nodes[id].g.classList.remove("hot");
  document.querySelectorAll(".edge").forEach((e) => e.classList.remove("hot"));
  document.querySelectorAll(".edge-label").forEach((e) => { e.textContent = ""; });
  const labels = {};
  for (const e of last) {
    if (e.event === "crossing") {
      document.getElementById(`edge-${e.to}`)?.classList.add("hot");
      S.nodes[e.to]?.g.classList.add("hot");
      (labels[e.to] = labels[e.to] || new Set()).add(e.kind);
    } else if (e.event !== "retire") {
      document.getElementById("edge-traps").classList.add("hot");
      S.nodes.traps.g.classList.add("hot");
    }
  }
  for (const [to, kinds] of Object.entries(labels)) {
    const label = document.getElementById(`label-${to}`);
    if (label) label.textContent = [...kinds].join(", ");
  }
  const hart = S.nodes.hart;
  if (hart) {
    hart.g.querySelector("rect").style.fill = MODE_COLOUR[S.mode] || "var(--bg)";
    hart.g.querySelector("rect").style.fillOpacity = "0.25";
    hart.g.querySelector(".sub").textContent = `mode ${S.mode} · step ${S.step}`;
  }
  const counts = document.getElementById("counts");
  counts.replaceChildren(...[...S.counts.entries()].sort().map(([k, n]) => {
    const tr = document.createElement("tr");
    tr.innerHTML = `<td></td><td class="n"></td>`;
    tr.children[0].textContent = k;
    tr.children[1].textContent = n;
    return tr;
  }));
  document.getElementById("modes").textContent =
    Object.entries(S.modes).map(([m, n]) => `${m} ${n}`).join("   ") || "none yet";
  const log = document.getElementById("log");
  log.replaceChildren(...S.log.map((e) => {
    const line = document.createElement("div");
    line.className = e.event;
    line.textContent = JSON.stringify(e);
    return line;
  }));
  log.scrollTop = log.scrollHeight;
  const regs = document.getElementById("regs");
  if (S.replay) {
    regs.textContent = "a replay carries the register writes in its retire lines, not the whole file";
  } else {
    const r = JSON.parse(S.read(S.ex.bench_gc_registers()));
    regs.replaceChildren(...(r.x || []).map((v, i) => {
      const cell = document.createElement("div");
      cell.textContent = `x${i} ${v}`;
      return cell;
    }));
    const end = r.over ? " (the run is over)" : "";
    status(`live session: ${S.header.guest} — step ${r.steps} of ${r.of}, pc ${r.pc}, mode ${r.mode}${end}`);
  }
}

load().catch((error) => status(String(error)));
