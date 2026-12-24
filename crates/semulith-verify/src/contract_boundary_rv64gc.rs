//! Direct, typed evidence for the GC laboratory's environment assumptions.
//!
//! These fixtures use hand-selected boundary values and the real interpreter.
//! Violating providers must reach the contract-error channel without delivering
//! an architectural exception. Pending-source fixtures also exercise ignored
//! architectural writes, which are not provider violations. The registry names
//! each positive/negative check.

use semulith_core::env::{
    AccessWidth, BoundaryError, ContractViolation, Environment, Failure, Request, Response,
};
use semulith_core::exec_rv64gc::{self, StepRv64gc};
use semulith_core::outcome::ModelError;
use semulith_core::state_rv64gc::{
    ArchitecturalState, PrivilegeMode, CSR_MCAUSE, CSR_MEPC, CSR_MTVAL, CSR_SATP,
};

use crate::fixtures::{FlatMemory, ScriptedEnv};

mod data_access;
mod device_regions;
mod event_delivery;
mod interrupt_sources;
mod ordering;
mod reservation_events;
mod reset;
mod virtual_time;

/// Compare a fixture provider with its independently specified response witness.
fn response_matches(
    request: Request,
    expected: Response,
    arrived: Response,
) -> Result<Response, BoundaryError> {
    if arrived != expected {
        return Err(ContractViolation::ResponseValueMismatch {
            request,
            expected,
            arrived,
        }
        .into());
    }
    Ok(arrived)
}

/// A named direct boundary check, rather than an unrelated passing guest.
#[derive(Clone, Copy, Debug)]
pub enum BoundaryCheck {
    /// No external sources; STCE selects software or comparator pending.
    InterruptSourcesPositive,
    /// Forbidden pending writes are ignored, with exact raw-owner witnesses.
    InterruptSourcesNegative,
    /// Every declared cold-state owner and CSR view is reconstructed before fetch.
    ResetPositive,
    /// Retained or malformed cold state fails the independent startup auditor.
    ResetNegative,
    /// Physical byte-address requests and their exact supplied values.
    AddressUnitsPositive,
    /// Wrong units, narrowed addresses and untranslated addresses are violations.
    AddressUnitsNegative,
    /// Exact B/H/W/D values, atomic reads, low-width stores, whole-region access behavior,
    /// and a declared device region's answers and refusals.
    DataAccessPositive,
    /// Malformed success shapes, a reversed-byte provider and a device that does not refuse
    /// cleanly are typed violations.
    DataAccessNegative,
    /// `time` is the machine's where it drives one, else the cycle count; the comparator follows it.
    VirtualTimePositive,
    /// Waiting, or writing mcycle, moves only the clocks it may.
    VirtualTimeNegative,
    /// Pending evaluation and timer wake occur between instructions.
    EventDeliveryPositive,
    /// An adapter's attempted in-request delivery is a typed contract violation.
    EventDeliveryNegative,
    /// A device's reported write ends a reservation exactly if it touches a reserved byte.
    ReservationEventsPositive,
    /// A write that is not reported, or not as it was made, gives an SC the wrong answer.
    ReservationEventsNegative,
    /// One-hart store/load/AMO order, immediate instruction visibility, and a device's write
    /// between two steps.
    OrderingPositive,
    /// Acknowledged discarded stores and a stale fetch cache are typed violations.
    OrderingNegative,
}

impl BoundaryCheck {
    /// Run the exact fixture bound by the contract registry.
    pub fn run(self) -> Result<(), String> {
        match self {
            Self::InterruptSourcesPositive => interrupt_sources::positive(),
            Self::InterruptSourcesNegative => interrupt_sources::negative(),
            Self::ResetPositive => reset::positive(),
            Self::ResetNegative => reset::negative(),
            Self::AddressUnitsPositive => address_units_positive(),
            Self::AddressUnitsNegative => address_units_negative(),
            Self::DataAccessPositive => data_access::positive(),
            Self::DataAccessNegative => data_access::negative(),
            Self::EventDeliveryPositive => event_delivery::positive(),
            Self::EventDeliveryNegative => event_delivery::negative(),
            Self::VirtualTimePositive => virtual_time::positive(),
            Self::VirtualTimeNegative => virtual_time::negative(),
            Self::ReservationEventsPositive => reservation_events::positive(),
            Self::ReservationEventsNegative => reservation_events::negative(),
            Self::OrderingPositive => ordering::positive(),
            Self::OrderingNegative => ordering::negative(),
        }
    }
}

