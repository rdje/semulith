//! The environment request/response contract — the boundary the CPU crosses and the
//! laboratory implements (`docs/ARCHITECTURE.md` §4: "describes boundary, does not
//! implement board devices").
//!
//! Scope: the `rv64i-lab-env-v0` dispositions (`profiles/rv64i-lab-v0/ENVIRONMENT.md`
//! §"The boundary inventory") — fetch supply, data access, reset, code visibility — plus,
//! for the rv64gc composition, the page-table walk's own read kind ([`Request::WalkAccess`];
//! `OB-GC-ENV-TRANSLATION-INPUTS-V7`). What a machine drives into the hart, its
//! interrupt levels and its time, does not cross here: it is set between two steps
//! ([`crate::inputs`]; `OB-GC-ENV-EVENT-DELIVERY-V7`). So is the report of a device's write to
//! memory, which can end a reservation (`OB-GC-ENV-RESERVATION-EVENTS-V7`).
//!
//! The contract pins, as types rather than prose:
//!
//! - **Widths** (`AccessWidth`): loads/stores of 8/16/32/64 bits, word fetch of 32 and
//!   parcel fetch of 16 (`P4-SYSTEM.12`). Any other width is unrepresentable, which is stronger
//!   than reporting it: a request the contract does not offer cannot be formed.
//! - **Addresses**: bare `u64` byte addresses (OB-ENV-ADDRESS-UNITS). SEM-05: no host
//!   pointer ever stands in for a guest address; the space is one 64-bit byte space
//!   (OB-ADDRESS-SPACE) and address computations wrap modulo 2^64 before they arrive here.
//! - **Failure responses** (`Failure`): the two environment answers that are target-facing
//!   rules — `AccessFault` outside a declared region (OB-ADDRESS-SPACE), `Misaligned` per
//!   OB-MISALIGN-DATA. These are legitimate environment answers, never model errors; the
//!   instruction layer converts them into typed target outcomes (`P1-LAB.5`).
//! - **Contract violations** (`ContractViolation`): the environment broke a rule — a
//!   different family from `Failure`, propagated as `ModelError::ContractViolation`.
//!   Every CPU crossing uses [`request_checked`] to validate response kind and raw
//!   load width before the instruction or translation layer consumes the answer.
//!
//! V2 additionally offers [`Request::StorePermission`], a physical write-permission
//! check without a data access. Failed SC must pass it before retirement; successful
//! SC uses Store's existing permission check. Its only success is StorePermitted.
//!
//! V4 additionally offers [`Request::AtomicLoad`], the read of LR and of an AMO, so a
//! declared device region can refuse an atomic access before any side-effecting read
//! (`rv64gc-lab-env-v4`'s `OB-GC-ENV-DATA-ACCESS-V4`). Main memory answers it exactly as
//! it answers [`Request::Load`], with [`Response::Load`] under the same raw-width rule.
//!
//! Little-endian throughout (REQ-D-ENDIAN, an execution-environment choice this profile
//! pins).

/// Access widths the contract offers: loads/stores of 8, 16, 32, 64 bits (`B`/`H`/`W`/`D`,
/// the load/store mnemonics' suffixes). OB-ENV-ACCESS-WIDTHS. Fetch widths are pinned by
/// their own request variants, rather than an arbitrary access width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessWidth {
    /// 8 bits — `LB`/`LBU`/`SB`.
    B,
    /// 16 bits — `LH`/`LHU`/`SH`.
    H,
    /// 32 bits — `LW`/`LWU`/`SW`, and the fetch width.
    W,
    /// 64 bits — `LD`/`SD`.
    D,
}

impl AccessWidth {
    /// Width in bits.
    #[must_use]
    pub const fn bits(self) -> u32 {
        match self {
            Self::B => 8,
            Self::H => 16,
            Self::W => 32,
            Self::D => 64,
        }
    }

    /// Width in bytes — the alignment granularity and the region-membership unit.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        (self.bits() / 8) as u64
    }
}

