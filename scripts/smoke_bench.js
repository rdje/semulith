#!/usr/bin/env node
// scripts/smoke_bench.js — headless verification of the browser bench's engine (LAB-BENCH.1,
// acceptance 3). The page cannot be clicked in a commit gate, so this script instantiates the
// same wasm module the page imports and asserts, over the wire-exact exports, what the page
// would show:
//   - every guest under 'none' meets the pinned expectations AND the crossing census;
//   - each exposed mutant is detected exactly where the P1-LAB.9 suite pins it
//     (zext-addi @ 1, jal-no-link @ 7, jalr-odd-bit @ 10; phantom-load agrees at the trace
//     level and is caught by the census instead: 7 crossings where 0 are pinned).
//   - the runtime view's session (LAB-BENCH.2 d) streams exactly what `semulith run --events`
//     writes: sv39-straddle stepped in chunks of 7 gives the reviewed stream byte for byte.
//   - an ELF handed in through the input buffer opens a session in the 16 MiB laboratory at
//     0x80000000 (a `j .` loop runs step after step at its entry); a truncated image is refused, named.
// Run after scripts/build_bench.sh. Exit 0 — all arms pass; 1 — a discrepancy, named.

"use strict";

const fs = require("fs");
const path = require("path");

const root = path.join(__dirname, "..");
const wasmPath = path.join(root, "bench", "semulith_verify.wasm");

/// A one-segment ELF64 RISC-V executable carrying `image` at `entry` (the Rust tests' builder).
function elf(image, entry) {
  const bytes = new Uint8Array(120 + image.length);
  const view = new DataView(bytes.buffer);
  bytes.set([0x7f, 0x45, 0x4c, 0x46, 2, 1, 1]);
  for (const [offset, value] of [[16, 2], [18, 243], [52, 64], [54, 56], [56, 1]]) {
    view.setUint16(offset, value, true);
  }
  view.setUint32(20, 1, true);
  const size = BigInt(image.length);
  for (const [offset, value] of [[24, entry], [32, 64n], [72, 120n], [80, entry], [88, entry],
    [96, size], [104, size], [112, 2n]]) {
    view.setBigUint64(offset, value, true);
  }
  view.setUint32(64, 1, true);
  view.setUint32(68, 7, true);
  bytes.set(image, 120);
  return bytes;
}

function fail(why) {
  console.error(`smoke_bench: FAIL — ${why}`);
  process.exit(1);
}

