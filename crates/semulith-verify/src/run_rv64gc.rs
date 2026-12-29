//! The rv64gc corpus runner — `P4-SYSTEM.2` slice h (the route flip): the verify-side
//! driver that executes the unit's tracked guests through the TRACKED engine
//! (`semulith_core::exec_rv64gc`), where every slice before this one proved the corpus on
//! the scratch harness (`decision_generated-mirror-needs-tracked-input` — the generated
//! modules are tracked now, so the engine that consumes them is too).
//!
//! The composition DELIVERS every target-visible fault (the zicsr refinement), so unlike
//! [`crate::run`] there is no trap stop: a run executes exactly the expectations' declared
//! step count — continuation past a delivered trap into an unprogrammed vector is out of
//! the corpus's vocabulary by convention, and the declared count is what makes the run's
//! end observable. Fetch counts record actual word/parcel boundary requests. Register
//! writes are observed as CHANGES (a register written its own value is no observation —
//! the same comparison rule as the base profile's offline differential).
//!
//! The diagnostic policy's one act lives here, one layer up from the evaluator
//! (`D-RESERVED-DECODE`): a reserved-decode report converts to the delivered
//! illegal-instruction cause with tval the word — the same rule as rv64i's, delivered
//! rather than reported on this composition.

use semulith_core::env::{BoundaryError, Environment, Failure, Request, Response};
use semulith_core::exec_rv64gc::{self, StepRv64gc};
use semulith_core::hart::Hart;
use semulith_core::privilege;
use semulith_core::state_rv64gc::ArchitecturalState;

use crate::fixtures::FlatMemory;
use crate::guests_rv64gc::{Guest, Refusal, RefusalKind, GUESTS};
use crate::model_rv64gc::Model;
use semulith_core::definition_rv64gc::{InsnDef, INSNS};

/// The fetch-request witness: forwards every crossing and counts fetch REQUESTS
/// (successful or faulted — a refused request still crossed the boundary). A C-enabled
/// table issues one parcel for a compressed instruction and two for a 32-bit instruction,
/// unless a fault or another delivery prevents a request.
struct CountFetches<'a, E> {
    inner: &'a mut E,
    fetches: u64,
}

impl<E: Environment> Environment for CountFetches<'_, E> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        if matches!(request, Request::Fetch { .. } | Request::FetchParcel { .. }) {
            self.fetches += 1;
        }
        self.inner.request(request)
    }
}

/// The experiment's TYPED fault injection (`P4-SYSTEM.8` slice c): every request whose kind
/// a declared refusal names and whose bytes intersect its region is answered with an access
/// fault — the environment refusing, never a hook inside an instruction. Everything else
/// forwards untouched.
pub(crate) struct Refusing<'a> {
    pub(crate) inner: &'a mut FlatMemory,
    pub(crate) refusals: &'a [Refusal],
}

/// The bytes a request touches, and the refusal kind it answers to.
fn request_span(request: &Request) -> (RefusalKind, u64, u64) {
    match *request {
        Request::Fetch { addr } => (RefusalKind::Fetch, addr, 4),
        Request::FetchParcel { addr } => (RefusalKind::Fetch, addr, 2),
        // An atomic read is an explicit read, so a `load` refusal answers it too — the
        // generated vocabulary's own reading of the kind, as `store` covers StorePermission.
        Request::Load { width, addr }
        | Request::AtomicLoad { width, addr }
        | Request::LoadReserved { width, addr } => (RefusalKind::Load, addr, width.bytes()),
        Request::Store { width, addr, .. } | Request::StorePermission { width, addr } => {
            (RefusalKind::Store, addr, width.bytes())
        }
        Request::WalkAccess { addr } => (RefusalKind::Walk, addr, 8),
    }
}

