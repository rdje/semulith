//! The runtime event stream (`LAB-BENCH.2` slice a): what the engine does while it runs, as
//! data a person, a page or an agent can follow.
//!
//! One event per boundary crossing — every request the hart made of its environment and the
//! answer it got — and one per retired step, each stamped with the step it belongs to. The
//! stream is `semulith-events-v1`: JSON Lines, one object per line, a header first, keys in a
//! fixed order, 64-bit values as `0x`-prefixed hex strings (a JSON number cannot hold them), and
//! no time or host fact, so a run's stream is deterministic and two runs of one guest compare
//! byte for byte.
//!
//! The observer, `run_rv64gc::Watched` with this module's recorder, is a decorator over the environment boundary, the house pattern
//! (`docs/ARCHITECTURE.md` §3 names "a no-op diagnostic observer"): it forwards every request
//! untouched and records the crossing, so an observed run's architectural trace equals the
//! unobserved one — `run_rv64gc`'s tests hold that over the whole corpus. Every crossing names
//! its participants: `from` is the hart (the only initiator today), `to` the region of the
//! header's map that holds the address, or `unmapped`. The hart's own events — trap delivery,
//! xRET, interrupts, wait and wake — happen inside the step and are slice b's.
//!
//! Pure and std-only, like the rest of the crate, so the browser bench's wasm build can carry it
//! (`PORT-WEB`); writing a file is the CLI's.

use crate::guests_rv64gc::Guest;
use crate::report::push_escaped;
use crate::run_rv64gc::{run_guest_watched, Trace, Watch, GUEST_REGION_BYTES};
use semulith_core::env::{AccessWidth, BoundaryError, Failure, Request, Response};
use semulith_core::exec_rv64gc::HartEvent;
use semulith_core::privilege::PrivilegeMode;

/// The stream's format: its header's `format` value.
pub const FORMAT: &str = "semulith-events-v1";

/// The participant every crossing comes from: the one hart.
pub const HART: &str = "hart";

/// The participant an address outside every declared region belongs to.
pub const UNMAPPED: &str = "unmapped";

/// A named region of the environment's address space, as the header declares it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// The participant's name in the stream.
    pub name: &'static str,
    /// The region's first byte address.
    pub base: u64,
    /// Its size in bytes.
    pub size: u64,
}

impl Region {
    /// Does the region hold this byte address? Computed in u128, so no region wraps.
    #[must_use]
    pub fn holds(&self, addr: u64) -> bool {
        addr >= self.base && u128::from(addr) < u128::from(self.base) + u128::from(self.size)
    }
}

/// What a crossing asked for: one kind per boundary request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A 32-bit instruction fetch.
    Fetch,
    /// A 16-bit instruction-parcel fetch.
    FetchParcel,
    /// An explicit read.
    Load,
    /// The read of LR or of an AMO.
    AtomicLoad,
    /// The read of LR, from a hart that tells it from an AMO's.
    LoadReserved,
    /// An explicit write.
    Store,
    /// A store-permission check without a data access (a failed SC).
    StorePermission,
    /// A page-table walk's read of one entry.
    Walk,
}

impl Kind {
    /// The kind's name in the stream.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Fetch => "fetch",
            Self::FetchParcel => "fetch-parcel",
            Self::Load => "load",
            Self::AtomicLoad => "atomic-load",
            Self::LoadReserved => "load-reserved",
            Self::Store => "store",
            Self::StorePermission => "store-permission",
            Self::Walk => "walk",
        }
    }
}

/// How the environment answered a crossing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The bits read: a fetched word or parcel, a load's raw bits, a page-table entry.
    Value(u64),
    /// The store completed.
    Done,
    /// The store permission holds.
    Permitted,
    /// The access touches no declared region.
    AccessFault,
    /// The access is not aligned to its width.
    Misaligned,
    /// The environment broke the boundary contract (a harness finding, never a target answer).
    Violation,
}

impl Answer {
    /// The answer's name in the stream.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Value(_) => "value",
            Self::Done => "done",
            Self::Permitted => "permitted",
            Self::AccessFault => "access-fault",
            Self::Misaligned => "misaligned",
            Self::Violation => "violation",
        }
    }
}

/// One boundary crossing: the request, stamped with its step, and the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crossing {
    /// The step the crossing belongs to (0-based, as the step trace numbers them).
    pub step: u64,
    /// What was asked.
    pub kind: Kind,
    /// The byte address asked about.
    pub addr: u64,
    /// The access width in bits.
    pub bits: u32,
    /// A store's value, masked to its width; `None` for every other kind.
    pub data: Option<u64>,
    /// The environment's answer.
    pub answer: Answer,
}

