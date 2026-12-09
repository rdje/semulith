//! A stepping session (`LAB-BENCH.2` slice d): one rv64gc laboratory run a few steps at a time, each
//! call's events numbered as one whole run numbers them, so the lines a session hands out are the
//! lines `semulith run --events` writes for the same program. The bench's runtime view
//! (`bench/runtime.html`) drives it through the wasm exports; it is plain Rust, so the tests hold it
//! natively.
//!
//! A session runs a tracked guest (its 64 KiB laboratory, its declared step count and its fault
//! injection) or any ELF64 RISC-V executable placed in [`ELF_REGION_BYTES`] at [`ELF_BASE`], run for
//! at most [`ELF_STEPS`] steps, the CLI's default budget: the same run as
//! `semulith run FILE --profile rv64gc-lab-v0 --size 0x1000000 --events OUT`.

use semulith_core::env::{BoundaryError, Request, Response};
use semulith_core::exec_rv64gc::HartEvent;
use semulith_core::privilege::PrivilegeMode;
use semulith_core::state_rv64gc::ArchitecturalState;

use crate::elf;
use crate::events::{self, guest_regions, Event, Region};
use crate::fixtures::FlatMemory;
use crate::guests_rv64gc::{Guest, Refusal};
use crate::run_rv64gc::{guest_env, run_from_watched, Watch};

/// The profile every session runs.
pub const PROFILE: &str = "rv64gc-lab-v0";

/// Where an ELF's laboratory begins: where a bare-metal RISC-V program is conventionally linked.
pub const ELF_BASE: u64 = 0x8000_0000;

/// How large an ELF's laboratory is: 16 MiB, room for a small program's code, data and stack, and an
/// allocation a browser grants; a segment outside it is refused by name, as the CLI refuses one.
pub const ELF_REGION_BYTES: u64 = 0x100_0000;

/// How many steps an ELF's session may run: the CLI's default budget.
pub const ELF_STEPS: usize = 1_000_000;

/// One laboratory, its hart, and how far it has run.
pub struct Session {
    name: String,
    regions: Vec<Region>,
    env: FlatMemory,
    state: ArchitecturalState,
    refusals: &'static [Refusal],
    limit: usize,
    done: usize,
    over: bool,
}

/// A watch that keeps the stream with each step offset to the session's count.
struct Offset<'a> {
    base: u64,
    events: &'a mut Vec<Event>,
}

impl Watch for Offset<'_> {
    fn crossing(
        &mut self,
        step: u64,
        request: Request,
        response: &Result<Response, BoundaryError>,
    ) {
        self.events.crossing(self.base + step, request, response);
    }

    fn retired(&mut self, step: u64, pc: u64, mode: PrivilegeMode, writes: &[(u8, u64)]) {
        self.events.retired(self.base + step, pc, mode, writes);
    }

    fn failed(&mut self, step: u64, error: &str) {
        self.events.failed(self.base + step, error);
    }

    fn hart(&mut self, step: u64, event: HartEvent) {
        self.events.hart(self.base + step, event);
    }
}

impl Session {
    /// A cold session at a tracked guest's entry, for its declared step count.
    #[must_use]
    pub fn guest(guest: &'static Guest) -> Self {
        Self {
            name: guest.name.to_owned(),
            regions: guest_regions(guest).to_vec(),
            env: guest_env(guest),
            state: ArchitecturalState::zeroed_at(guest.entry),
            refusals: guest.refusals,
            limit: guest.executed_steps,
            done: 0,
            over: false,
        }
    }

    /// A cold session at an ELF's entry, its `PT_LOAD` segments placed in the laboratory. Refuses an
    /// image the loader refuses, or a segment outside the laboratory, naming why.
    pub fn elf(name: &str, bytes: &[u8]) -> Result<Self, String> {
        let image = elf::parse(bytes, 16).map_err(|why| format!("{name}: refused — {why}"))?;
        let top = ELF_BASE + ELF_REGION_BYTES;
        let mut env = FlatMemory::with_fetch_align(ELF_BASE, ELF_REGION_BYTES as usize, 2);
        for seg in &image.segments {
            let end = seg.paddr.saturating_add(seg.memsz);
            if seg.paddr < ELF_BASE || end > top {
                return Err(format!(
                    "{name}: segment at {:#018x} ({} byte(s)) lies outside the laboratory [{ELF_BASE:#018x}, {top:#018x})",
                    seg.paddr, seg.memsz
                ));
            }
            env.load_image(
                (seg.paddr - ELF_BASE) as usize,
                &bytes[seg.offset..seg.offset + seg.filesz],
            );
        }
        Ok(Self {
            name: name.to_owned(),
            regions: vec![Region {
                name: "memory",
                base: ELF_BASE,
                size: ELF_REGION_BYTES,
            }],
            env,
            state: ArchitecturalState::zeroed_at(image.entry),
            refusals: &[],
            limit: ELF_STEPS,
            done: 0,
            over: false,
        })
    }

    /// The stream's header line, as `semulith run --events` writes it.
    #[must_use]
    pub fn header(&self) -> String {
        events::header(PROFILE, &self.name, &self.regions)
    }

    /// Up to `n` more steps, never past the session's limit or a model error: their event lines,
    /// each newline-terminated, numbered from the session's first step. Empty once the run is over.
    pub fn step(&mut self, n: usize) -> String {
        let budget = if self.over {
            0
        } else {
            n.min(self.limit - self.done)
        };
        if budget == 0 {
            return String::new();
        }
        let mut stream = Vec::new();
        let trace = run_from_watched(
            &mut self.env,
            &mut self.state,
            budget,
            self.refusals,
            &mut Offset {
                base: self.done as u64,
                events: &mut stream,
            },
        );
        self.done += trace.steps.len();
        self.over = trace.failed.is_some() || self.done == self.limit;
        let mut out = String::new();
        for event in &stream {
            out.push_str(&events::line(event, &self.regions));
            out.push('\n');
        }
        out
    }

    /// The hart now: `{"pc":…,"mode":…,"steps":…,"of":…,"over":…,"x":[…32]}`, values as hex strings.
    #[must_use]
    pub fn registers(&self) -> String {
        let x: Vec<String> = (0..32u8)
            .map(|i| format!("\"0x{:016x}\"", self.state.read_x(i)))
            .collect();
        format!(
            "{{\"pc\":\"0x{:016x}\",\"mode\":\"{:?}\",\"steps\":{},\"of\":{},\"over\":{},\"x\":[{}]}}",
            self.state.pc(),
            self.state.mode(),
            self.done,
            self.limit,
            self.over,
            x.join(",")
        )
    }
}

#[cfg(test)]
mod tests;