/// Does a refusal region answer this request? Intersection of `[addr, addr + len)` with
/// `[base, base + size)`, computed in u128 so no region wraps.
fn refused(refusals: &[Refusal], request: &Request) -> bool {
    let (kind, addr, len) = request_span(request);
    refusals.iter().any(|r| {
        r.kind == kind
            && u128::from(addr) < u128::from(r.base) + u128::from(r.size)
            && u128::from(r.base) < u128::from(addr) + u128::from(len)
    })
}

impl Environment for Refusing<'_> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        if refused(self.refusals, &request) {
            return Err(Failure::AccessFault.into());
        }
        self.inner.request(request)
    }
}

/// One execution boundary: incoming PC, resulting privilege mode and the register
/// CHANGES its effect produced (name, new value), in register order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The fetched pc.
    pub pc: u64,
    /// The mode after the boundary (including trap delivery or xRET).
    pub mode: semulith_core::privilege::PrivilegeMode,
    /// The step's register writes.
    pub writes: Vec<(u8, u64)>,
}

/// A guest's full run: exactly the declared step count, or the model error that ended it
/// early (SEM-02 — a test failure, never a target observation), and the fetch-request
/// count (the no-extraneous-fetch witness).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    /// The executed steps.
    pub steps: Vec<Step>,
    /// The model error, when the run ended on one.
    pub failed: Option<String>,
    /// How many fetch requests the run made (faulted requests included).
    pub fetches: u64,
}

/// Run one tracked guest through the tracked engine: the image at the declared entry,
/// the region the base corpus's fixtures use (64 KiB at the entry — every observation
/// the corpus makes is identical under any size from there to the platform's 2 GiB, the
/// base fixture's own argument), the fetch alignment the profile declares (2 bytes,
/// IALIGN=16 with C), exactly `executed_steps` steps.
#[must_use]
pub fn run_guest(guest: &Guest) -> (Trace, FlatMemory) {
    run_guest_over(guest, INSNS)
}

/// Run a deliberately selected control model over the complete profile.
pub fn run_guest_with_model(guest: &Guest, model: Model) -> Result<(Trace, FlatMemory), String> {
    Ok(run_guest_over(guest, model.table()?))
}

/// The bytes of the one memory region a tracked guest's laboratory declares, at its entry.
pub const GUEST_REGION_BYTES: usize = 0x10000;

/// A tracked guest's laboratory: its image at the declared entry in the one region, under the
/// fetch alignment the profile declares (2 bytes, IALIGN=16 with C).
#[must_use]
pub fn guest_env(guest: &Guest) -> FlatMemory {
    let mut env = FlatMemory::with_fetch_align(guest.entry, GUEST_REGION_BYTES, 2);
    env.load_image(0, guest.image);
    env
}

pub(crate) fn run_guest_over(guest: &Guest, table: &[InsnDef]) -> (Trace, FlatMemory) {
    let mut env = guest_env(guest);
    let mut state = ArchitecturalState::zeroed_at(guest.entry);
    let trace = run_from_over(
        &mut env,
        &mut state,
        guest.executed_steps,
        guest.refusals,
        table,
    );
    (trace, env)
}

/// Continue the declared flat-memory laboratory from its current CPU state.
#[must_use]
pub fn run_from(env: &mut FlatMemory, state: &mut ArchitecturalState, budget: usize) -> Trace {
    run_from_with_refusals(env, state, budget, &[])
}

/// Continue with the same typed fault-injection policy recorded by the guest or snapshot.
#[must_use]
pub fn run_from_with_refusals(
    env: &mut FlatMemory,
    state: &mut ArchitecturalState,
    budget: usize,
    refusals: &[Refusal],
) -> Trace {
    run_from_over(env, state, budget, refusals, INSNS)
}

/// Continue with an explicitly named full-profile control overlay.
pub fn run_from_with_model(
    env: &mut FlatMemory,
    state: &mut ArchitecturalState,
    budget: usize,
    refusals: &[Refusal],
    model: Model,
) -> Result<Trace, String> {
    Ok(run_from_over(env, state, budget, refusals, model.table()?))
}

