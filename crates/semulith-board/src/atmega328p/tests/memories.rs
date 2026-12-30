//! The two memories that keep their contents, beside each other, beside the processor, and without a supply.
use super::*;

/// The cycles between two stores that move the pin 5 of port B, with this between them. The second store takes two of them.
fn between(text: &str) -> u64 {
    let mut bench = Bench::new(&format!(
        "sbi 4, 5 $ nop $ nop\n sbi 5, 5 $ {text}\n cbi 5, 5"
    ));
    bench.ends();
    let edges = bench.outside.edges(5);
    assert_eq!(edges.len(), 2);
    edges[1].0 - edges[0].0
}

/// A read of the EEPROM halts the processor for four cycles, and the begin of a write for two (§8.4.1). SLEEP without SE is an instruction of
/// one cycle that does nothing (§10.1).
#[test]
fn how_long_the_processor_stands() {
    assert_eq!(between("nop"), 3);
    assert_eq!(between("sbi 0x1F, 0"), 2 + 4 + 2);
    assert_eq!(between("sbi 0x1F, 2"), 2 + 2);
    assert_eq!(between("sbi 0x1F, 2 $ sbi 0x1F, 1"), 2 + 2 + 2 + 2);
    assert_eq!(between("sleep"), 3);
}

/// A loader changes a page of the first part of the memory, and the processor goes on. A page of the last 4 KiB makes it stand still until that
/// is done (§27.4). A word for the buffer takes the one cycle of SPM.
#[test]
fn which_page_halts_the_processor() {
    let took = |page: u16, command: u8| {
        let mut bench = Bench::with(&with_loader(
            &[0x55; 0x7E00],
            &format!(
                "
        sbi 4, 5 $ ldi r16, {command} $ ldi zl, lo8({page}) $ ldi zh, hi8({page})
        out 0x37, r16 $ sbi 5, 5 $ spm $ cbi 5, 5
end:    rjmp end
"
            ),
        ));
        bench.ends();
        let edges = bench.outside.edges(5);
        bench.cycles(200_000);
        (
            edges[1].0 - edges[0].0,
            bench.chip.program()[usize::from(page) / 2],
        )
    };
    assert_eq!(took(0x1000, 1), (3, 0x5555));
    assert_eq!(took(0x1000, 3), (3, 0xFFFF));
    assert_eq!(took(0x6F80, 3), (3, 0xFFFF));
    // 4.5 milliseconds are the longest time for a page (Table 27-6).
    let (cycles, word) = took(0x7000, 3);
    assert_eq!(word, 0xFFFF);
    assert!((72_000..72_010).contains(&cycles), "{cycles}");
}

/// Only one of the two memories is written at a time (§27.8.8, §8.6.3).
#[test]
fn one_memory_waits_for_the_other() {
    let erase = "ldi r16, 3 $ out 0x37, r16 $ spm";
    let write = "sbi 0x1F, 2 $ sbi 0x1F, 1";
    for (what, first, second, page, byte) in [
        ("the page alone", erase, "", 0xFFFF, 0x11),
        ("the byte alone", write, "", 0x5555, 0x22),
        ("the byte first", write, erase, 0x5555, 0x22),
        ("the page first", erase, write, 0xFFFF, 0x11),
    ] {
        let mut bench = Bench::with(&Made {
            eeprom: vec![0x11],
            ..with_loader(
                &[0x55; 0x7E00],
                &format!("ldi zl, 0 $ ldi zh, 0x10 $ ldi r16, 0x22 $ out 0x20, r16\n {first}\n nop $ {second}\n nop $ in r20, 0x1F $ in r21, 0x37\nend: rjmp end"),
            )
        });
        bench.ends();
        // EEPE and SPMEN say which one is on its way.
        assert_eq!(
            [bench.r(20) >> 1 & 1 == 1, bench.r(21) & 1 == 1],
            [first == write, first == erase],
            "{what}"
        );
        bench.cycles(200_000);
        assert_eq!(
            (bench.chip.program()[0x800], bench.chip.eeprom()[0]),
            (page, byte),
            "{what}"
        );
    }
}

/// The supply goes while a byte or a page is being written. Neither gets its new value: they stay erased.
#[test]
fn a_write_without_an_end() {
    let start = "ldi zl, 0 $ ldi zh, 0x10 $ ldi r16, 0x22 $ out 0x20, r16 $ ldi r17, 0x12 $ mov r1, r17 $ mov r0, r16 $ ldi r16, 1 $ out 0x37, r16 $ spm";
    for (what, write, after) in [
        ("a page", "ldi r16, 5 $ out 0x37, r16 $ spm", [0x1222, 0x11]),
        ("a byte", "sbi 0x1F, 2 $ sbi 0x1F, 1", [0xFFFF, 0x22]),
    ] {
        for is_cut in [false, true] {
            let mut bench = Bench::with(&Made {
                eeprom: vec![0x11],
                ..with_loader(
                    &[],
                    &format!(
                        "in r16, 0x34 $ sbrs r16, 0 $ rjmp end\n{start}\n{write}\nend: rjmp end"
                    ),
                )
            });
            bench.ends().cycles(100);
            if is_cut {
                bench.chip.set_supply(0);
                assert_eq!(bench.chip.notes(), Notes::default());
                bench.chip.set_supply(5_000);
            }
            // The program begins again after a cut, and is stopped before it writes.
            bench.cycles(if is_cut { 10 } else { 200_000 });
            let now = [bench.chip.program()[0x800], bench.chip.eeprom()[0].into()];
            let cut = if what == "a page" {
                [0xFFFF, 0x11]
            } else {
                [0xFFFF, 0xFF]
            };
            assert_eq!(now, if is_cut { cut } else { after }, "{what} {is_cut}");
        }
    }
}

/// What the memory holds before it is written is the same in each run, and was worked out by another program.
#[test]
fn the_first_bytes_of_the_memory() {
    assert_eq!(
        Bench::new("").bytes(8),
        [0x1B, 0x58, 0x95, 0xCE, 0x26, 0x7C, 0x55, 0x42]
    );
}
