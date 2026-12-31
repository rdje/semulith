//! The memories, how long they take, and who may reach them.
use super::*;

/// The specification's wait states (§4.1.3.1, §4.3.5): two without the cache; with it, three for a line that it has not and none for one
/// that it has. A program that goes straight on waits once for a word.
#[test]
fn the_flash_makes_a_program_wait_and_the_cache_helps() {
    // Four words of instructions that take a cycle each, and a branch.
    let run = |cache: u32| {
        let mut bench = Bench::new(&format!(
            "main: ldr r0, =0x4001e540; movs r1, #{cache}; str r1, [r0]; movs r3, #3; b.w loop
             .balign 16
             loop: nop; nop; nop; nop; nop; nop; subs r3, #1; bne loop; done: b done"
        ));
        let mut times = Vec::new();
        for _ in 0..3 {
            bench.run_until("loop");
            let from = bench.chip.processor().cycles();
            bench.step();
            while !["loop", "done"]
                .map(|label| bench.at(label))
                .contains(&bench.chip.processor().pc())
            {
                bench.step();
            }
            times.push(bench.chip.processor().cycles() - from);
        }
        times
    };
    let quick = run_from_ram();
    let without = run(0);
    assert_eq!(without[0], quick + 4 * 2, "{without:?}");
    assert_eq!(without[1], without[0]);
    let with = run(1);
    // The four words are one line of the cache.
    assert_eq!(with[0], quick + 3, "{with:?}");
    assert_eq!(with[1], quick, "{with:?}");
}

/// The cycles of the same loop where nothing waits, by the processor's own count.
fn run_from_ram() -> u64 {
    let mut bench = Bench::new(
        "main: ldr r0, =0x20000000; adr r1, loop; movs r2, #0
         copy: ldr r3, [r1, r2]; str r3, [r0, r2]; adds r2, #4; cmp r2, #20; bne copy
         movs r3, #3; adds r0, #1; bx r0
         .balign 16
         loop: nop; nop; nop; nop; nop; nop; subs r3, #1; bne loop; done: b done",
    );
    while bench.chip.processor().pc() != 0x2000_0000 {
        bench.step();
    }
    let from = bench.chip.processor().cycles();
    bench.step();
    while bench.chip.processor().pc() != 0x2000_0000 {
        bench.step();
    }
    bench.chip.processor().cycles() - from
}

/// The same memory is at two places (§4.2.3).
#[test]
fn the_memory_for_instructions_is_that_for_data() {
    let mut bench = Bench::new("main: b main");
    bench.store(0x2001_FFFC, 0x1122_3344).expect("the memory");
    assert_eq!(bench.load(0x0081_FFFC), Ok(0x1122_3344));
    bench.store(0x0080_0010, 5).expect("the memory");
    assert_eq!(bench.load(0x2000_0010), Ok(5));
    refused(bench.load(0x2002_0000));
    refused(bench.load(0x0082_0000));
    refused(bench.load(0x0008_0000));
    assert_eq!(bench.chip.notes().unmapped, 3);
}

/// A program writes a word of the flash and goes on in the memory meanwhile; one in the flash stands until it is done (§4.3).
#[test]
fn a_program_in_the_flash_stands_while_the_flash_is_written() {
    let mut bench = Bench::new(
        "main: ldr r0, =0x4001e504; movs r1, #1; str r1, [r0]
         ldr r2, =0x00010000; ldr r3, =0xcafe0001; write: str r3, [r2]; done: ldr r4, [r2]; end: b end",
    );
    let from = bench.run_until("write");
    bench.step();
    bench.run_until("done");
    assert_eq!(bench.step(), None, "it stands");
    let to = bench.run_until("end");
    assert_eq!(bench.r(4), 0xCAFE_0001);
    // 42.5 microseconds (§4.3.10).
    assert!((680..690).contains(&(to - from)), "{}", to - from);
}

