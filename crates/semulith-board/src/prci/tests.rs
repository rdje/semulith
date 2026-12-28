//! The clock generator against its dossier's expected reads, then against an account in fractions.
//!
//! The values come from the expectation files, which were derived from the manual by hand.
//! Only the stimulus, prose there, is written here.
use super::checks::sources;
use super::*;
use crate::expectations::{steps, Pinned};
use crate::registers::tests::{every_place_of, of_part};
use crate::registers::Access;
use AccessWidth::W;

const RESET: &str =
    include_str!("../../../../profiles/sifive-prci-lab-v0/expectations/reset.expected.sexp");
const PLL: &str =
    include_str!("../../../../profiles/sifive-prci-lab-v0/expectations/pll.expected.sexp");
const RING: &str =
    include_str!("../../../../profiles/sifive-prci-lab-v0/expectations/ring.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/sifive-prci-lab-v0/registers.sexp");

/// Hold everything a step names to its value: a register by a load, the clock as it is.
fn observe(prci: &mut Prci, number: usize, pinned: &[Pinned<'_>]) {
    assert!(!pinned.is_empty(), "step {number} pins nothing");
    for (name, value) in pinned {
        let wanted = match value.strip_prefix("0x") {
            Some(digits) => u64::from_str_radix(digits, 16).unwrap(),
            None => value.parse().unwrap(),
        };
        let found = match *name {
            "hfrosccfg" => prci.load(HFROSCCFG, W).unwrap(),
            "hfxosccfg" => prci.load(HFXOSCCFG, W).unwrap(),
            "pllcfg" => prci.load(PLLCFG, W).unwrap(),
            "plloutdiv" => prci.load(PLLOUTDIV, W).unwrap(),
            "hfclk" => prci.hfclk().unwrap(),
            other => panic!("no such name: {other}"),
        };
        assert_eq!(found, wanted, "step {number}: {name}");
    }
}

/// Replay `file`: each step first stores its words. A step without one is a reset.
fn hold(file: &str, stimulus: &[&[(u64, u64)]]) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    let mut prci = Prci::new(sources());
    for (index, stores) in stimulus.iter().enumerate() {
        if stores.is_empty() {
            prci.reset();
        }
        for (offset, data) in *stores {
            prci.store(*offset, W, *data).unwrap();
        }
        observe(&mut prci, index + 1, &steps[index]);
    }
}

#[test]
fn what_a_reset_sets_and_a_program_can_write() {
    let ones = 0xFFFF_FFFF;
    let all = [
        (HFROSCCFG, ones),
        (HFXOSCCFG, ones),
        (PLLCFG, ones),
        (PLLOUTDIV, ones),
    ];
    hold(RESET, &[&[], &all, &[]]);
}

#[test]
fn from_the_ring_to_the_pll_and_back() {
    hold(
        PLL,
        &[
            &[(PLLCFG, 0x0002_0671)],
            &[(PLLCFG, 0x0003_0671)],
            &[(PLLOUTDIV, 0)],
            &[(PLLOUTDIV, 3)],
            &[(PLLCFG, 0x0007_0DF1)],
            &[(PLLCFG, 0)],
        ],
    );
}

#[test]
fn the_divider_and_the_trim_of_the_ring() {
    hold(
        RING,
        &[
            &[(HFROSCCFG, 0x4010_0000)],
            &[(HFROSCCFG, 0x4013_003F)],
            &[(PLLCFG, 0x0005_0000)],
        ],
    );
}

/// The count of stray accesses is the laboratory's, not the block's, so a reset leaves it.
#[test]
fn a_reset_leaves_the_count_of_stray_accesses() {
    let mut prci = Prci::new(sources());
    prci.load(0x10, W).unwrap();
    prci.store(0x10, W, 0).unwrap();
    prci.reset();
    assert_eq!(prci.off_map(), 2);
}

#[test]
fn the_block_answers_where_its_registers_are() {
    every_place_of(&of_part(REGISTERS), 0x1000, |access, offset, width| {
        let mut prci = Prci::new(sources());
        let answer = match access {
            Access::Write => prci.store(offset, width, 0),
            _ => prci.load(offset, width).map(|_| ()),
        };
        answer.map(|()| prci.off_map() == 0)
    });
}

/// Random settings: the clock is what Figure 2 gives, worked out in fractions of a hertz from the left to
/// the right. `up` and `down` are the two halves of the fraction.
#[test]
fn random_settings_agree_with_an_account_in_fractions() {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let (mut multiplied, mut refused, mut still) = (0, 0, 0);
    for round in 0..40_000 {
        let mut next = |most: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 20) % (most + 1)
        };
        let (ring_div, trim, ring_on, crystal_on) =
            (next(63) & next(63), next(31), next(7), next(7));
        let (r, f, q) = (next(4), 63 - next(47), next(3));
        let (select, from_crystal, bypass) = (next(3) != 0, next(1), next(3) == 0);
        let (out, by_1) = (next(63), next(1));
        let mut prci = Prci::new(sources());
        for (offset, data) in [
            (
                HFROSCCFG,
                u64::from(ring_on != 0) << 30 | trim << 16 | ring_div,
            ),
            (HFXOSCCFG, u64::from(crystal_on != 0) << 30),
            (
                PLLCFG,
                u64::from(bypass) << 18
                    | from_crystal << 17
                    | u64::from(select) << 16
                    | q << 10
                    | f << 4
                    | r,
            ),
            (PLLOUTDIV, by_1 << 8 | out),
        ] {
            prci.store(offset, W, data).unwrap();
        }
        let ring = (ring_on != 0).then_some((53_000_000 + 1_000_000 * trim) / (ring_div + 1));
        let mut clock = ring.map(|hz| (hz, 1));
        if select {
            let crystal = (crystal_on != 0).then_some(16_000_000);
            clock = if from_crystal == 1 { crystal } else { ring }.map(|hz| (hz, 1));
            if !bypass {
                let mhz = |(up, down): (u64, u64)| up as f64 / down as f64 / 1e6;
                let divided = clock.map(|(up, down)| (up, down * (r + 1)));
                let vco = divided.map(|(up, down)| (up * (f + 1) * 2, down));
                let is_allowed = divided.is_some_and(|hz| (6.0..=12.0).contains(&mhz(hz)))
                    && vco.is_some_and(|hz| (384.0..=768.0).contains(&mhz(hz)))
                    && r < 4
                    && q > 0;
                clock = vco
                    .filter(|_| is_allowed)
                    .map(|(up, down)| (up, down * 2_u64.pow(q as u32)));
                multiplied += u32::from(is_allowed);
                refused += u32::from(!is_allowed);
                let locked = prci.load(PLLCFG, W).unwrap() >> 31 != 0;
                assert_eq!(locked, is_allowed, "round {round}: r {r}, f {f}, q {q}");
            }
            if let Some((up, down)) = clock {
                // Two roundings down are one, so the model may round before its last divider.
                clock = Some(if by_1 == 1 {
                    (up, down)
                } else {
                    (up / down, 2 * (out + 1))
                });
            }
        }
        let wanted = clock.map(|(up, down)| up / down);
        assert_eq!(prci.hfclk(), wanted, "round {round}");
        still += u32::from(wanted.is_none());
    }
    assert!(
        multiplied > 1000 && refused > 5000 && still > 1000,
        "{multiplied}, {refused}, {still}"
    );
}