/// A request the CPU makes of its environment. One entry point keeps the fixture story
/// honest: every crossing of the boundary is a value that can be scripted, counted and
/// replayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// The implicit instruction read: 32 bits at `addr` (OB-ENV-FETCH-SUPPLY — exactly
    /// 32 bits, never more, never fewer; the harness performs no fetch the model did not
    /// request and no fetch has a side effect).
    Fetch {
        /// Address of the instruction unit; aligned to the profile's IALIGN.
        addr: u64,
    },
    /// An implicit instruction read of exactly one 16-bit little-endian parcel.
    /// Used by the C-enabled profile; never reads the following parcel. The CPU
    /// decides from bits `[1:0]` whether another parcel is architecturally needed.
    /// `P4-SYSTEM.12`; the effective contract records belong to v2.
    FetchParcel {
        /// Byte address of the parcel; must be two-byte aligned.
        addr: u64,
    },
    /// An explicit read of `width` bits at `addr`.
    Load {
        /// Width of the access.
        width: AccessWidth,
        /// Byte address; must be aligned to `width`.
        addr: u64,
    },
    /// The explicit read of an atomic instruction — LR, or the read half of an AMO — of
    /// `width` bits at `addr`. A kind of its own, never a plain [`Request::Load`], so an
    /// environment can tell an atomic access from a load before it reads: a declared
    /// device region refuses it with an access fault and no side effect. Main memory
    /// answers it as it answers `Load`, with [`Response::Load`]. `rv64gc-lab-env-v4` owns
    /// this additive boundary operation (`P4-SYSTEM.20` slice e).
    AtomicLoad {
        /// Width of the access: `W` or `D`, the A extension's two.
        width: AccessWidth,
        /// Physical byte address; must be aligned to `width`.
        addr: u64,
    },
    /// The read of a load-reserved, from a hart whose machine tells it from an AMO's: a memory can take the one and refuse
    /// the other (`MCU-FE310.1`). Such a hart says so with [`crate::hart::Hart::load_reserved`]. Every other hart asks with
    /// [`Request::AtomicLoad`] for both, and its machine never meets this kind. Where it is answered, it is as a `Load`.
    LoadReserved {
        /// Width of the access.
        width: AccessWidth,
        /// Physical byte address; must be aligned to `width`.
        addr: u64,
    },
    /// An explicit write of the low `width` bits of `data` at `addr`.
    Store {
        /// Width of the access.
        width: AccessWidth,
        /// Byte address; must be aligned to `width`.
        addr: u64,
        /// Value; the access writes `data & (2^width - 1)`, little-endian.
        data: u64,
    },
    /// Validate permission for a physical store of `width` at `addr`, without
    /// reading or writing any bytes. A nonmatching SC uses this after translation:
    /// A12.1.2 forbids retirement without permission even when no Store occurs.
    /// `rv64gc-lab-env-v2` owns this additive boundary operation.
    StorePermission {
        /// Width whose entire byte span must permit a store.
        width: AccessWidth,
        /// Physical byte address, naturally aligned to the width.
        addr: u64,
    },
    /// An implicit page-table-WALK access: the translation machinery's own 8-byte
    /// read of a page-table entry at a PHYSICAL `addr` (P4-SYSTEM.3 decision 6 — the
    /// D-FETCH-IMPLICIT precedent applied: an implicit access is observable as its own
    /// request kind, never silently as a data `Load`). Read-only by construction:
    /// the profile implements Svade, so a walk never writes a PTE, and a walk write
    /// would be a description defect, not a boundary shape. The formal contract
    /// wording of this vocabulary is `rv64gc-lab-env-v1`'s
    /// `OB-GC-ENV-TRANSLATION-INPUTS` (P4-SYSTEM.9 — versioned, not edited).
    WalkAccess {
        /// Physical address of the PTE; must be 8-byte aligned.
        addr: u64,
    },
}

/// The environment's success answer to a [`Request`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Response {
    /// The fetched instruction word.
    Fetch(u32),
    /// Exactly one 16-bit instruction parcel, without sign extension.
    FetchParcel(u16),
    /// The read value of a [`Request::Load`] or a [`Request::AtomicLoad`]: exactly `width`
    /// raw bits, little-endian assembled, **not** extended — sign/zero extension into XLEN
    /// is the instruction layer's rule (REQ-D-LOAD-EXT), not the boundary's.
    Load(u64),
    /// The store completed.
    StoreDone,
    /// The requested physical store permission is valid; no bytes were accessed.
    StorePermitted,
    /// The page-table entry a walk access read: exactly 64 raw bits, little-endian.
    WalkAccess(u64),
}

/// Target-facing failure responses — legitimate environment answers under named target
/// rules, which the instruction layer (`P1-LAB.5`/`.8`) converts into typed target
/// outcomes. Never model errors (SEM-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The access touches no declared region (OB-ADDRESS-SPACE). Every region the
    /// laboratory declares is main memory (OB-MAIN-VS-IO), so access-fault is never
    /// substituted for a side-effecting region's behavior. Under `rv64gc-lab-env-v4` a
    /// declared device region also answers an `AtomicLoad`, a fetch or a walk read with
    /// it, before any side effect.
    AccessFault,
    /// The access is not aligned to its width (OB-MISALIGN-DATA — raised, not handled
    /// invisibly, in this profile).
    Misaligned,
}

