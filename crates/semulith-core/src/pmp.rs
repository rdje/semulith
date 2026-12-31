//! Physical memory protection: the regions that a hart's `pmpcfg` and `pmpaddr` registers describe (`MCU-FE310.1`;
//! RVP-MACHINE §2.1.7).
//!
//! The registers are ordinary control registers of the state document, with their fields as data. Two things are not a
//! field's own affair and stand here: which access the regions let through ([`permits`]), and which bits a locked region
//! keeps when software writes them ([`open`]). The granularity is the hart's ([`PrivilegedHart::PMP_GRAIN`]). At four bytes, the
//! smallest that the architecture knows, every address mode can be selected and an address register reads back as it was
//! written; above that its lowest bits show what the mode makes of them ([`shown`]).

use crate::privilege::{self, PrivilegeMode, PrivilegedHart};
use crate::translation::{self, AccessKind};

const PMPCFG0: u16 = 0x3A0;
const PMPADDR0: u16 = 0x3B0;

const WRITE: u8 = 1 << 1;
const LOCKED: u8 = 1 << 7;
/// The register of one processor whose bit n makes region n bind machine mode without a lock (RP2350-DS §3.8.6.2).
const PMPCFGM0: u16 = 0xBD0;

/// How a region's address register is read: the field A of its configuration.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Match {
    Off,
    TopOfRange,
    Four,
    PowerOfTwo,
}

fn mode_of(config: u8) -> Match {
    match (config >> 3) & 0b11 {
        0 => Match::Off,
        1 => Match::TopOfRange,
        2 => Match::Four,
        _ => Match::PowerOfTwo,
    }
}

/// The bits of a region's configuration that an access of this kind needs. An atomic access reads and writes.
fn needs<H: PrivilegedHart>(kind: AccessKind) -> u8 {
    let (read, execute) = if H::PMP_RIGHTS_REVERSED {
        (1 << 2, 1)
    } else {
        (1, 1 << 2)
    };
    match kind {
        AccessKind::Fetch => execute,
        AccessKind::Load => read,
        AccessKind::Store => WRITE,
        AccessKind::Atomic => read | WRITE,
    }
}

/// What the control register at `address` shows of the `value` it holds. In a region of 2^(G+2) bytes or more, the lowest
/// G - 1 bits of the address register mean nothing and read as ones; while the region is off, the lowest G read as zeros
/// (RVP-MACHINE §2.1.7.1.1). The register keeps what was written.
pub fn shown<H: PrivilegedHart>(hart: &H, address: u16, value: u64) -> u64 {
    if !(PMPADDR0..PMPADDR0 + 16).contains(&address) {
        return value;
    }
    match mode_of(config(hart, address - PMPADDR0)) {
        Match::PowerOfTwo => value | low_ones::<H>(),
        _ => value >> H::PMP_GRAIN << H::PMP_GRAIN,
    }
}

/// The lowest G - 1 bits of an address register, or none.
fn low_ones<H: PrivilegedHart>() -> u64 {
    (1 << H::PMP_GRAIN.saturating_sub(1)) - 1
}

/// The configuration byte of region `n`: a 32-bit register holds four of them.
fn config<H: PrivilegedHart>(hart: &H, n: u16) -> u8 {
    (privilege::stored(hart, PMPCFG0 + n / 4) >> (8 * (n % 4))) as u8
}

/// The number of regions: those with an address register of their own.
fn regions<H: PrivilegedHart>(hart: &H) -> u16 {
    (0..16)
        .take_while(|n| hart.csr_index(PMPADDR0 + n).is_some())
        .count() as u16
}

/// The first byte of region `n` and the first byte behind it, which lies above the 32-bit address space for a region that
/// reaches its end.
fn range<H: PrivilegedHart>(hart: &H, n: u16, mode: Match) -> (u64, u64) {
    let own = privilege::stored(hart, PMPADDR0 + n);
    match mode {
        Match::Off => (0, 0),
        Match::TopOfRange => {
            let below = if n == 0 {
                0
            } else {
                privilege::stored(hart, PMPADDR0 + n - 1)
            };
            (below << 2, own << 2)
        }
        Match::Four => (own << 2, (own << 2) + 4),
        Match::PowerOfTwo => {
            // The ones at the low end say how large the region is: none is 8 bytes, one is 16, and so on.
            let own = own | low_ones::<H>();
            let ones = own.trailing_ones();
            let size = 8u64 << ones;
            let base = (own & !((1u64 << (ones + 1)) - 1)) << 2;
            (base, base + size)
        }
    }
}

/// Whether the regions let an access of `bytes` bytes at the physical `address` through. The lowest-numbered region that
/// holds any byte of it decides; it must hold them all (§2.1.7.1.3).
pub fn permits<H: PrivilegedHart>(hart: &H, address: u64, bytes: u64, kind: AccessKind) -> bool {
    let machine = translation::effective_mode(hart, kind).mode == PrivilegeMode::M;
    if machine {
        // Only a locked region binds machine mode, or one that `pmpcfgm0` names, and there is usually none.
        let locked = 0x8080_8080;
        let any = |n| privilege::stored(hart, PMPCFG0 + n) & locked != 0;
        if !(0..4).any(any) && privilege::stored(hart, PMPCFGM0) == 0 {
            return true;
        }
    }
    let end = address + bytes;
    for n in 0..regions(hart) {
        let config = config(hart, n);
        let (from, to) = range(hart, n, mode_of(config));
        if from >= to || end <= from || address >= to {
            continue;
        }
        if address < from || end > to {
            return false;
        }
        let needs = needs::<H>(kind);
        let binds =
            !machine || config & LOCKED != 0 || privilege::stored(hart, PMPCFGM0) >> n & 1 != 0;
        return !binds || config & needs == needs;
    }
    machine
}

/// The bits of the control register at `address` that a write can change. A locked region keeps its configuration and its
/// address register, and the address register before it when that one is its lower bound (§2.1.7.1.2).
pub fn open<H: PrivilegedHart>(hart: &H, address: u16) -> u64 {
    let locked = |n: u16| n < regions(hart) && config(hart, n) & LOCKED != 0;
    if (PMPCFG0..PMPCFG0 + 4).contains(&address) {
        let first = (address - PMPCFG0) * 4;
        return (0..4)
            .filter(|i| !locked(first + i))
            .fold(0, |open, i| open | 0xFF << (8 * i));
    }
    if (PMPADDR0..PMPADDR0 + 16).contains(&address) {
        let n = address - PMPADDR0;
        let bounds_next = locked(n + 1) && mode_of(config(hart, n + 1)) == Match::TopOfRange;
        return if locked(n) || bounds_next {
            0
        } else {
            u64::MAX
        };
    }
    u64::MAX
}

#[cfg(test)]
mod tests;
