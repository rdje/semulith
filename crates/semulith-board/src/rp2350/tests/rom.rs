//! The boot program: what it does with a flash memory, with the watchdog's words, and for the second processor.
use super::*;
use crate::rp2040_bus::{Block, Change};
use crate::rp2350_sio::{FIFO_RD, FIFO_ST};
use std::fmt::Write;

/// The smallest header of a program for these processors (§5.9.5.2), and that for the Arm ones (§5.9.5.1).
const HEADER: &str = ".word 0xFFFFDED3, 0x11010142, 0x000001FF, 0, 0xAB123579";
const FOR_ARM: &str = ".word 0xFFFFDED3, 0x10210142, 0x000001FF, 0, 0xAB123579";

const FLASH: u32 = 0x1000_0000;

/// A chip with the boot program, and this text in its flash memory.
fn boots(text: &str) -> (Bench, Program) {
    let hart = ArchitecturalState::zeroed_at(0);
    let program = assemble(&hart, FLASH, text).unwrap_or_else(|why| panic!("{why}\n{text}"));
    let rom = crate::rp2350::rom::own();
    assert_eq!(rom.bytes.len(), 0x8000);
    let mut bench = Bench::with(rom);
    assert!(
        bench.outside.flash.put(0, &vec![0xFF; 0x3000])
            && bench.outside.flash.put(0, &program.bytes)
    );
    (bench, program)
}

/// Run until processor `which` stands at `label` of the program in the flash memory.
fn comes(bench: &mut Bench, program: &Program, which: usize, label: &str) {
    bench.until_at(which, program.value(label).expect(label).into(), label);
}

/// Tables 453 and 454: what a program finds the functions by. There is nothing for the Arm processors.
#[test]
fn what_stands_at_fixed_places() {
    let rom = crate::rp2350::rom::own();
    assert_eq!(rom.bytes[0x10..0x1A], [b'M', b'u', 2, 2, 0, 0, 0, 0, 0, 0]);
    let half = |at: usize| u32::from(rom.bytes[at]) | u32::from(rom.bytes[at + 1]) << 8;
    let places = [half(0x7DF6), half(0x7DF8), half(0x7DFA)].map(Some);
    assert_eq!(places, [rom.value("table"), Some(0), rom.value("lookup")]);
}