/// The environment broke the contract. Distinct from [`Failure`] in kind, not just name:
/// a `Failure` answers the CPU under a target rule; a `ContractViolation` reports the
/// environment (or a fixture standing in for it) to the harness. `P1-LAB.5` integrates
/// this family into `ModelError::ContractViolation`, never a target exception.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContractViolation {
    /// A startup fixture auditor found retained or incorrectly reconstructed cold state.
    /// This is checked before the first CPU fetch, not inferred from instruction behavior.
    ResetStateMismatch {
        /// The state owner or view whose independent reset witness did not match.
        component: &'static str,
        /// Integer/FP register number or memory-byte offset, when applicable.
        index: Option<usize>,
    },
    /// An adapter attempted event delivery while answering a memory request.
    EventDuringRequest {
        /// The in-flight request at the forbidden delivery point.
        request: Request,
    },
    /// A success answer belongs to another request kind.
    WrongResponseKind {
        /// The request the CPU issued.
        request: Request,
        /// The incompatible answer supplied by the environment.
        response: Response,
    },
    /// A raw load answer contains nonzero bits above its requested width.
    LoadValueOutOfWidth {
        /// The width requested by the CPU.
        width: AccessWidth,
        /// The unmodified invalid answer, retained for diagnosis.
        value: u64,
    },
    /// A fixture auditor observed a value different from its independent memory witness.
    /// The CPU cannot infer this from response shape alone.
    ResponseValueMismatch {
        /// The request whose value was checked.
        request: Request,
        /// The response prescribed by the fixture's independent witness.
        expected: Response,
        /// The provider's unmodified response.
        arrived: Response,
    },
    /// A fixture auditor saw a declared device region answer a request it must refuse — an
    /// atomic read, a store-permission check, a fetch, a page-table read, or an access of a
    /// width or extent the region does not declare — or take a side effect while refusing
    /// one (`rv64gc-lab-env-v4`'s `OB-GC-ENV-DATA-ACCESS-V4`). The CPU cannot infer this
    /// from the answer's shape: the region map is the auditor's witness.
    DeviceRefusalBroken {
        /// The request the region had to refuse without a side effect.
        request: Request,
    },
    /// A scripted environment was asked something its script does not say: the scripted
    /// request and the request that arrived differ. `scripted` is what the fixture was
    /// told to expect, `arrived` is what crossed the boundary.
    ResponseMismatch {
        /// The request the script pairs with its next response.
        scripted: Request,
        /// The request that actually arrived.
        arrived: Request,
    },
    /// A request arrived after the script ended — the fixture has no declared answer and
    /// must not invent one.
    ScriptExhausted,
}

/// Everything a boundary crossing can return: the target-facing failures and the
/// contract violations, kept apart by construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryError {
    /// A legitimate, target-facing environment failure.
    Target(Failure),
    /// The environment violated the contract.
    Violation(ContractViolation),
}

impl From<Failure> for BoundaryError {
    fn from(failure: Failure) -> Self {
        Self::Target(failure)
    }
}

impl From<ContractViolation> for BoundaryError {
    fn from(violation: ContractViolation) -> Self {
        Self::Violation(violation)
    }
}

/// The environment boundary a CPU executes against. The laboratory (`semulith-verify`)
/// implements this for tests; a board would implement it after the CPU gate (SCP-03).
/// Implementors answer every request; they never initiate one — the CPU drives.
pub trait Environment {
    /// Cross the boundary once.
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError>;
}

/// Cross the CPU boundary and validate its success answer in one place.
///
/// Target-facing failures and already typed violations pass through unchanged.
/// Wrong answer kinds and over-wide raw loads — plain or atomic — are provider contract
/// violations; they must not become target exceptions or silently truncated usable data.
pub fn request_checked<E: Environment + ?Sized>(
    env: &mut E,
    request: Request,
) -> Result<Response, BoundaryError> {
    let response = env.request(request)?;
    let kind_matches = match request {
        Request::Fetch { .. } => matches!(response, Response::Fetch(_)),
        Request::FetchParcel { .. } => matches!(response, Response::FetchParcel(_)),
        Request::Load { .. } | Request::AtomicLoad { .. } | Request::LoadReserved { .. } => {
            matches!(response, Response::Load(_))
        }
        Request::Store { .. } => matches!(response, Response::StoreDone),
        Request::StorePermission { .. } => matches!(response, Response::StorePermitted),
        Request::WalkAccess { .. } => matches!(response, Response::WalkAccess(_)),
    };
    if !kind_matches {
        return Err(ContractViolation::WrongResponseKind { request, response }.into());
    }
    if let (
        Request::Load { width, .. }
        | Request::AtomicLoad { width, .. }
        | Request::LoadReserved { width, .. },
        Response::Load(value),
    ) = (request, response)
    {
        if width.bits() < 64 && value >> width.bits() != 0 {
            return Err(ContractViolation::LoadValueOutOfWidth { width, value }.into());
        }
    }
    Ok(response)
}

/// Where an adapter proposes to supply an event. Location permission does not
/// authorize an event source; this laboratory still supplies no external IRQs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventDeliveryPoint {
    /// The previous step has ended and the next step has not begun.
    BetweenInstructions,
    /// The CPU is waiting for an answer to this request.
    DuringRequest(Request),
}

/// Validate an adapter's declared delivery location. Adapters must call this
/// before applying an event; it cannot detect hidden mutation by arbitrary code.
pub fn check_event_delivery(point: EventDeliveryPoint) -> Result<(), ContractViolation> {
    match point {
        EventDeliveryPoint::BetweenInstructions => Ok(()),
        EventDeliveryPoint::DuringRequest(request) => {
            Err(ContractViolation::EventDuringRequest { request })
        }
    }
}

#[cfg(test)]
mod tests;
