//! The times against the data sheet: its examples, and its table.
use super::*;
use crate::asm::assemble;
use crate::state_hazard3::ArchitecturalState;

/// The times of the instructions of `text` at these addresses, one after the other. The last address is where the way ends.
fn times(text: &str, way: &[u64]) -> Vec<u64> {
    let program = assemble(&ArchitecturalState::zeroed_at(0), 0, text)
        .unwrap_or_else(|why| panic!("{why}\n{text}"));
    let bytes = [program.bytes, vec![0; 4]].concat();
    let mut pace = Pace::new();
    let step = |two: &[u64]| {
        let at = two[0] as usize;
        let word = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        pace.takes(Executed {
            word,
            from: two[0],
            to: two[1],
        })
    };
    way.windows(2).map(step).collect()
}

/// The times of a row of instructions that run one after the other.
fn row(text: &str) -> Vec<u64> {
    let lines = text.split(';').count() as u64;
    times(text, &(0..=lines).map(|n| 4 * n).collect::<Vec<_>>())
}

/// "For the above example code, a copy of 10 bytes would take 52 cycles" (§3.8.7.10).
#[test]
fn a_copy_of_ten_bytes_takes_52_cycles() {
    let text =
        "again: lbu a3, (a0); sb a3, (a1); addi a0, a0, 1; addi a1, a1, 1; bltu a1, a2, again";
    let once = [0, 4, 8, 12, 16];
    let way: Vec<u64> = once.repeat(10).into_iter().chain([20]).collect();
    let times = times(text, &way);
    assert_eq!(times.iter().sum::<u64>(), 52);
    assert_eq!((times[4], times[9], times[44], times[49]), (2, 1, 1, 2));
}

/// The loop of the caveat takes three cycles each time, and the one with a long instruction two (§3.8.7.10.1).
#[test]
fn a_short_loop_is_overlooked() {
    let turns = |text: &str, branch: u64| {
        let way: Vec<u64> = [0, branch]
            .repeat(6)
            .into_iter()
            .chain([branch + 4])
            .collect();
        times(text, &way)
            .chunks(2)
            .map(|two| two[0] + two[1])
            .collect::<Vec<_>>()
    };
    // 0x157D is `c.addi a0, -1`
    assert_eq!(
        turns("again: .half 0x157D; bgez a0, again", 2),
        [3, 3, 3, 3, 3, 2]
    );
    assert_eq!(
        turns("again: addi a0, a0, -1; bgez a0, again", 4),
        [3, 2, 2, 2, 2, 3]
    );
}

/// Only the last branch backwards is remembered, and one forwards never is.
#[test]
fn one_branch_is_remembered() {
    let text = "a: beqz a0, b; b: nop; c: beqz a0, a; d: beqz a0, a; e: nop";
    // forwards over nothing is not taken; then c, again c, then d, and c once more
    assert_eq!(
        times(text, &[4, 8, 0, 4, 8, 0, 4, 8, 12, 0, 4, 8, 0, 4]),
        [1, 2, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1]
    );
    // once it was not taken, it is forgotten
    assert_eq!(
        times(
            "a: nop; c: beqz a0, a; j a",
            &[4, 0, 4, 0, 4, 8, 0, 4, 0, 4]
        ),
        [2, 1, 1, 1, 2, 2, 1, 2, 1]
    );
    // a branch to itself does not lead backwards
    assert_eq!(times("a: beqz a0, a", &[0, 0, 0, 4]), [2, 2, 1]);
    let text = "a: beqz a0, c; nop; c: j a";
    assert_eq!(times(text, &[0, 8, 0, 8, 0, 4]), [2, 2, 2, 2, 1]);
}

/// Who uses what the one before loads waits a cycle. The data of a store come later, and its address does not ([2] of §3.8.7.9).
#[test]
fn a_load_and_its_use() {
    assert_eq!(
        row("lw a0, (a1); add a2, a3, a0; add a2, a3, a0"),
        [1, 2, 1]
    );
    assert_eq!(row("lw a0, (a1); sw a0, (a2)"), [1, 1]);
    assert_eq!(row("lw a0, (a1); sw a2, (a0)"), [1, 2]);
    assert_eq!(
        row("lw a0, (a1); lw a2, (a0); lh a3, (a2); lbu a4, (a3)"),
        [1, 2, 2, 2]
    );
    assert_eq!(
        row("lw a0, (a1); addi a2, a3, 1; addi a2, a0, 1"),
        [1, 1, 1]
    );
    assert_eq!(row("lw zero, (a1); add a2, zero, zero"), [1, 1]);
    assert_eq!(row("sc.w a0, a2, (a1); bnez a0, 8"), [1, 2]);
    assert_eq!(row("lui a0, 1; add a2, a3, a0"), [1, 1]);
    // the short ones: c.lw a0, (a1); c.add a2, a0; c.lw a0, (a1); c.sw a0, (a2); c.lwsp sp; c.addi4spn a0, sp, 4
    let text = ".half 0x4188, 0x962A, 0x4188, 0xC208, 0x4102, 0x0048";
    assert_eq!(times(text, &[0, 2, 4, 6, 8, 10, 12]), [1, 2, 1, 1, 1, 2]);
}