pub(crate) fn run_from_over<H: Hart>(
    env: &mut FlatMemory,
    state: &mut H,
    budget: usize,
    refusals: &[Refusal],
    table: &[InsnDef],
) -> Trace {
    run_watched_over(env, state, budget, refusals, table, None)
}

/// What a watcher of the run loop sees (`LAB-BENCH.2`): each request the hart made, as the
/// hart saw it (refusals included), and each step's end. The runner knows no event format;
/// [`crate::events`] records one.
pub trait Watch {
    /// The hart made `request` during step `step` and got `response`.
    fn crossing(&mut self, step: u64, request: Request, response: &Result<Response, BoundaryError>);
    /// Step `step` completed: its incoming pc, the mode after it, its register changes.
    fn retired(&mut self, step: u64, pc: u64, mode: privilege::PrivilegeMode, writes: &[(u8, u64)]);
    /// Step `step` ended the run on a model error.
    fn failed(&mut self, step: u64, error: &str);
    /// The hart's own event during step `step`, after the step's crossings (slice b): a trap,
    /// an interrupt, an xRET, a wait or a wake. Ignored unless a watch keeps it.
    fn hart(&mut self, _step: u64, _event: exec_rv64gc::HartEvent) {}
}

/// The decorator that shows a [`Watch`] every crossing of one step: it forwards each request
/// to the environment it wraps, untouched, then reports the request and its answer.
pub struct Watched<'a, E, W: ?Sized> {
    inner: &'a mut E,
    step: u64,
    watch: &'a mut W,
}

impl<'a, E: Environment, W: Watch + ?Sized> Watched<'a, E, W> {
    /// Show `watch` the crossings of step `step` over `inner`.
    pub fn new(inner: &'a mut E, step: u64, watch: &'a mut W) -> Self {
        Self { inner, step, watch }
    }
}

impl<E: Environment, W: Watch + ?Sized> Environment for Watched<'_, E, W> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let response = self.inner.request(request);
        self.watch.crossing(self.step, request, &response);
        response
    }
}

/// Run one tracked guest as [`run_guest`] does while `watch` sees everything it does. The
/// trace is the unwatched run's: the decorator forwards every request untouched.
pub fn run_guest_watched(guest: &Guest, watch: &mut dyn Watch) -> Trace {
    let mut env = guest_env(guest);
    let mut state = ArchitecturalState::zeroed_at(guest.entry);
    run_watched_over(
        &mut env,
        &mut state,
        guest.executed_steps,
        guest.refusals,
        INSNS,
        Some(watch),
    )
}

/// Continue a laboratory from its current CPU state for `budget` steps while `watch` sees
/// everything it does, under the guest's own fault injection (`LAB-BENCH.2` d: the bench's
/// stepping session). Steps are numbered from 0 for each call; the caller offsets them.
pub fn run_from_watched(
    env: &mut FlatMemory,
    state: &mut ArchitecturalState,
    budget: usize,
    refusals: &[Refusal],
    watch: &mut dyn Watch,
) -> Trace {
    run_watched_over(env, state, budget, refusals, INSNS, Some(watch))
}