/// One event of the stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A boundary crossing.
    Crossing(Crossing),
    /// A completed step: its incoming pc, the mode after it, and its register changes in
    /// register order — the step trace's own record.
    Retire {
        /// The step.
        step: u64,
        /// The pc the step fetched at.
        pc: u64,
        /// The privilege mode after the step.
        mode: PrivilegeMode,
        /// `(register, new value)` for each register the step changed.
        writes: Vec<(u8, u64)>,
    },
    /// The hart's own event (slice b): a trap, an interrupt, an xRET, a wait or a wake, after
    /// the step's crossings and before its retirement.
    Hart {
        /// The step.
        step: u64,
        /// What the hart did.
        event: HartEvent,
    },
    /// The run ended on a model error (SEM-02: a harness finding, never a target observation).
    Failed {
        /// The step that failed.
        step: u64,
        /// The error, as the step trace reports it.
        error: String,
    },
}

/// The crossing a request and its answer make, stamped with `step`.
#[must_use]
pub fn crossing(
    step: u64,
    request: Request,
    response: &Result<Response, BoundaryError>,
) -> Crossing {
    let (kind, addr, bits, data) = match request {
        Request::Fetch { addr } => (Kind::Fetch, addr, 32, None),
        Request::FetchParcel { addr } => (Kind::FetchParcel, addr, 16, None),
        Request::Load { width, addr } => (Kind::Load, addr, width.bits(), None),
        Request::AtomicLoad { width, addr } => (Kind::AtomicLoad, addr, width.bits(), None),
        Request::LoadReserved { width, addr } => (Kind::LoadReserved, addr, width.bits(), None),
        Request::Store { width, addr, data } => {
            (Kind::Store, addr, width.bits(), Some(masked(data, width)))
        }
        Request::StorePermission { width, addr } => {
            (Kind::StorePermission, addr, width.bits(), None)
        }
        Request::WalkAccess { addr } => (Kind::Walk, addr, 64, None),
    };
    let answer = match *response {
        Ok(Response::Fetch(word)) => Answer::Value(u64::from(word)),
        Ok(Response::FetchParcel(parcel)) => Answer::Value(u64::from(parcel)),
        Ok(Response::Load(value) | Response::WalkAccess(value)) => Answer::Value(value),
        Ok(Response::StoreDone) => Answer::Done,
        Ok(Response::StorePermitted) => Answer::Permitted,
        Err(BoundaryError::Target(Failure::AccessFault)) => Answer::AccessFault,
        Err(BoundaryError::Target(Failure::Misaligned)) => Answer::Misaligned,
        Err(BoundaryError::Violation(_)) => Answer::Violation,
    };
    Crossing {
        step,
        kind,
        addr,
        bits,
        data,
        answer,
    }
}

/// The bits a store of `width` writes.
fn masked(data: u64, width: AccessWidth) -> u64 {
    if width.bits() >= 64 {
        data
    } else {
        data & ((1u64 << width.bits()) - 1)
    }
}

/// The recorder: a run's [`Watch`] that keeps the stream.
impl Watch for Vec<Event> {
    fn crossing(
        &mut self,
        step: u64,
        request: Request,
        response: &Result<Response, BoundaryError>,
    ) {
        self.push(Event::Crossing(crossing(step, request, response)));
    }

    fn retired(&mut self, step: u64, pc: u64, mode: PrivilegeMode, writes: &[(u8, u64)]) {
        self.push(Event::Retire {
            step,
            pc,
            mode,
            writes: writes.to_vec(),
        });
    }

    fn failed(&mut self, step: u64, error: &str) {
        self.push(Event::Failed {
            step,
            error: error.to_owned(),
        });
    }

    fn hart(&mut self, step: u64, event: HartEvent) {
        self.push(Event::Hart { step, event });
    }
}

/// Run one tracked guest as `run_rv64gc::run_guest` does and record its stream: every
/// boundary crossing, then each step's retirement. The trace is the unobserved run's.
#[must_use]
pub fn run_guest_observed(guest: &Guest) -> (Trace, Vec<Event>) {
    let mut events = Vec::new();
    let trace = run_guest_watched(guest, &mut events);
    (trace, events)
}

/// The region map of a tracked guest's laboratory, as its stream's header declares it.
#[must_use]
pub fn guest_regions(guest: &Guest) -> [Region; 1] {
    [Region {
        name: "memory",
        base: guest.entry,
        size: GUEST_REGION_BYTES as u64,
    }]
}

