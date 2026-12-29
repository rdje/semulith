//! What every board does alike: find where a request goes, answer it from RAM, and run its hart.
use crate::ram::Ram;
use semulith_core::env::{AccessWidth, Environment, Failure, Request, Response};
use semulith_core::exec_rv64gc::{self, HartEvent, HartObserver, StepRv64gc};
use semulith_core::outcome::ModelError;
use semulith_core::privilege;
use semulith_core::state_rv64gc::ArchitecturalState;

/// One region of the physical address map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// The region's first byte.
    pub base: u64,
    /// Its length in bytes.
    pub size: u64,
}

impl Region {
    /// The offset of `addr` in the region, when all `len` bytes from it lie inside.
    #[must_use]
    pub fn offset(self, addr: u64, len: u64) -> Option<u64> {
        let offset = addr.checked_sub(self.base)?;
        (len <= self.size && offset <= self.size - len).then_some(offset)
    }
}

/// Hold an access at a device to an aligned word of 32 bits, for a device that takes nothing else.
///
/// # Errors
/// [`Failure::Misaligned`] for an offset that is not a multiple of the width, and [`Failure::AccessFault`] for
/// another width.
pub(crate) fn one_word(offset: u64, width: AccessWidth) -> Result<(), Failure> {
    if !offset.is_multiple_of(width.bytes()) {
        Err(Failure::Misaligned)
    } else if width == AccessWidth::W {
        Ok(())
    } else {
        Err(Failure::AccessFault)
    }
}

/// An address range that does not lie wholly inside the board's RAM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutsideRam;

/// The address and the width of what `request` touches.
///
/// # Errors
/// [`Failure::Misaligned`], before any region is asked. An instruction starts at any even
/// address: the processor has the C extension.
pub(crate) fn target(request: Request) -> Result<(u64, AccessWidth), Failure> {
    let (addr, width) = match request {
        Request::Fetch { addr } => (addr, AccessWidth::W),
        Request::FetchParcel { addr } => (addr, AccessWidth::H),
        Request::WalkAccess { addr } => (addr, AccessWidth::D),
        Request::Load { width, addr }
        | Request::AtomicLoad { width, addr }
        | Request::LoadReserved { width, addr }
        | Request::Store { width, addr, .. }
        | Request::StorePermission { width, addr } => (addr, width),
    };
    let align = match request {
        Request::Fetch { .. } => 2,
        _ => width.bytes(),
    };
    if addr.is_multiple_of(align) {
        Ok((addr, width))
    } else {
        Err(Failure::Misaligned)
    }
}

/// RAM's answer to `request`, which touches the `len` bytes from offset `at`.
pub(crate) fn memory(ram: &mut Ram, request: Request, at: usize, len: usize) -> Response {
    match request {
        Request::Fetch { .. } => Response::Fetch(ram.value(at, len) as u32),
        Request::FetchParcel { .. } => Response::FetchParcel(ram.value(at, len) as u16),
        Request::Load { .. } | Request::AtomicLoad { .. } | Request::LoadReserved { .. } => {
            Response::Load(ram.value(at, len))
        }
        Request::WalkAccess { .. } => Response::WalkAccess(ram.value(at, len)),
        Request::StorePermission { .. } => Response::StorePermitted,
        Request::Store { data, .. } => {
            ram.set(at, len, data);
            Response::StoreDone
        }
    }
}

/// One step of `hart` on `board`, with the hart's own events reported to `seen`.
///
/// # Errors
/// The processor's model or its contract failed. Never the guest's doing.
pub(crate) fn step(
    board: &mut impl Environment,
    hart: &mut ArchitecturalState,
    seen: &mut dyn HartObserver,
) -> Result<(), ModelError> {
    match exec_rv64gc::step_observed(hart, board, seen) {
        StepRv64gc::Executed => {}
        // D-RESERVED-DECODE: the profile delivers a word with no meaning as an illegal
        // instruction, and leaves that act to the layer that runs the hart.
        StepRv64gc::ReservedDecode { at, word } => {
            let from = hart.mode();
            let handler = privilege::trap_deliver(hart, 2, u64::from(word), at);
            seen.event(HartEvent::Trap {
                cause: 2,
                tval: u64::from(word),
                epc: at,
                from,
                to: hart.mode(),
                handler,
            });
            hart.set_pc(handler);
        }
        StepRv64gc::Failed(error) => return Err(error),
    }
    Ok(())
}
