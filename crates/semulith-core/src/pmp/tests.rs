use super::*;
use crate::privilege::{csr_read, csr_write};
use crate::state_e31::{ArchitecturalState, CSR_MSTATUS};
use AccessKind::{Atomic, Fetch, Load, Store};

const BASE: u64 = 0x8000_0000;
const R: u64 = 1;
const W: u64 = 2;
const X: u64 = 4;
const TOR: u64 = 1 << 3;
const NA4: u64 = 2 << 3;
const NAPOT: u64 = 3 << 3;
const L: u64 = 1 << 7;

/// A hart in user mode with these regions: (region, configuration, address register).
fn hart(regions: &[(u16, u64, u64)]) -> ArchitecturalState {
    let mut hart = ArchitecturalState::zeroed_at(BASE);
    for &(n, _, address) in regions {
        csr_write(&mut hart, 0x3B0 + n, address).unwrap();
    }
    for &(n, config, _) in regions {
        let (register, shift) = (0x3A0 + n / 4, 8 * (n % 4));
        let old = csr_read(&hart, register).unwrap();
        csr_write(
            &mut hart,
            register,
            old & !(0xFF << shift) | config << shift,
        )
        .unwrap();
    }
    hart.set_mode(PrivilegeMode::U);
    hart
}

/// The first and the last byte that a load of one byte may read, found by trying each address of a window.
fn window(hart: &ArchitecturalState, from: u64, to: u64) -> Vec<u64> {
    (from..to).filter(|a| permits(hart, *a, 1, Load)).collect()
}

#[test]
fn without_a_region_machine_mode_reaches_everything_and_user_mode_nothing() {
    let mut h = hart(&[]);
    for kind in [Fetch, Load, Store, Atomic] {
        assert!(!permits(&h, BASE, 4, kind));
    }
    h.set_mode(PrivilegeMode::M);
    for kind in [Fetch, Load, Store, Atomic] {
        assert!(permits(&h, BASE, 4, kind));
    }
}

#[test]
fn each_address_mode_covers_its_range_to_the_byte() {
    let at = BASE >> 2;
    let bytes = |from: u64, n: u64| (from..from + n).collect::<Vec<_>>();
    let (low, high) = (BASE - 64, BASE + 192);
    // four bytes
    assert_eq!(
        window(&hart(&[(0, R | NA4, at + 1)]), low, high),
        bytes(BASE + 4, 4)
    );
    // a power of two: 8, 16, 32 and 64 bytes
    for (ones, size) in [(0u64, 8u64), (1, 16), (3, 32), (7, 64)] {
        let h = hart(&[(0, R | NAPOT, at | ones)]);
        assert_eq!(window(&h, low, high), bytes(BASE, size), "{size} bytes");
    }
    // the top of a range, over the address register before it; and from zero in region 0
    let h = hart(&[(2, 0, at + 2), (3, R | TOR, at + 5)]);
    assert_eq!(window(&h, low, high), bytes(BASE + 8, 12));
    let h = hart(&[(0, R | TOR, 3)]);
    assert_eq!(window(&h, 0, 64), bytes(0, 12));
    // a range whose top is not above its bottom holds nothing
    let h = hart(&[(2, 0, at + 5), (3, R | TOR, at + 5)]);
    assert_eq!(window(&h, low, high), []);
    let h = hart(&[(2, 0, at + 6), (3, R | TOR, at + 5)]);
    assert_eq!(window(&h, low, high), []);
    // off
    assert_eq!(window(&hart(&[(0, R, at)]), low, high), []);
}

#[test]
fn a_region_can_hold_the_whole_address_space() {
    let h = hart(&[(0, R | W | X | NAPOT, 0x3FFF_FFFF)]);
    for address in [0, BASE, 0xFFFF_FFFC] {
        for kind in [Fetch, Load, Store, Atomic] {
            assert!(permits(&h, address, 4, kind));
        }
    }
    // half of it, from zero and from the middle; and all but the last word, as the top of a range
    let h = hart(&[(0, R | NAPOT, 0x0FFF_FFFF)]);
    assert!(permits(&h, 0x7FFF_FFFF, 1, Load));
    assert!(!permits(&h, 0x8000_0000, 1, Load));
    let h = hart(&[(0, R | NAPOT, 0x2FFF_FFFF)]);
    assert!(!permits(&h, 0x7FFF_FFFF, 1, Load));
    assert!(permits(&h, 0xFFFF_FFFF, 1, Load));
    let h = hart(&[(0, R | TOR, 0x3FFF_FFFF)]);
    assert!(permits(&h, 0xFFFF_FFFB, 1, Load));
    assert!(!permits(&h, 0xFFFF_FFFC, 1, Load));
}

#[test]
fn each_right_lets_its_own_access_through() {
    let at = BASE >> 2;
    let may = |config: u64| {
        let h = hart(&[(0, config | NA4, at)]);
        [Load, Store, Atomic, Fetch].map(|kind| permits(&h, BASE, 4, kind))
    };
    assert_eq!(may(0), [false, false, false, false]);
    assert_eq!(may(R), [true, false, false, false]);
    assert_eq!(may(R | W), [true, true, true, false]);
    assert_eq!(may(X), [false, false, false, true]);
    assert_eq!(may(R | X), [true, false, false, true]);
    assert_eq!(may(R | W | X), [true, true, true, true]);
}