/// Two exclusive accesses one after the other have a cycle between them ([4] of §3.8.7.9).
#[test]
fn exclusive_accesses() {
    assert_eq!(
        row("lr.w a0, (a1); sc.w a2, a3, (a1); amoadd.w a4, a5, (a1); lr.w a0, (a1); lw a2, (a1)"),
        [1, 2, 5, 1, 1]
    );
    assert_eq!(row("lr.w a0, (a1); nop; sc.w a2, a3, (a1)"), [1, 1, 1]);
    assert_eq!(row("sc.w zero, a3, (a1); lr.w a0, (a1)"), [1, 2]);
}

/// Jumps take two cycles, and one more to a long instruction that is not at a multiple of four ([1] of §3.8.7.9).
#[test]
fn jumps() {
    let text = "jal ra, 10; nop; .half 1; addi a0, a0, 1; addi a0, a0, 1";
    assert_eq!(times(text, &[0, 10, 14, 18]), [2, 2, 1]);
    assert_eq!(times(text, &[4, 8, 10, 14]), [1, 1, 1]);
    assert_eq!(times("jalr zero, (ra); nop; nop", &[0, 8, 12]), [2, 1]);
    // to a short one there is nothing more: c.j, c.nop
    assert_eq!(times(".half 0xA019, 1, 1, 1, 1", &[0, 6, 8]), [2, 1]);
}

/// The rest of the table.
#[test]
fn the_table() {
    assert_eq!(
        row("mul a0, a1, a2; mulhu a0, a1, a2; divu a0, a1, a2; rem a0, a1, a2; add a0, a0, a0"),
        [1, 1, 18, 18, 1]
    );
    assert_eq!(
        row("csrr a0, mcause; csrw mscratch, a0; wfi; fence; clz a0, a1; sh2add a0, a1, a2"),
        [1, 1, 2, 1, 1, 1]
    );
    assert_eq!(times("mret; nop", &[0, 4]), [2]);
    // cm.push, cm.pop, cm.popret and cm.popretz with ra; ra, s0; and ra, s0 to s11
    let several = |list: u32| {
        let text = format!(
            ".half {}, {}, {}, {}",
            0xB802 | list << 4,
            0xBA02 | list << 4,
            0xBE02 | list << 4,
            0xBC02 | list << 4
        );
        times(&text, &[0, 2, 4, 6, 8])
    };
    assert_eq!(
        [4, 5, 14, 15].map(several),
        [
            [2, 2, 4, 5],
            [3, 3, 4, 5],
            [12, 12, 13, 14],
            [14, 14, 15, 16]
        ]
    );
    // cm.mvsa01 s0, s1 after a load of a0, of a1 and of a2, and cm.mva01s of two registers after a load of each and of s8
    let after =
        |loaded: &str, word: u32| times(&format!("lw {loaded}, (a0); .half {word}"), &[0, 4, 6]);
    assert_eq!(
        ["a0", "a1", "a2"].map(|loaded| after(loaded, 0xAC26)),
        [[1, 3], [1, 3], [1, 2]]
    );
    for n in 0..8 {
        let word = 0xAC62 | n << 7 | (n ^ 1) << 2;
        let loads = [
            format!("s{n}"),
            format!("s{}", n ^ 1),
            format!("s{}", n ^ 2),
            "s8".into(),
        ];
        assert_eq!(
            loads.map(|loaded| after(&loaded, word)),
            [[1, 3], [1, 3], [1, 2], [1, 2]]
        );
    }
}

/// An exception takes three cycles, and what was loaded before it does not count for the handler.
#[test]
fn an_exception() {
    let mut pace = Pace::new();
    let load = Executed {
        word: 0x0005_A503,
        from: 0,
        to: 4,
    };
    let uses = |from: u64| Executed {
        word: 0x00A5_0533,
        from,
        to: from + 4,
    };
    assert_eq!(
        [
            pace.takes(load),
            pace.traps(),
            pace.takes(uses(0x100)),
            pace.takes(load),
            pace.takes(uses(4))
        ],
        [1, 3, 1, 1, 2]
    );
    // and a long instruction at an odd place costs its cycle there too
    assert_eq!(
        [
            pace.traps(),
            pace.takes(uses(0x102)),
            pace.takes(uses(0x106))
        ],
        [3, 2, 1]
    );
    // nor does an exclusive access before it
    let reserves = |from: u64| Executed {
        word: 0x1005_A52F,
        from,
        to: from + 4,
    };
    assert_eq!(
        [
            pace.takes(reserves(0)),
            pace.traps(),
            pace.takes(reserves(0x100)),
            pace.takes(reserves(0x104))
        ],
        [1, 3, 1, 2]
    );
}
