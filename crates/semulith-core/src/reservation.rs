//! The hart's LR/SC reservation — `P4-SYSTEM.4` (decisions 2–4), the additive module the
//! state document's SEM-08 census pre-declared (`state.sexp`'s "reservation set (LR/SC)"
//! candidate, recorded so the reservation could never be smuggled in silently).
//!
//! One reservation = **(physical address, width, valid)** of the most recent LR — the
//! reservation SET is exactly the accessed word's or doubleword's bytes, the minimal
//! conformant set: "An implementation can register an arbitrarily large reservation set
//! … provided \[it\] includes all bytes of the addressed data word or doubleword" (RVI-A
//! §12.1.2). It is keyed on the PHYSICAL address: the spec's aliasing latitude — an SC
//! is "allowed to succeed … using an alias … also allowed to fail" — is resolved to the
//! exact-physical-match point (laboratory authority, decision 2), so a different virtual
//! address mapping the same physical address pairs, and nothing else does.
//!
//! The selected one-hart invalidation policy (decision 4) is:
//!
//! - **any completed LR REPLACES** the reservation (RVI-A §12.1.2 registers a
//!   reservation on the load); a faulting LR preserves the prior reservation
//!   under the declared trap-retention policy;
//! - **any completed SC CLEARS** it — "Regardless of success or failure, executing an
//!   SC.W instruction invalidates any reservation held by this hart" (§12.1.2); an SC
//!   that TRAPS preserves it under the declared trap-retention policy. The public
//!   a-lrsc-fault experiment observes a later aligned SC succeeding after a trapped
//!   misaligned SC; this supports the named cell, not reference implementation details;
//! - **a device's write to any reserved byte CLEARS** it: "The SC must fail if a write from
//!   some other device to the bytes accessed by the LR can be observed to occur between the
//!   LR and SC" (§12.1.2). The machine reports each write between two steps
//!   (`rv64gc-lab-env-v7`'s `OB-GC-ENV-RESERVATION-EVENTS-V7`); the laboratory has no such
//!   device;
//! - **nothing else touches it** — the context-switch scratch-SC guidance is software's
//!   duty, not machinery, and another hart's store cannot arise at harts=1
//!   (`MC-MULTICORE`).
//!
//! The deterministic SC policy is selected laboratory data (decision 3). After
//! alignment, translation and physical permission pass, SC succeeds when the
//! reservation is valid and both physical address and width match. Exact-width
//! matching and no spurious failure choose one permitted behavior; the predicate
//! alone does not authorize retirement or a memory store. The reservation is a
//! pure function of the hart's LR/SC history, the writes reported to it and cold reset, so
//! the same cold-restored execution retains the selected deterministic behavior.

/// The reservation itself: three fields, no allocation (RUST-03).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reservation {
    physical_address: u64,
    width: u8,
    valid: bool,
}

impl Reservation {
    /// Cold state: NO reservation (RVP's reset rule — "For implementations with the 'A'
    /// standard extension, there is no valid load reservation" at reset).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            physical_address: 0,
            width: 0,
            valid: false,
        }
    }

    /// An LR's act: register (physical address, width) of the just-completed load —
    /// any LR REPLACES whatever reservation the hart held (§12.1.2: an SC pairs only
    /// with the most recent LR in program order). `width` is the access width in BYTES
    /// (4 for `.W`, 8 for `.D` at XLEN=64).
    pub fn establish(&mut self, physical_address: u64, width: u8) {
        self.physical_address = physical_address;
        self.width = width;
        self.valid = true;
    }

    /// A completed SC's act: the reservation is gone, whatever it was (§12.1.2's own
    /// sentence — success or failure, any address).
    pub fn clear(&mut self) {
        self.valid = false;
    }

    /// A device has written `length` bytes from `address`: the reservation is gone if one of its
    /// bytes is among them. Addresses are those of the one 64-bit byte space, without an end.
    pub fn written(&mut self, address: u64, length: u64) {
        let ahead = address.wrapping_sub(self.physical_address);
        let behind = self.physical_address.wrapping_sub(address);
        if behind < length || (length > 0 && ahead < u64::from(self.width)) {
            self.valid = false;
        }
    }

    /// The selected reservation condition: valid, equal physical address and
    /// equal byte width. Exact-width matching and no spurious failure are
    /// laboratory choices. The caller must separately validate alignment,
    /// translation and physical write permission before completing SC.
    #[must_use]
    pub fn matches(&self, physical_address: u64, width: u8) -> bool {
        self.valid && self.physical_address == physical_address && self.width == width
    }

    /// Preserve the complete owner, including the address/width after an SC clears it.
    #[must_use]
    pub fn snapshot(&self) -> (u64, u8, bool) {
        (self.physical_address, self.width, self.valid)
    }

    /// Restore a cold, established or cleared laboratory reservation.
    pub fn restore(physical_address: u64, width: u8, valid: bool) -> Result<Self, &'static str> {
        if !matches!(width, 0 | 4 | 8)
            || (width == 0 && (valid || physical_address != 0))
            || (width != 0 && !physical_address.is_multiple_of(u64::from(width)))
        {
            return Err("invalid reservation address, width or validity");
        }
        Ok(Self {
            physical_address,
            width,
            valid,
        })
    }
}