/// The participant that holds `addr`: the first declared region holding it, or [`UNMAPPED`].
#[must_use]
pub fn participant(regions: &[Region], addr: u64) -> &'static str {
    regions
        .iter()
        .find(|r| r.holds(addr))
        .map_or(UNMAPPED, |r| r.name)
}

fn hex(value: u64) -> String {
    format!("\"0x{value:016x}\"")
}

/// The header line (without its newline): the format, the profile, the guest and the region map.
#[must_use]
pub fn header(profile: &str, guest: &str, regions: &[Region]) -> String {
    let mut out = format!("{{\"format\":\"{FORMAT}\",\"profile\":\"");
    push_escaped(&mut out, profile);
    out.push_str("\",\"guest\":\"");
    push_escaped(&mut out, guest);
    out.push_str("\",\"participants\":[\"");
    out.push_str(HART);
    out.push('"');
    for region in regions {
        out.push_str(",\"");
        push_escaped(&mut out, region.name);
        out.push('"');
    }
    out.push_str(",\"");
    out.push_str(UNMAPPED);
    out.push_str("\"],\"regions\":[");
    for (i, region) in regions.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"name\":\"");
        push_escaped(&mut out, region.name);
        out.push_str(&format!(
            "\",\"base\":{},\"size\":{}}}",
            hex(region.base),
            hex(region.size)
        ));
    }
    out.push_str("]}");
    out
}

/// One event as one line (without its newline), keys in a fixed order.
#[must_use]
pub fn line(event: &Event, regions: &[Region]) -> String {
    match event {
        Event::Crossing(c) => {
            let mut out = format!(
                "{{\"step\":{},\"event\":\"crossing\",\"kind\":\"{}\",\"from\":\"{HART}\",\"to\":\"",
                c.step,
                c.kind.name()
            );
            push_escaped(&mut out, participant(regions, c.addr));
            out.push_str(&format!("\",\"addr\":{},\"bits\":{}", hex(c.addr), c.bits));
            if let Some(data) = c.data {
                out.push_str(&format!(",\"data\":{}", hex(data)));
            }
            out.push_str(&format!(",\"answer\":\"{}\"", c.answer.name()));
            if let Answer::Value(value) = c.answer {
                out.push_str(&format!(",\"value\":{}", hex(value)));
            }
            out.push('}');
            out
        }
        Event::Retire {
            step,
            pc,
            mode,
            writes,
        } => {
            let mut out = format!("{{\"step\":{step},\"event\":\"retire\",\"pc\":{},\"mode\":\"{mode:?}\",\"writes\":[", hex(*pc));
            for (i, (reg, value)) in writes.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&format!("{{\"reg\":\"x{reg}\",\"value\":{}}}", hex(*value)));
            }
            out.push_str("]}");
            out
        }
        Event::Hart { step, event } => match *event {
            HartEvent::Trap { cause, tval, epc, from, to, handler } => format!(
                "{{\"step\":{step},\"event\":\"trap\",\"cause\":{},\"tval\":{},\"epc\":{},\"from\":\"{from:?}\",\"to\":\"{to:?}\",\"handler\":{}}}",
                hex(cause),
                hex(tval),
                hex(epc),
                hex(handler)
            ),
            HartEvent::Interrupt { cause, epc, from, to, handler } => format!(
                "{{\"step\":{step},\"event\":\"interrupt\",\"cause\":{},\"epc\":{},\"from\":\"{from:?}\",\"to\":\"{to:?}\",\"handler\":{}}}",
                hex(cause),
                hex(epc),
                hex(handler)
            ),
            HartEvent::Xret { from, to, target } => format!(
                "{{\"step\":{step},\"event\":\"xret\",\"from\":\"{from:?}\",\"to\":\"{to:?}\",\"target\":{}}}",
                hex(target)
            ),
            HartEvent::Wait { pc } => {
                format!("{{\"step\":{step},\"event\":\"wait\",\"pc\":{}}}", hex(pc))
            }
            HartEvent::Wake => format!("{{\"step\":{step},\"event\":\"wake\"}}"),
        },
        Event::Failed { step, error } => {
            let mut out = format!("{{\"step\":{step},\"event\":\"failed\",\"error\":\"");
            push_escaped(&mut out, error);
            out.push_str("\"}");
            out
        }
    }
}

/// The whole stream: the header, then every event in order, each line ending in a newline.
#[must_use]
pub fn render(profile: &str, guest: &str, regions: &[Region], events: &[Event]) -> String {
    let mut out = header(profile, guest, regions);
    out.push('\n');
    for event in events {
        out.push_str(&line(event, regions));
        out.push('\n');
    }
    out
}

pub mod summary;

#[cfg(test)]
mod tests;