async function main() {
  if (!fs.existsSync(wasmPath)) {
    fail("bench/semulith_verify.wasm is absent — run scripts/build_bench.sh first");
  }
  const { instance } = await WebAssembly.instantiate(fs.readFileSync(wasmPath), {});
  const ex = instance.exports;
  const read = (ptr) => {
    if (ptr === 0) return null;
    const bytes = new Uint8Array(ex.memory.buffer, ptr);
    let end = 0;
    while (bytes[end] !== 0) end += 1;
    return new TextDecoder().decode(bytes.subarray(0, end));
  };
  const run = (guest, mutation) => {
    const text = read(ex.bench_run_guest(guest, mutation));
    const data = JSON.parse(text);
    if (data.error) fail(`bench_run_guest(${guest}, ${mutation}): ${data.error}`);
    return data;
  };

  const guests = [];
  for (let i = 0; i < ex.bench_guest_count(); i += 1) {
    guests.push(read(ex.bench_guest_name(i)));
  }
  const mutations = [];
  for (let i = 0; i < ex.bench_mutation_count(); i += 1) {
    mutations.push(read(ex.bench_mutation_name(i)));
  }
  const none = mutations.indexOf("none");
  if (none < 0) fail("the 'none' model is not exposed");

  let arms = 0;
  for (const name of guests) {
    const g = guests.indexOf(name);
    const clean = run(g, none);
    if (!clean.expectations_met) fail(`${name}: clean run must meet the pinned expectations`);
    if (!clean.census_met) {
      fail(`${name}: clean run must meet the census (${clean.data_crossings} vs pinned ${clean.data_crossings_pinned})`);
    }
    if (clean.divergence !== null) fail(`${name}: clean run must not diverge from itself`);
    arms += 1;
  }

  const divergences = [
    ["guest-control", "zext-addi", 1],
    ["guest-control", "jal-no-link", 7],
    ["guest-control", "jalr-odd-bit", 10],
  ];
  for (const [guest, mutation, at] of divergences) {
    const data = run(guests.indexOf(guest), mutations.indexOf(mutation));
    if (data.expectations_met) fail(`${mutation}: the anchor must break`);
    if (!data.census_met) fail(`${mutation}: the census must stay intact`);
    if (!data.divergence || data.divergence.at !== at) {
      fail(`${mutation}: divergence at ${data.divergence ? data.divergence.at : "none"}, the .9 suite pins ${at}`);
    }
    arms += 1;
  }

  const phantom = run(guests.indexOf("guest-control"), mutations.indexOf("phantom-load"));
  if (!phantom.expectations_met) fail("phantom-load: the architectural trace must still agree");
  if (phantom.divergence !== null) fail("phantom-load: no trace-level divergence is the point");
  if (phantom.census_met || phantom.data_crossings !== 7 || phantom.data_crossings_pinned !== 0) {
    fail(`phantom-load: caught by the census — 7 crossings vs pinned 0, got ${phantom.data_crossings} vs ${phantom.data_crossings_pinned}`);
  }
  arms += 1;

  const gcGuests = [];
  for (let i = 0; i < ex.bench_gc_guest_count(); i += 1) {
    gcGuests.push(read(ex.bench_gc_guest_name(i)));
  }
  const straddle = gcGuests.indexOf("sv39-straddle");
  if (straddle < 0) fail("the runtime view does not offer sv39-straddle");
  let stream = `${read(ex.bench_gc_open(straddle))}\n`;
  for (;;) {
    const chunk = read(ex.bench_gc_step(7));
    if (!chunk) break;
    stream += chunk;
  }
  const digest = require("crypto").createHash("sha256").update(stream).digest("hex");
  const pinned = "dd10b10a3d7c4b510f265b6507d445f172b93217de82b1ff908cfe1f2a2229ca";
  if (digest !== pinned) fail(`sv39-straddle's session stream is not the reviewed one: ${digest}`);
  const registers = JSON.parse(read(ex.bench_gc_registers()));
  if (registers.steps !== 52 || registers.of !== 52) {
    fail(`sv39-straddle's session ran ${registers.steps} of ${registers.of} steps, not 52 of 52`);
  }
  if (read(ex.bench_gc_cause_name(13n)) !== "load page fault"
      || read(ex.bench_gc_cause_name(0x8000000000000005n)) !== "supervisor timer interrupt") {
    fail("the runtime view's cause names are not the summary's");
  }
  arms += 1;

  const openElf = (name, bytes) => {
    const named = new TextEncoder().encode(name);
    const ptr = ex.bench_gc_input(named.length + bytes.length);
    const input = new Uint8Array(ex.memory.buffer, ptr, named.length + bytes.length);
    input.set(named);
    input.set(bytes, named.length);
    return JSON.parse(read(ex.bench_gc_open_elf(named.length)));
  };
  const refused = openElf("short.elf", new Uint8Array([0x7f, 0x45, 0x4c, 0x46]));
  if (!refused.error || !refused.error.startsWith("short.elf: refused")) {
    fail(`a truncated ELF must be refused by name, got ${JSON.stringify(refused)}`);
  }
  const header = openElf("loop.elf", elf(new Uint8Array([0x6f, 0, 0, 0]), 0x80000000n));
  if (header.guest !== "loop.elf" || header.regions[0].base !== "0x0000000080000000"
      || header.regions[0].size !== "0x0000000001000000") {
    fail(`the ELF session's header is not the 16 MiB laboratory: ${JSON.stringify(header)}`);
  }
  const loop = read(ex.bench_gc_step(10)).split("\n").filter((l) => l).map((l) => JSON.parse(l));
  const retired = loop.filter((e) => e.event === "retire");
  if (retired.length !== 10 || retired.some((e, i) => e.step !== i || e.pc !== "0x0000000080000000")) {
    fail(`the ELF session's loop did not retire 10 steps at its entry: ${JSON.stringify(retired)}`);
  }
  arms += 1;

  console.log(`smoke_bench: ok (${arms} arms — clean ${guests.length}, ${divergences.length} trace-level mutants, the census arm, the runtime session, the ELF session)`);
}

main().catch((error) => fail(error));