/// The one run loop, for any hart. With a watch, its decorator is the outermost environment, so the watch
/// sees what the hart saw, refusals included, under the step it belongs to.
fn run_watched_over<H: Hart>(
    env: &mut FlatMemory,
    state: &mut H,
    budget: usize,
    refusals: &[Refusal],
    table: &[InsnDef],
    mut watch: Option<&mut dyn Watch>,
) -> Trace {
    let mut steps = Vec::new();
    let mut failed = None;
    let mut fetches = 0;
    for _ in 0..budget {
        let pc = state.pc();
        let before: Vec<u64> = (0..32).map(|i| state.read_x(i)).collect();
        let mut refusing = Refusing {
            inner: env,
            refusals,
        };
        let mut counting = CountFetches {
            inner: &mut refusing,
            fetches: 0,
        };
        let step = steps.len() as u64;
        let mut hart = Vec::new();
        let outcome = match watch.as_deref_mut() {
            Some(w) => exec_rv64gc::step_observed_over(
                state,
                &mut Watched::new(&mut counting, step, w),
                table,
                &mut hart,
            ),
            None => exec_rv64gc::step_over(state, &mut counting, table),
        };
        fetches += counting.fetches;
        match outcome {
            StepRv64gc::Executed => {}
            StepRv64gc::ReservedDecode { at, word } => {
                // D-RESERVED-DECODE: the diagnostic policy's conversion, one layer up —
                // the delivered illegal-instruction cause, tval the offending word.
                let from = state.mode();
                let handler = privilege::trap_deliver(state, 2, u64::from(word), at);
                hart.push(exec_rv64gc::HartEvent::Trap {
                    cause: 2,
                    tval: u64::from(word),
                    epc: at,
                    from,
                    to: state.mode(),
                    handler,
                });
                state.set_pc(handler);
            }
            StepRv64gc::Failed(error) => {
                let error = format!("{error:?}");
                if let Some(w) = watch.as_deref_mut() {
                    for event in hart.drain(..) {
                        w.hart(step, event);
                    }
                    w.failed(step, &error);
                }
                failed = Some(error);
                break;
            }
        }
        let mut writes = Vec::new();
        for i in 0..32u8 {
            let now = state.read_x(i);
            if now != before[i as usize] {
                writes.push((i, now));
            }
        }
        if let Some(w) = watch.as_deref_mut() {
            for event in hart.drain(..) {
                w.hart(step, event);
            }
            w.retired(step, pc, state.mode(), &writes);
        }
        steps.push(Step {
            pc,
            mode: state.mode(),
            writes,
        });
    }
    Trace {
        steps,
        failed,
        fetches,
    }
}

/// Find a tracked guest by name — the same lookup the base runner's tests use.
#[must_use]
pub fn guest(name: &str) -> &'static Guest {
    GUESTS
        .iter()
        .find(|g| g.name == name)
        .unwrap_or_else(|| panic!("guest {name} is in the generated fixture"))
}

/// The corpus's comparison rule for one guest (the specification-derived writes per step,
/// the never-written registers, the fetch count) — shared by the corpus proof and the
/// contract-check registry (`P4-SYSTEM.9` slice b), so both judge by exactly one rule.
#[cfg(test)]
pub(crate) fn assert_guest_observations(name: &str) {
    let g = guest(name);
    assert_observations(g, &run_guest(g).0);
}

/// The rule itself: what a run of `g` showed against what the guest's record says.
#[cfg(test)]
pub(crate) fn assert_observations(g: &Guest, trace: &Trace) {
    let name = g.name;
    assert!(
        trace.failed.is_none(),
        "{name}: the run ended on a model error: {:?}",
        trace.failed
    );
    assert_eq!(
        trace.steps.len(),
        g.executed_steps,
        "{name}: the trace runs exactly the declared step count"
    );
    for (i, expected) in g.expected.iter().enumerate() {
        assert_eq!(
            expected.step, i,
            "{name}: the fixture's expectations are declared in step order"
        );
        assert_eq!(
            trace.steps[i].writes, expected.writes,
            "{name}: step {i} writes match the specification-derived expectations"
        );
    }
    let mut written: Vec<u8> = trace
        .steps
        .iter()
        .flat_map(|s| s.writes.iter().map(|(r, _)| *r))
        .collect();
    written.sort_unstable();
    for reg in g.never_written {
        assert!(
            !written.contains(reg),
            "{name}: x{reg} must never be written, but the trace wrote it"
        );
    }
    assert_eq!(
        trace.fetches as usize, g.expected_fetches,
        "{name}: the actual word/parcel boundary requests match the declared expectation \
         (faulted requests included; walk faults, interrupts and waiting can prevent requests)"
    );
}

#[cfg(test)]
mod tests;