// VA and PA differ, and every physical address has nonzero bits above bit 31.
// VA 0x0040_0000 has VPN[2:0] = [0, 2, 0]; the L1 PTE is at L1 + 16.
const VA: u64 = 0x0040_0000;
const ROOT: u64 = 0x1_0000_1000;
const L1: u64 = 0x1_0000_2000;
const L0: u64 = 0x1_0000_3000;
const PA: u64 = 0x1_0000_4000;

#[derive(Clone, Copy)]
enum Mapping {
    Exact,
    DataWordIndex,
    WalkTruncated32,
    FetchVirtual,
}

/// A provider adapter whose deliberate address distortion is checked by its
/// independent, exact request script. This is a verification fixture only.
struct AddressProvider {
    inner: ScriptedEnv,
    mapping: Mapping,
}

impl Environment for AddressProvider {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let arrived = match (self.mapping, request) {
            (Mapping::DataWordIndex, Request::Load { width, addr }) => Request::Load {
                width,
                addr: addr / 4,
            },
            (Mapping::DataWordIndex, Request::StorePermission { width, addr }) => {
                Request::StorePermission {
                    width,
                    addr: addr / 4,
                }
            }
            (Mapping::WalkTruncated32, Request::WalkAccess { addr }) => Request::WalkAccess {
                addr: u64::from(addr as u32),
            },
            (Mapping::FetchVirtual, Request::FetchParcel { addr }) => Request::FetchParcel {
                addr: VA + (addr - PA),
            },
            _ => request,
        };
        self.inner.request(arrived)
    }
}

fn scripted_step(
    mapping: Mapping,
    access_failure: bool,
    permission: bool,
) -> (ArchitecturalState, StepRv64gc, usize) {
    let mut state = ArchitecturalState::zeroed_at(VA);
    state.set_mode(PrivilegeMode::S);
    state.write_csr(CSR_SATP, (8 << 60) | (ROOT >> 12));
    state.write_x(5, VA + if permission { 8 } else { 11 });
    // LB x6, 0(x5) = 0x00028303. Svade leaf: V/R/W/X/A/D set, U/G clear.
    let mut script = vec![
        (
            Request::WalkAccess { addr: ROOT },
            Ok(Response::WalkAccess(((L1 >> 12) << 10) | 1)),
        ),
        (
            Request::WalkAccess { addr: L1 + 16 },
            Ok(Response::WalkAccess(((L0 >> 12) << 10) | 1)),
        ),
        (
            Request::WalkAccess { addr: L0 },
            Ok(Response::WalkAccess(((PA >> 12) << 10) | 0xcf)),
        ),
        (
            Request::FetchParcel { addr: PA },
            Ok(Response::FetchParcel(if permission {
                0xa32f
            } else {
                0x8303
            })),
        ),
        (
            Request::FetchParcel { addr: PA + 2 },
            Ok(Response::FetchParcel(if permission {
                0x1802
            } else {
                0x0002
            })),
        ),
        (
            if permission {
                Request::StorePermission {
                    width: AccessWidth::W,
                    addr: PA + 8,
                }
            } else {
                Request::Load {
                    width: AccessWidth::B,
                    addr: PA + 11,
                }
            },
            Ok(if permission {
                Response::StorePermitted
            } else {
                Response::Load(0xee)
            }),
        ),
    ];
    if access_failure {
        script[0].1 = Err(Failure::AccessFault);
    }
    let mut provider = AddressProvider {
        inner: ScriptedEnv::new(script),
        mapping,
    };
    let outcome = exec_rv64gc::step(&mut state, &mut provider);
    (state, outcome, provider.inner.remaining())
}