#[test]
fn a_program_begins_at_its_first_address() {
    let (mut bench, program) = boots(&format!(
        "main: li a0, 42; mv a1, sp; csrr a2, mtvec\nend: j end\n.org 0x0F00\n{HEADER}"
    ));
    let held = bench.chip.rest.resets.read(0).unwrap();
    comes(&mut bench, &program, 0, "end");
    assert_eq!(
        [A0, A1, A2].map(|n| bench.x(0, n)),
        [42, 0x2008_2000, 0x7FFC]
    );
    // of all that a reset holds, it lets go the pins of the flash memory and their pads
    assert_eq!(bench.chip.rest.resets.read(0), Some(held & !0x480));
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// A header can name an entry and a stack, and a loop can have several blocks: here the second one is empty.
#[test]
fn a_header_with_an_entry() {
    let (mut bench, program) = boots(
        "far: j far
        .org 0x0100
first:  .word 0xFFFFDED3, 0x11010142, 0x00000344, main, 0x20040000, 0x000004FF, second - first, 0xAB123579
        .org 0x2000
second: .word 0xFFFFDED3, 0x000001FE, 0x000001FF, first - second, 0xAB123579
main:   mv    a1, sp
end:    j     end",
    );
    comes(&mut bench, &program, 0, "end");
    assert_eq!(bench.x(0, A1), 0x2004_0000);
}

/// What is no header, or a broken one, is passed over: a wrong end, a size that is none, a link to nowhere, and a data block.
#[test]
fn broken_headers_are_passed_over() {
    let broken = "
        .word 0xFFFFDED3, 0x11010142, 0x000001FF, 0, 0xAB123578
        .word 0xFFFFDED3, 0x11010142, 0x000002FF, 0, 0xAB123579
        .word 0xFFFFDED3, 0x11010042, 0x000001FF, 0, 0xAB123579
        .word 0xFFFFDED3, 0x11010142, 0x000001FF, 0x60000000, 0xAB123579
        .word 0xFFFFDED3, 0x11010142, 0x000001FF, 8, 0xAB123579
        .word 0xFFFFDED3, 0x11020142, 0x000001FF, 0, 0xAB123579";
    let (mut bench, program) = boots(&format!("end: j end\n.org 0x0200\n{broken}\n{HEADER}"));
    comes(&mut bench, &program, 0, "end");
    // without the last one there is nothing to run, whatever stands behind the first 4 KiB
    let (mut bench, _) = boots(&format!(
        "end: j end\n.org 0x0200\n{broken}\n.org 0x1000\n{HEADER}"
    ));
    bench.until(0, "none");
    assert_eq!(bench.x(0, A0), 0x1400_1000);
    // and in the memories a chip says at once that there is none: here the last one is cut off after two words
    let (mut bench, _) = boots(&format!(
        "main:   la    t0, there
        li    t1, 0x20001000
        li    t2, 32
copy:   lw    t3, (t0)
        sw    t3, (t1)
        addi  t0, t0, 4
        addi  t1, t1, 4
        addi  t2, t2, -1
        bnez  t2, copy
        li    s3, 0x8000
        lhu   t0, 0x7DFA - 0x8000(s3)
        li    a0, 0x4252
        li    a1, 1
        jalr  t0
        mv    t0, a0
        li    a0, 0x103
        li    a1, 1
        li    a2, 0x20001000
        li    a3, 0x80
        jalr  t0
        .balign 4, 0
there:  {broken}
        {HEADER}"
    ));
    bench.until(0, "special").until(0, "usb");
    let (mut bench, _) = boots(FOR_ARM);
    let arm = bench.until(0, "arm").chip.hart(0).pc();
    for _ in 0..100 {
        bench.step();
    }
    assert_eq!(bench.chip.hart(0).pc(), arm);
}

/// A block with these items, and the way to the next one in bytes (§5.9.1).
fn block(items: &[u32], link: i32) -> String {
    let words = items
        .iter()
        .fold(String::new(), |text, item| text + &format!("{item:#x}, "));
    format!(
        ".word 0xFFFFDED3, {words}{:#x}, {link}, 0xAB123579\n",
        items.len() << 8 | 0xFF
    )
}

/// Its first item: a program that runs, on the processors `cpu` (1 for RISC-V) of an RP2350.
fn runs(cpu: u32) -> u32 {
    0x1001_0142 | cpu << 24
}

/// Table 451: with the button down the flash memory is not read, although there is a program in it.
#[test]
fn the_button_keeps_the_program_from_running() {
    let text = format!("main: j main\n{HEADER}");
    let (mut bench, _) = boots(&text);
    bench.outside.is_pressed = true;
    bench.until(0, "usb");
    assert_eq!(bench.outside.frames, 0);
    bench.chip.set_run(false);
    while bench.chip.is_out(0) {
        bench.step();
    }
    bench.outside.is_pressed = false;
    bench.chip.set_run(true);
    bench.until_at(0, FLASH.into(), "main");
}

/// Where the processor comes with these blocks behind a program that begins with `begin`: at one of its labels, or at one of the boot program.
fn comes_to(blocks: &str) -> String {
    let (mut bench, program) = boots(&format!(
        "begin: j begin\nfirst: j first\nsecond: j second\n.org 0x200\n{blocks}"
    ));
    let rom = crate::rp2350::rom::own();
    let labels = ["begin", "first", "second"].map(|label| (label, program.value(label).unwrap()));
    let labels = labels
        .into_iter()
        .chain(["none", "arm"].map(|label| (label, rom.value(label).unwrap())));
    let labels: Vec<_> = labels.collect();
    for _ in 0..1_000_000 {
        bench.step();
        let pc = bench.chip.hart(0).pc() as u32;
        if let Some((label, _)) = labels.iter().find(|(_, at)| *at == pc) {
            return (*label).to_string();
        }
    }
    panic!("nowhere");
}

/// §5.9.1: the size of an item has one byte or two, a block has 640 bytes at most, and that of a program 384. A longer one is ignored.
#[test]
fn how_long_a_block_may_be() {
    let (own, entry) = (runs(1), [0x344, FLASH + 4, 0x2004_0000]);
    let filled = |first: &[u32], words: usize| {
        let mut items = first.to_vec();
        while items.len() < words {
            items.push(0x17E);
        }
        items
    };
    // what stands behind the size of one byte is not a part of it, and with two bytes it is
    assert_eq!(comes_to(&block(&[own, 0xBEEF_0203, 0], 0)), "begin");
    assert_eq!(comes_to(&block(&[own, 0x0000_0283, 0], 0)), "begin");
    assert_eq!(comes_to(&block(&[own, 0x0001_0283, 0], 0)), "none");
    assert_eq!(comes_to(&block(&[own, 0xBE00_0283, 0], 0)), "begin");
    assert_eq!(comes_to(&block(&filled(&[own], 92), 0)), "begin");
    assert_eq!(comes_to(&block(&filled(&[own], 93), 0)), "none");
    // a longer one in a loop: its program is ignored, and up to 640 bytes its link is followed
    let two = |words: usize| {
        let first = filled(&[own, entry[0], entry[1], entry[2]], words);
        let way = 4 * (words as i32 + 4);
        block(&first, way) + &block(&[0x17E], -way)
    };
    assert_eq!(
        [92, 93].map(|words| comes_to(&two(words))),
        ["first", "none"]
    );
    let two = |words: usize| {
        let way = 4 * (words as i32 + 4);
        block(&filled(&[0x17E], words), way) + &block(&[own], -way)
    };
    assert_eq!(comes_to(&two(156)), "begin");
    // the second block leads back to one that nobody reads, so it is no loop
    assert_eq!(comes_to(&two(157)), "none");
}

/// A loop of so many blocks is read, and one that is longer is not. The data sheet has no number.
#[test]
fn how_long_a_loop_may_be() {
    let round = |blocks: i32| {
        let more = (2..=blocks)
            .map(|n| block(&[0x17E], if n == blocks { -20 * (blocks - 1) } else { 20 }));
        comes_to(&(block(&[runs(1)], 20) + &more.collect::<String>()))
    };
    assert_eq!([2, 32, 33].map(round), ["begin", "begin", "none"]);
}

/// §5.1.5.2 and §5.9.3.1: of several programs the last one runs, and one for these processors before one for the others. Each has its own entry.
#[test]
fn which_program_runs() {
    let named = |cpu: u32, n: u32| vec![runs(cpu), 0x344, FLASH + 4 * n, 0x2004_0000];
    let both = |first: &[u32], second: &[u32]| {
        let way = 4 * (first.len() as i32 + 4);
        comes_to(&(block(first, way) + &block(second, -way)))
    };
    assert_eq!(both(&named(1, 1), &named(1, 2)), "second");
    assert_eq!(both(&named(1, 1), &[runs(1)]), "begin");
    assert_eq!(both(&named(1, 1), &named(0, 2)), "first");
    assert_eq!(both(&named(0, 1), &named(1, 2)), "second");
    assert_eq!(both(&named(0, 1), &named(0, 2)), "arm");
    // what is not the first item says nothing, and neither do data, a program for the other chip, or one for nobody
    for item in [
        0x1102_0142,
        0x0101_0142,
        0x1201_0142,
        0x1100_0142,
        0x1101_017E,
    ] {
        assert_eq!(both(&named(1, 1), &[item]), "first", "{item:#x}");
        assert_eq!(comes_to(&block(&[item], 0)), "none", "{item:#x}");
    }
    assert_eq!(comes_to(&block(&[0x17E, runs(1)], 0)), "none");
    // the stack of the one that runs
    let (mut bench, _) = boots(&format!(
        "begin: j begin\n.org 0x200\n{}{}",
        block(&[runs(1), 0x344, FLASH, 0x2004_0000], 32),
        block(&[runs(1)], -32)
    ));
    bench.until_at(0, FLASH.into(), "begin");
    assert_eq!(bench.x(0, 2), 0x2008_2000);
}

/// Nothing of a header that was passed over stays: neither its kind nor its entry. And a loop that never comes back to where it began has an end.
#[test]
fn a_header_stands_for_itself() {
    // the first one names an entry and breaks off; the good one names none, so its program begins at the first address
    let entry = ".word 0xFFFFDED3, 0x11010142, 0x00000344, stuck, 0x20040000, 0x000004FF, 0, 0";
    let (mut bench, program) = boots(&format!(
        "end: j end\nstuck: j stuck\n.org 0x200\n{entry}\n{HEADER}"
    ));
    comes(&mut bench, &program, 0, "end");
    assert_eq!(bench.x(0, 2), 0x2008_2000);
    // the first one is of the right kind and breaks off, and the second one has no kind
    let kind = ".word 0xFFFFDED3, 0x11010142, 0x000001FF, 0, 0\n.word 0xFFFFDED3, 0x000001FE, 0x000001FF, 0, 0xAB123579";
    let (mut bench, _) = boots(&format!("end: j end\n.org 0x200\n{kind}"));
    bench.until(0, "none");
    // the first block leads to one that leads to itself
    let round = ".word 0xFFFFDED3, 0x11010142, 0x000001FF, 20, 0xAB123579\n.word 0xFFFFDED3, 0x000001FE, 0x000001FF, 0, 0xAB123579";
    let (mut bench, _) = boots(&format!("end: j end\n.org 0x200\n{round}"));
    bench.until(0, "none");
    // a link to a block without its first word
    let headless = ".word 0xFFFFDED3, 0x11010142, 0x000001FF, 20, 0xAB123579\n.word 0, 0x000001FE, 0x000001FF, -20, 0xAB123579";
    let (mut bench, _) = boots(&format!("end: j end\n.org 0x200\n{headless}"));
    bench.until(0, "none");
}

/// The way of §5.3: each word comes back, and a wrong one begins the row again. Until the first word comes the processor sleeps, and nothing of
/// that is left when it begins.
#[test]
fn the_second_processor_is_sent_to_a_program() {
    let first: [&[u32]; 4] = [
        &[0, 0, 1],
        &[5, 0, 0, 1],
        &[0, 0, 0, 0, 1],
        &[0, 0, 5, 0, 1, 0, 0, 1],
    ];
    for words in first {
        sent_to_a_program(words);
    }
}

fn sent_to_a_program(first: &[u32]) {
    let first: String = first
        .iter()
        .map(|word| format!("li a0, {word}\ncall says\n"))
        .collect();
    let (mut bench, program) = boots(&format!(
        "main:   li    s0, 0xD0000000
        {first}
        la    a0, handlers
        call  says
        li    a0, 0x20050000
        call  says
        la    a0, other
        call  says
end:    j     end
says:   sw    a0, 0x54(s0)
wait:   lw    a1, 0x50(s0)
        andi  a1, a1, 1
        beqz  a1, wait
        lw    a1, 0x58(s0)
        bne   a0, a1, stuck
        ret
stuck:  j     stuck
        .balign 4, 0
handlers: j   handlers
other:  mv    a1, sp
        csrr  a2, mtvec
        csrr  a3, mie
        li    a4, 1
        csrrs a4, 0xBE0, a4
far:    j     far
{HEADER}"
    ));
    comes(&mut bench, &program, 0, "main");
    assert!(bench.chip.hart(1).clone().hart_state().is_waiting());
    comes(&mut bench, &program, 0, "end");
    comes(&mut bench, &program, 1, "far");
    assert_eq!(
        [A1, A2].map(|n| Some(bench.x(1, n))),
        [Some(0x2005_0000), program.value("handlers")]
    );
    assert_eq!([13, 14].map(|n| bench.x(1, n)), [0, 0]);
    bench.step();
    bench.step();
    assert!(bench.chip.rests());
}

/// The interrupt of the mailbox also comes for a word that was read and not there (§3.1.5). Processor 1 is awake then, and still waits for a word.
#[test]
fn a_mark_in_the_mailbox_is_no_word() {
    let (mut bench, program) = boots(&format!("main: j main\n{HEADER}"));
    comes(&mut bench, &program, 0, "main");
    assert!(bench.chip.hart(1).clone().hart_state().is_waiting());
    bench
        .chip
        .rest
        .sio
        .load(1, Side::Secure, FIFO_RD, AccessWidth::W)
        .unwrap();
    let mut turns = 0;
    for _ in 0..400 {
        turns += u32::from(bench.step() == Some(1));
    }
    assert!(turns > 100, "{turns}");
    // it has read nothing, and has said nothing back
    let status = bench
        .chip
        .rest
        .sio
        .load(0, Side::Secure, FIFO_ST, AccessWidth::W)
        .unwrap();
    assert_eq!(status & 1, 0);
}

/// An exception of a program that has said nothing of its handlers stays at the last word of the boot ROM.
#[test]
fn an_exception_without_a_handler() {
    let (mut bench, program) = boots(&format!("main: .word 0\n{HEADER}"));
    bench.until(0, "halt");
    for _ in 0..10 {
        bench.step();
    }
    let hart = bench.chip.hart(0);
    assert_eq!(hart.pc(), 0x7FFC);
    // and it is still that one: `mepc`
    let at = hart.read_csr(ArchitecturalState::csr_index(0x341).unwrap());
    assert_eq!(Some(at), program.value("main").map(u64::from));
}

/// A program looks functions up, and lets the chip begin again with a program in the memories.
#[test]
fn a_program_begins_again() {
    let (mut bench, program) = boots(
        &format!(
            "main:   lhu   s1, 0x7DFA(zero)
        li    a0, 0x5253
        li    a1, 1
        jalr  s1
        jalr  a0
        li    a0, 0x5A5A
        li    a1, 1
        jalr  s1
        mv    s2, a0            # no such function
        la    t0, there         # a program for the memories, with its header
        li    t1, 0x20001000
        li    t2, 10
copy:   lw    t3, (t0)
        sw    t3, (t1)
        addi  t0, t0, 4
        addi  t1, t1, 4
        addi  t2, t2, -1
        bnez  t2, copy
        li    a0, 0x4252
        li    a1, 1
        jalr  s1
        mv    t0, a0
        li    a0, 0x103
        li    a1, 1
        li    a2, 0x20001000
        li    a3, 0x100
last:   jalr  t0
there:  li    a0, 77
        j     there
        {HEADER}
        .word 0, 0, 0
        {HEADER}"
        )
        .replace("0x7DFA(zero)", "0x7DFA - 0x8000(s3)")
        .replace("main:   ", "main: li s3, 0x8000\n        "),
    );
    comes(&mut bench, &program, 0, "last");
    assert_eq!(bench.x(0, 18), 0);
    bench.until(0, "start");
    bench.until_at(0, 0x2000_1004, "the program in the memories");
    assert_eq!(bench.x(0, A0), 77);
}

/// What a program left in the watchdog's words (§5.2.4), the last four of them, for a program in the memories at 0x20001000. It notes its
/// stack and comes back.
fn left_in_the_watchdog(words: [u32; 4]) -> (Bench, Program) {
    let (mut bench, program) = boots(&format!("main: li a0, 42\nend: j end\n{HEADER}"));
    bench.until(0, "start");
    for (n, word) in (0..).zip(words) {
        bench
            .chip
            .rest
            .watchdog
            .write(0x1C + 4 * n, Change::Write, word)
            .unwrap();
    }
    let hart = ArchitecturalState::zeroed_at(0);
    let there = assemble(
        &hart,
        0x2000_1000,
        "li t0, 0x20003000; sw sp, (t0); li sp, 0; li a1, 2; ret",
    )
    .unwrap();
    bench.chip.rest.sram.write(0x1000, &there.bytes);
    (bench, program)
}

const MAGIC: u32 = 0xB007_C0D3;
const THERE: u32 = 0x2000_1000;

#[test]
fn a_program_goes_on_where_the_watchdog_says() {
    let unwritten = !0x2000_3000;
    let right = [MAGIC, THERE ^ MAGIC.wrapping_neg(), 0x2003_0000, THERE];
    let (mut bench, program) = left_in_the_watchdog(right);
    comes(&mut bench, &program, 0, "end");
    assert_eq!(
        (bench.word(0x2000_3000), bench.x(0, 2)),
        (0x2003_0000, 0x2008_2000)
    );
    // only once
    assert_eq!(bench.chip.rest.watchdog.read(0x1C), Some(0));
    // with a wrong number none of it counts, and the word stays
    for wrong in [
        [MAGIC ^ 1, right[1], right[2], THERE],
        [MAGIC, right[1] ^ 1, right[2], THERE],
    ] {
        let (mut bench, program) = left_in_the_watchdog(wrong);
        comes(&mut bench, &program, 0, "end");
        assert_eq!(
            (bench.word(0x2000_3000), bench.chip.rest.watchdog.read(0x1C)),
            (unwritten, Some(wrong[0]))
        );
    }
}

/// A restart of the processors alone leaves the cache as it was. If the flash memory has another program by then, that one runs.
#[test]
fn the_cache_forgets_the_program_before() {
    // in the first line of the cache, and in the last one of each of its two halves
    let text = |n: u32| {
        format!("main: li a0, {n}\nj there\n.org 0x200\n{HEADER}\n.org 0x1FF8\nthere: li a1, {n}\nj far\n.org 0x3FF8\nfar: li a2, {n}\nend: j end\n")
    };
    let (mut bench, program) = boots(&text(1));
    comes(&mut bench, &program, 0, "end");
    assert_eq!([A0, A1, A2].map(|n| bench.x(0, n)), [1; 3]);
    let (_, other) = boots(&text(2));
    assert!(bench.outside.flash.put(0, &other.bytes));
    bench
        .chip
        .rest
        .psm
        .write(8, Change::Write, psm::PROC0 | psm::PROC1)
        .unwrap();
    bench
        .chip
        .rest
        .watchdog
        .write(0, Change::Write, 1 << 31)
        .unwrap();
    bench.until(0, "start");
    comes(&mut bench, &program, 0, "end");
    assert_eq!([A0, A1, A2].map(|n| bench.x(0, n)), [2; 3]);
}

/// The kinds of a start that are no address (§5.2.4.1): 2 is the drive on USB, and an unknown one the usual way.
#[test]
fn the_kinds_of_a_start() {
    let kind = |kind: u32| [MAGIC, MAGIC ^ MAGIC.wrapping_neg(), kind, MAGIC];
    let (mut bench, _) = left_in_the_watchdog(kind(2));
    let usb = bench.until(0, "usb").chip.hart(0).pc();
    for _ in 0..100 {
        bench.step();
    }
    assert_eq!(
        (bench.chip.hart(0).pc(), bench.chip.rest.watchdog.read(0x1C)),
        (usb, Some(0))
    );
    let (mut bench, program) = left_in_the_watchdog(kind(4));
    comes(&mut bench, &program, 0, "end");
}

/// Table 452: four ways to read, with four clocks each, and then it gives up. Here it looks at one word each time.
#[test]
fn sixteen_ways_to_read() {
    let text = crate::rp2350::rom::text().replace("li    a1, 0x1000", "li    a1, 4");
    let rom = assemble(&ArchitecturalState::zeroed_at(0), 0, &text).unwrap();
    let mut bench = Bench::with(rom);
    let mut ways = Vec::new();
    for _ in 0..16 {
        bench.until(0, "find");
        ways.push([0xC, 0x10, 0x14].map(|offset| bench.chip.rest.qmi.read(offset).unwrap()));
        bench.until(0, "none");
    }
    let shapes = [
        [0x0004_92A8, 0xEB],
        [0x0000_9114, 0xBB],
        [0x0002_1000, 0x0B],
        [0x0000_1000, 0x03],
    ];
    let due = [3, 6, 12, 24]
        .map(|clock| shapes.map(|[shape, command]| [0x4000_0000 | clock, shape, command]));
    assert_eq!(ways, due.concat());
    bench.until(0, "usb");
}

/// A program that finds these functions by their two letters and calls them with these values. `before` runs first. It runs in the
/// memories, because it changes the way to the flash memory.
fn calls(before: &str, calls: &[(&str, [u32; 4])]) -> (Bench, Program) {
    let mut text = format!(
        "main: {before}\n li s3, 0x8000\n lhu s1, 0x7DFA - 0x8000(s3)\n li s4, 0x20003000\n"
    );
    for (name, [a, b, c, d]) in calls {
        let code = u32::from(name.as_bytes()[0]) | u32::from(name.as_bytes()[1]) << 8;
        writeln!(text, "li a0, {code}; li a1, 1; jalr s1; mv s2, a0").unwrap();
        writeln!(
            text,
            "li a0, {a}; li a1, {b}; li a2, {c}; li a3, {d}; jalr s2; sw a0, (s4); addi s4, s4, 4"
        )
        .unwrap();
    }
    let (mut bench, _) = boots(&format!("main: li t0, {THERE}\njr t0\n{HEADER}"));
    let program = assemble(
        &ArchitecturalState::zeroed_at(0),
        THERE,
        &format!("{text}\nend: j end"),
    )
    .unwrap();
    bench.chip.rest.sram.write(0x1000, &program.bytes);
    (bench, program)
}

/// The same, run to its end. The answers follow.
fn serves(before: &str, with: &[(&str, [u32; 4])]) -> (Bench, Vec<u32>) {
    let (mut bench, program) = calls(before, with);
    comes(&mut bench, &program, 0, "end");
    let answers = (0..with.len() as u64)
        .map(|n| bench.word(0x2000_3000 + 4 * n))
        .collect();
    (bench, answers)
}

/// The timing, the shape and the command of both memories, and the divider of the direct way.
fn ways(bench: &mut Bench) -> ([[u32; 3]; 2], u32) {
    let mut read = |offset: u64| bench.chip.rest.qmi.read(offset).unwrap();
    let both = [0xC, 0x20].map(|at| [at, at + 4, at + 8].map(&mut read));
    (both, read(0) >> 22 & 0xFF)
}

/// §5.4.8.14 and §5.4.8.6. The program is found with the command EBh, and what sets that again stands at the beginning of the boot RAM.
#[test]
fn the_ways_to_read() {
    let (mut bench, _) = serves("", &[]);
    assert_eq!(ways(&mut bench), ([[0x4000_0003, 0x0004_92A8, 0xEB]; 2], 3));
    let there = [0, 4, 8].map(|at| bench.chip.rest.boot_ram.read(at).unwrap());
    let place = crate::rp2350::rom::own().value("read_mode").unwrap();
    // addi a0, zero, 3; addi a1, zero, 3; jalr zero, read_mode(zero)
    assert_eq!(there, [0x0030_0513, 0x0030_0593, 0x67 | place << 20]);
    // and here it is found with BBh and another clock
    let text = crate::rp2350::rom::text()
        .replace("li    s3, 3", "li    s3, 2")
        .replace("li    s2, 3", "li    s2, 6");
    let mut other = Bench::with(assemble(&ArchitecturalState::zeroed_at(0), 0, &text).unwrap());
    let program = assemble(
        &ArchitecturalState::zeroed_at(0),
        FLASH,
        &format!("main: j main\n{HEADER}"),
    )
    .unwrap();
    assert!(other.outside.flash.put(0, &program.bytes));
    other.until_at(0, FLASH.into(), "main");
    assert_eq!(
        [0, 4].map(|at| other.chip.rest.boot_ram.read(at).unwrap()),
        [0x0020_0513, 0x0060_0593]
    );
    let after = |calls: &[(&str, [u32; 4])]| ways(&mut serves("", calls).0);
    assert_eq!(
        after(&[("XM", [0, 7, 0, 0])]),
        ([[0x4000_0007, 0x0000_1000, 0x03]; 2], 7)
    );
    assert_eq!(
        after(&[("XM", [1, 6, 0, 0])]),
        ([[0x4000_0006, 0x0002_1000, 0x0B]; 2], 6)
    );
    assert_eq!(
        after(&[("XM", [2, 5, 0, 0])]),
        ([[0x4000_0005, 0x0000_9114, 0xBB]; 2], 5)
    );
    assert_eq!(
        after(&[("XM", [3, 4, 0, 0])]),
        ([[0x4000_0004, 0x0004_92A8, 0xEB]; 2], 4)
    );
    assert_eq!(
        after(&[("CX", [3, 4, 0, 0])]),
        ([[0x4000_000C, 0x0000_1000, 0x03]; 2], 12)
    );
    // of the direct way it changes the clock and nothing else
    let (mut bench, _) = serves(
        "li t0, 0x400D0000; li t1, 0x3FC000C1; sw t1, (t0)",
        &[("XM", [3, 4, 0, 0])],
    );
    assert_eq!(
        bench.chip.rest.qmi.read(0).unwrap() & 0xFFC0_00FF,
        0x0100_00C1
    );
}

/// Each function does its own work and not that of the one behind it.
#[test]
fn a_function_ends_where_it_should() {
    let rom = crate::rp2350::rom::own();
    let comes_by = |name: &str, label: &str| {
        let (mut bench, program) = calls("", &[(name, [4, 3, 0, 0])]);
        bench.until_at(0, u64::from(THERE), "main");
        let (end, at) = (program.value("end"), rom.value(label).expect(label));
        let mut has = false;
        while Some(bench.chip.hart(0).pc() as u32) != end {
            bench.step();
            has |= bench.chip.hart(0).pc() == u64::from(at);
        }
        has
    };
    for (name, own, next) in [
        ("IF", "connect", "flush"),
        ("FC", "flush", "panes"),
        ("RA", "panes", "slow"),
        ("CX", "slow", "forget"),
        ("SR", "forget", "again"),
    ] {
        assert_eq!(
            [own, next].map(|label| comes_by(name, label)),
            [true, false],
            "{name}"
        );
    }
}

/// §5.4.8.12: every pane shows its own four megabytes of its memory again.
#[test]
fn the_panes_become_their_own() {
    let scramble = "li t0, 0x400D0034; li t1, 0x1000123; sw t1, (t0); sw t1, 4(t0); sw t1, 8(t0); sw t1, 12(t0); sw t1, 16(t0); sw t1, 20(t0); sw t1, 24(t0); sw t1, 28(t0)";
    let panes = |bench: &mut Bench| {
        (0..8)
            .map(|n| bench.chip.rest.qmi.read(0x34 + 4 * n).unwrap())
            .collect::<Vec<_>>()
    };
    let (mut bench, _) = serves(scramble, &[]);
    assert_eq!(panes(&mut bench), [0x0100_0123; 8]);
    let (mut bench, _) = serves(scramble, &[("RA", [0; 4])]);
    assert_eq!(
        panes(&mut bench),
        (0..8)
            .map(|n| 0x0400_0000 + 0x400 * (n % 4))
            .collect::<Vec<_>>()
    );
}

/// §5.4.8.3: the six pads have the values of a reset without their latch, and their pins the function of the flash memory. The pin before is left alone.
#[test]
fn the_lines_are_connected_again() {
    // another part of the chip has been let go by then, and is not waited for
    let before = "li t0, 0x40023000; li t1, 0x4000000; sw t1, (t0); li t0, 0x40040000; li t1, 0x33; sw t1, 0x10(t0); sw t1, 0x18(t0); li t0, 0x40030000; li t1, 5; sw t1, 0xC(t0)";
    let (mut bench, _) = serves(before, &[("IF", [0; 4])]);
    let pads = [4, 8, 0xC, 0x10, 0x14, 0x18].map(|at| bench.chip.rest.pads[1].read(at).unwrap());
    assert_eq!(pads, [0x56, 0x56, 0x56, 0x5A, 0x5A, 0x5A]);
    let pins = [0xC, 0x14, 0x1C, 0x24, 0x2C, 0x34, 0x3C]
        .map(|at| bench.chip.rest.banks[1].read(at).unwrap() & 0x1F);
    assert_eq!(pins, [5, 0, 0, 0, 0, 0, 0]);
}

/// §5.4.8.1: the locks are free again if the caller asks for the state that belongs to both processors.
#[test]
fn the_locks_become_free() {
    let claims = "li t0, 0x400E0000; addi t0, t0, 0x7FF; lw t1, 13(t0); lw t1, 41(t0)";
    let locks = |flags: u32| {
        serves(claims, &[("SR", [flags, 0, 0, 0])])
            .0
            .chip
            .rest
            .boot_ram
            .read(0x808)
    };
    assert_eq!([3, 4, 7].map(locks), [Some(0x7E), Some(0xFF), Some(0xFF)]);
}

/// What the table has for which caller: a function for these processors, or the place of a value. Nothing for the Arm ones.
#[test]
fn the_table_answers_for_the_caller() {
    let rom = crate::rp2350::rom::own();
    let asks = |code: u32, flags: u32| {
        let text = format!("main: li s3, 0x8000; lhu s1, 0x7DFA - 0x8000(s3); li a0, {code}; li a1, {flags}; jalr s1\nend: j end\n{HEADER}");
        let (mut bench, program) = boots(&text);
        comes(&mut bench, &program, 0, "end");
        bench.x(0, A0)
    };
    let (function, value) = (rom.value("again").unwrap(), rom.value("place").unwrap());
    assert_eq!(
        [1, 3, 4, 0x10, 0x40].map(|flags| asks(0x4252, flags)),
        [function, function, 0, 0, 0]
    );
    assert_eq!([1, 4, 0x40].map(|flags| asks(0x4658, flags)), [0, 0, value]);
    let at = value as usize;
    assert_eq!(rom.bytes[at..at + 4], 0x400E_0000_u32.to_le_bytes());
}

/// §5.4.8.24: after so many milliseconds, and at once if there are none. A kind that there is not and the Arm processors are refused.
#[test]
fn a_restart_and_its_kinds() {
    let refused = [
        ("RB", [1, 0, 0, 0]),
        ("RB", [5, 0, 0, 0]),
        ("RB", [15, 0, 0, 0]),
        ("RB", [0x10, 0, 0, 0]),
    ];
    let (mut bench, answers) = serves("", &refused);
    assert_eq!(
        answers
            .iter()
            .map(|answer| *answer as i32)
            .collect::<Vec<_>>(),
        [-5, -5, -5, -12]
    );
    assert_eq!(bench.chip.rest.watchdog.read(0), Some(0x0700_0000));
    // the first number of cycles is from the call on, and a tick is twelve cycles
    for (delay, due) in [(3, 36_000), (0, 12)] {
        let (mut bench, _) = calls(
            "li t0, 0x400D8000; li t1, 0xB007C0D3; sw t1, 0x1C(t0)",
            &[("RB", [0x120, delay, 0, 0])],
        );
        let from = bench.until(0, "some").chip.cycles();
        // everything but the two oscillators begins again
        assert_eq!(bench.chip.rest.psm.read(8), Some(0x01FF_FFF3));
        let (mut steps, mut last) = (0, 0);
        while bench.chip.is_out(0) {
            last = bench.chip.hart(0).pc();
            bench.step();
            steps += 1;
        }
        if delay > 0 {
            assert_eq!(Some(last as u32), crate::rp2350::rom::own().value("stay"));
        }
        let cycles = bench.chip.cycles() - from;
        assert!(
            (due..due + 24).contains(&cycles) && steps > 0,
            "{delay}: {cycles}"
        );
        assert_eq!(bench.chip.rest.watchdog.read(0x1C), Some(0));
    }
    // it comes back if the caller does not ask it to stay
    let (_, answers) = serves("", &[("RB", [0x20, 3, 0, 0])]);
    assert_eq!(answers, [0]);
    // at an address, with a stack
    let (mut bench, _) = serves("", &[("RB", [13, 1, THERE, 0x2004_0000])]);
    let there = assemble(
        &ArchitecturalState::zeroed_at(0),
        THERE,
        "mv a5, sp\nj there\nthere: j there",
    )
    .unwrap();
    bench.chip.rest.sram.write(0x1000, &there.bytes);
    bench
        .until(0, "start")
        .until_at(0, u64::from(THERE) + 8, "the address");
    assert_eq!(bench.x(0, 15), 0x2004_0000);
}