#[test]
fn the_lowest_region_with_any_byte_of_the_access_decides() {
    let at = BASE >> 2;
    // region 1 allows sixteen bytes; region 0 takes one word of them away
    let h = hart(&[(0, NA4, at + 1), (1, R | NAPOT, at | 1)]);
    assert!(permits(&h, BASE, 4, Load));
    assert!(!permits(&h, BASE + 4, 4, Load));
    assert!(permits(&h, BASE + 8, 4, Load));
    // the other way round the allowing region comes first
    let h = hart(&[(0, R | NAPOT, at | 1), (1, NA4, at + 1)]);
    assert!(permits(&h, BASE + 4, 4, Load));
    // an access that is only partly in the deciding region fails, whatever the regions allow
    let h = hart(&[(0, R | NA4, at), (1, R | NAPOT, at | 1)]);
    assert!(permits(&h, BASE, 4, Load));
    assert!(!permits(&h, BASE + 2, 4, Load));
    assert!(!permits(&h, BASE - 2, 4, Load));
}

#[test]
fn a_locked_region_binds_machine_mode_too() {
    let at = BASE >> 2;
    let mut h = hart(&[(0, R | L | NA4, at), (1, NA4, at + 1)]);
    h.set_mode(PrivilegeMode::M);
    assert!(permits(&h, BASE, 4, Load));
    assert!(!permits(&h, BASE, 4, Store));
    assert!(!permits(&h, BASE, 4, Fetch));
    assert!(permits(&h, BASE + 4, 4, Store), "region 1 is not locked");
    assert!(permits(&h, BASE + 8, 4, Store), "no region");
    assert!(!permits(&h, BASE + 2, 4, Load), "partly in region 0");
    // the lock is seen in the second register as well
    let mut h = hart(&[(7, R | L | NA4, at)]);
    h.set_mode(PrivilegeMode::M);
    assert!(!permits(&h, BASE, 4, Store));
}

#[test]
fn machine_mode_with_mprv_loads_and_stores_as_the_mode_in_mpp() {
    let mut h = hart(&[(0, R | NA4, BASE >> 2)]);
    h.set_mode(PrivilegeMode::M);
    h.write_csr(CSR_MSTATUS, 1 << 17);
    assert!(permits(&h, BASE, 4, Load));
    assert!(!permits(&h, BASE, 4, Store));
    assert!(!permits(&h, BASE + 4, 4, Load));
    assert!(
        permits(&h, BASE + 4, 4, Fetch),
        "a fetch is the hart's own mode's"
    );
    h.write_csr(CSR_MSTATUS, 1 << 17 | 3 << 11);
    assert!(permits(&h, BASE + 4, 4, Store));
}

#[test]
fn a_locked_region_keeps_its_registers() {
    let mut h = hart(&[(0, R, 0x11), (1, R | L | TOR, 0x22), (2, R, 0x33)]);
    h.set_mode(PrivilegeMode::M);
    let all = 0x1F1F_1F1F;
    csr_write(&mut h, 0x3A0, all).unwrap();
    assert_eq!(
        csr_read(&h, 0x3A0),
        Ok(0x1F1F_891F),
        "only region 1's byte stays"
    );
    for n in 0..4 {
        csr_write(&mut h, 0x3B0 + n, 0x99).unwrap();
    }
    let held: Vec<u64> = (0..4).map(|n| csr_read(&h, 0x3B0 + n).unwrap()).collect();
    // region 1 is locked, and takes region 0's register as its lower bound
    assert_eq!(held, [0x11, 0x22, 0x99, 0x99]);

    // a locked region of another kind does not lock the register before it
    let mut h = hart(&[(0, R, 0x11), (1, R | L | NA4, 0x22)]);
    h.set_mode(PrivilegeMode::M);
    csr_write(&mut h, 0x3B0, 0x99).unwrap();
    assert_eq!(csr_read(&h, 0x3B0), Ok(0x99));

    // the first region of the second register locks the last address register of the first four
    let mut h = hart(&[(3, R, 0x11), (4, R | L | TOR, 0x22)]);
    h.set_mode(PrivilegeMode::M);
    csr_write(&mut h, 0x3B3, 0x99).unwrap();
    csr_write(&mut h, 0x3A1, 0).unwrap();
    assert_eq!(csr_read(&h, 0x3B3), Ok(0x11));
    assert_eq!(csr_read(&h, 0x3A1), Ok(0x89));
}

#[test]
fn a_right_to_write_without_reading_is_dropped() {
    let mut h = ArchitecturalState::zeroed_at(BASE);
    for before in [0, R | X, R | W, R | W | X] {
        for (written, holds) in [(W, 0), (W | X, X)] {
            csr_write(&mut h, 0x3A0, before | NA4).unwrap();
            csr_write(&mut h, 0x3A0, written | TOR).unwrap();
            assert_eq!(csr_read(&h, 0x3A0), Ok(holds | TOR), "after {before:#x}");
        }
    }
    csr_write(&mut h, 0x3A0, 0x60).unwrap();
    assert_eq!(csr_read(&h, 0x3A0), Ok(0), "bits 5 and 6 read zero");
}

#[test]
fn a_hart_without_regions_keeps_no_bits_back() {
    let h = crate::state_rv64gc::ArchitecturalState::zeroed_at(BASE);
    assert_eq!(regions(&h), 0);
}