fn address_units_positive() -> Result<(), String> {
    let mut memory = FlatMemory::with_fetch_align(PA, 16, 2);
    memory.load_image(
        0,
        &[
            0x03, 0x83, 0x02, 0x00, 0xaa, 0xbb, 0xcc, 0xdd, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66,
            0x77, 0x88,
        ],
    );
    for (request, expected) in [
        (
            Request::FetchParcel { addr: PA + 2 },
            Response::FetchParcel(0x0002),
        ),
        (
            Request::Load {
                width: AccessWidth::B,
                addr: PA + 5,
            },
            Response::Load(0xbb),
        ),
        (
            Request::Load {
                width: AccessWidth::H,
                addr: PA + 6,
            },
            Response::Load(0xddcc),
        ),
        (
            Request::Load {
                width: AccessWidth::D,
                addr: PA + 8,
            },
            Response::Load(0x8877_6655_4433_2211),
        ),
        (
            Request::WalkAccess { addr: PA + 8 },
            Response::WalkAccess(0x8877_6655_4433_2211),
        ),
        (
            Request::Store {
                width: AccessWidth::B,
                addr: PA + 5,
                data: 0x1234,
            },
            Response::StoreDone,
        ),
    ] {
        let actual = memory.request(request);
        if actual != Ok(expected) {
            return Err(format!(
                "byte address {request:?}: expected {expected:?}, got {actual:?}"
            ));
        }
    }
    if memory.bytes()[4..7] != [0xaa, 0x34, 0xcc] {
        return Err("byte store changed the wrong offset or neighboring bytes".into());
    }
    let (state, outcome, remaining) = scripted_step(Mapping::Exact, false, false);
    if outcome != StepRv64gc::Executed
        || remaining != 0
        || state.pc() != VA + 4
        || state.read_x(6) != 0xffff_ffff_ffff_ffee
    {
        return Err(format!(
            "physical Sv39 LB: {outcome:?}, remaining={remaining}, pc={:#x}, x6={:#x}",
            state.pc(),
            state.read_x(6)
        ));
    }
    let (state, outcome, remaining) = scripted_step(Mapping::Exact, false, true);
    if outcome != StepRv64gc::Executed
        || remaining != 0
        || state.pc() != VA + 4
        || state.read_x(6) != 1
    {
        return Err(format!(
            "physical Sv39 SC permission: {outcome:?}, remaining={remaining}"
        ));
    }
    Ok(())
}

fn address_units_negative() -> Result<(), String> {
    for (mapping, scripted, arrived) in [
        (
            Mapping::DataWordIndex,
            Request::Load {
                width: AccessWidth::B,
                addr: PA + 11,
            },
            Request::Load {
                width: AccessWidth::B,
                addr: (PA + 11) / 4,
            },
        ),
        (
            Mapping::WalkTruncated32,
            Request::WalkAccess { addr: ROOT },
            Request::WalkAccess { addr: 0x1000 },
        ),
        (
            Mapping::FetchVirtual,
            Request::FetchParcel { addr: PA },
            Request::FetchParcel { addr: VA },
        ),
    ] {
        let (state, outcome, _) = scripted_step(mapping, false, false);
        let expected = StepRv64gc::Failed(ModelError::ContractViolation(
            ContractViolation::ResponseMismatch { scripted, arrived },
        ));
        if outcome != expected
            || state.pc() != VA
            || state.mode() != PrivilegeMode::S
            || state.read_x(6) != 0
            || state.read_csr(CSR_MCAUSE) != 0
            || state.read_csr(CSR_MEPC) != 0
            || state.read_csr(CSR_MTVAL) != 0
        {
            return Err(format!(
                "address violation: expected {expected:?} without trap/effect, got {outcome:?}"
            ));
        }
    }
    let scripted = Request::StorePermission {
        width: AccessWidth::W,
        addr: PA + 8,
    };
    let arrived = Request::StorePermission {
        width: AccessWidth::W,
        addr: (PA + 8) / 4,
    };
    let (state, outcome, _) = scripted_step(Mapping::DataWordIndex, false, true);
    if outcome
        != StepRv64gc::Failed(ModelError::ContractViolation(
            ContractViolation::ResponseMismatch { scripted, arrived },
        ))
        || state.pc() != VA
        || state.mode() != PrivilegeMode::S
        || state.read_x(6) != 0
        || state.read_csr(CSR_MCAUSE) != 0
        || state.read_csr(CSR_MEPC) != 0
        || state.read_csr(CSR_MTVAL) != 0
    {
        return Err(format!(
            "permission byte-address violation changed state: {outcome:?}"
        ));
    }
    // A legitimate physical access failure still delivers a target exception.
    let (state, outcome, _) = scripted_step(Mapping::Exact, true, false);
    if outcome != StepRv64gc::Executed
        || state.mode() != PrivilegeMode::M
        || state.read_csr(CSR_MCAUSE) != 1
        || state.read_csr(CSR_MEPC) != VA
        || state.read_csr(CSR_MTVAL) != VA
        || state.read_x(6) != 0
    {
        return Err(format!(
            "legitimate walk access failure lost its target exception: {outcome:?}"
        ));
    }
    Ok(())
}