/// Three words: the third one waits until the first one is written, and time goes on for everyone (§4.3.1).
#[test]
fn a_store_waits_for_room() {
    let mut bench = Bench::new(
        "main: ldr r0, =0x20000000; adr r1, copy; movs r2, #0
         again: ldr r3, [r1, r2]; str r3, [r0, r2]; adds r2, #4; cmp r2, #40; bne again
         adds r0, #1; bx r0
         .balign 4
         copy: ldr r0, =0x4001e504; movs r1, #1; str r1, [r0]; mov.w r2, #0x10000; movs r3, #7
         stmia r2!, {r1, r3}; str r1, [r2]; end: b end
         .ltorg",
    );
    let mut longest = 0;
    let mut before = 0;
    while bench.chip.ticks() < 3000 {
        bench.step();
        longest = longest.max(bench.chip.ticks() - before);
        before = bench.chip.ticks();
    }
    assert!((640..=680).contains(&longest), "{longest}");
    let words = &bench.chip.flash().code()[0x1_0000..0x1_000C];
    assert_eq!(words, [1, 0, 0, 0, 7, 0, 0, 0, 1, 0, 0, 0]);
}

/// The access lists stand before the flash (§4.8).
#[test]
fn a_list_keeps_a_page() {
    let mut bench = Bench::new("main: b main");
    for (offset, data) in [(0x800, 0x1_0000), (0x804, 0x1000), (0x808, 6)] {
        bench.store(0x4001_E000 + offset, data).expect("the lists");
    }
    bench.run_to(10);
    refused(bench.load(0x1_0000));
    assert!(bench.load(0x1_1000).is_ok());
    bench.store(0x4001_E504, 1).expect("the controller");
    refused(bench.store(0x1_0000, 0));
    bench.store(0x4001_E504, 2).expect("the controller");
    refused(bench.store(0x4001_E508, 0x1_0000));
    refused(bench.store(0x4001_E50C, 1));
    bench.store(0x4001_E508, 0x1_1000).expect("another page");
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// The factory registers and the user's settings.
#[test]
fn a_program_reads_who_the_chip_is() {
    let mut bench = Bench::with("main: b main", &[(0x80, 0xAA55)]);
    assert_eq!(bench.load(0x1000_0060), Ok(0x1234_5678));
    assert_eq!(bench.load(0x1000_0100), Ok(0x52833));
    assert_eq!(bench.load(0x1000_1080), Ok(0xAA55));
    assert_eq!(bench.load(0x1000_1084), Ok(0xFFFF_FFFF));
    bench.store(0x1000_0060, 0).expect("nothing happens");
    bench.store(0x1000_1080, 0).expect("nothing happens");
    assert_eq!(bench.load(0x1000_0060), Ok(0x1234_5678));
    assert_eq!(bench.load(0x1000_1080), Ok(0xAA55));
    assert_eq!(bench.chip.notes().ignored, 2);
}

/// Every place behind the slower bridge: a device, or a fault that is counted.
#[test]
fn every_number_has_its_device_or_is_missing() {
    let there = [
        0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 16, 17, 20, 21, 22, 23, 24, 25, 26, 27, 28, 30,
        31, 32, 33, 34, 35, 36, 40, 45, 47,
    ];
    let mut bench = Bench::new("main: b main");
    let mut missing = 0;
    for number in 0..48 {
        let answer = bench.load(0x4000_0304 + 0x1000 * number);
        if there.contains(&number) {
            assert_eq!(answer, Ok(0), "{number}");
        } else {
            refused(answer);
            missing += 1;
        }
        assert_eq!(bench.chip.notes().unmodelled, missing, "{number}");
    }
    // The interconnect has no interrupts, and the controller of the flash has none.
    assert_eq!(bench.chip.notes().strays, 2);
    refused(bench.load(0x4003_0000));
    refused(bench.load(0x6000_0000));
}