impl Default for Reservation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: u64 = 0x8000_1000;
    const B: u64 = 0x8000_2000;

    #[test]
    fn cold_reservation_is_invalid_and_never_matches() {
        let r = Reservation::new();
        assert_eq!(r.physical_address, 0, "the selected full-cold owner value");
        assert_eq!(
            r.width, 0,
            "cleared-but-retained width is not full cold state"
        );
        assert!(!r.valid);
        assert!(!r.matches(A, 4));
        assert!(!r.matches(0, 0));
    }

    #[test]
    fn establish_registers_and_matches_exactly() {
        let mut r = Reservation::new();
        r.establish(A, 4);
        assert!(r.matches(A, 4));
    }

    #[test]
    fn any_lr_replaces_the_reservation() {
        let mut r = Reservation::new();
        r.establish(A, 4);
        r.establish(B, 8);
        assert!(!r.matches(A, 4), "the older LR's reservation is gone");
        assert!(r.matches(B, 8), "the most recent LR pairs");
    }

    #[test]
    fn address_mismatch_fails() {
        let mut r = Reservation::new();
        r.establish(A, 4);
        assert!(!r.matches(B, 4));
    }

    #[test]
    fn width_mismatch_fails() {
        let mut r = Reservation::new();
        r.establish(A, 4);
        assert!(
            !r.matches(A, 8),
            "a .D SC cannot pair with a .W LR (the minimal set)"
        );
        let mut r = Reservation::new();
        r.establish(A, 8);
        assert!(!r.matches(A, 4));
    }

    #[test]
    fn a_completed_sc_clears_success_or_failure() {
        let mut r = Reservation::new();
        r.establish(A, 4);
        r.clear();
        assert!(!r.matches(A, 4));
        // and a second clear is a no-op — the empty reservation stays empty
        r.clear();
        assert!(!r.matches(A, 4));
    }

    #[test]
    fn a_write_that_touches_a_reserved_byte_clears() {
        for (address, length, kept) in [
            (A - 1, 1, true),
            (A - 1, 2, false),
            (A + 3, 1, false),
            (A + 4, 1, true),
            (A, 0, true),
            (A + 1, 0, true),
            (A - 256, 512, false),
        ] {
            let mut r = Reservation::new();
            r.establish(A, 4);
            r.written(address, length);
            assert_eq!(r.snapshot(), (A, 4, kept), "{address:#x}, {length} bytes");
        }
    }

    #[test]
    fn determinism_same_history_same_reservation() {
        // The reservation is a pure function of the hart's own history: two cold
        // reservations driven by the same LR/SC sequence answer identically (the
        // TLB suite's cold-reset determinism argument, module level).
        let drive = |r: &mut Reservation| {
            r.establish(A, 4);
            r.establish(B, 8);
            r.clear();
            r.establish(A, 4);
        };
        let mut one = Reservation::new();
        let mut two = Reservation::new();
        drive(&mut one);
        drive(&mut two);
        assert_eq!(one, two);
        assert_eq!(one.matches(A, 4), two.matches(A, 4));
    }
}
