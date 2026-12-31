//! The watcher of the memory in the chip: programs that touch what is watched, and who else does.
use super::places::{before_with, deeds};
use super::*;

const WATCH: u64 = 0x4002_0000;
/// Two ways are watched: 1 for writes, 2 for reads.
const BOTH: u64 = 3;

impl Bench {
    /// The first region has these bytes, and is watched.
    fn watches(&mut self, first: u64, last: u64, ways: u64) {
        for (offset, data) in [(0x600, first), (0x604, last), (0x510, ways)] {
            self.store(WATCH + offset, data).expect("the watcher");
        }
    }

    /// The events of the first region since the last call, writes and then reads.
    fn seen(&mut self) -> [u64; 2] {
        let now = self.chip.ticks();
        self.run_to(now + 2);
        [WATCH + 0x100, WATCH + 0x104].map(|event| {
            let happened = self.load(event).expect("an event");
            self.store(event, 0).expect("an event");
            happened
        })
    }

    /// The handler of the interrupt that no program can mask is at `nmi`.
    fn with_nmi(body: &str) -> Self {
        let mut bench = Self::new(body);
        let handler = bench.at("nmi") + 1;
        bench.chip.flash_mut().code_mut()[8..12].copy_from_slice(&handler.to_le_bytes());
        bench
    }
}

/// The program watches one word, with every other interrupt off. Two stores beside it and a load of it are nothing; then it stores there.
#[test]
fn a_store_in_a_watched_word_brings_the_nmi() {
    let mut bench = Bench::with_nmi(
        "main: cpsid i; ldr r0, =0x40020000
         ldr r1, =0x20000100; str r1, [r0, #0x600]; adds r1, #3; str r1, [r0, #0x604]
         movs r1, #1; str r1, [r0, #0x514]; str r1, [r0, #0x324]
         ldr r2, =0x200000fc; movs r3, #7
         str r3, [r2]; str r3, [r2, #8]; ldr r4, [r2, #4]; nop; nop; nop
         touch: str r3, [r2, #4]
         after: nop; nop; nop; nop
         done: b done
         nmi: mrs r5, ipsr; adds r7, #1; ldr r6, [r0, #0x100]; movs r1, #0; str r1, [r0, #0x100]
         ldr r8, [sp, #0x18]; bx lr",
    );
    bench.run_until("touch");
    assert_eq!(bench.r(7), 0, "nothing until then");
    bench.run_until("done");
    assert_eq!((bench.r(5), bench.r(7), bench.r(6)), (2, 1, 1));
    assert_eq!(bench.word(0x2000_0100), 7, "the store happens all the same");
    // Two cycles are at most two instructions.
    let after = bench.at("after");
    assert!(
        (after..=after + 2).contains(&bench.r(8)),
        "{:#x}",
        bench.r(8)
    );
}

/// The watcher's own interrupt has the number 32, and tells the part of the devices that was read.
#[test]
fn a_load_of_a_watched_device_interrupts() {
    let mut bench = Bench::new(
        "main: ldr r0, =0x40020000; ldr r1, =0x2000; str r1, [r0, #0x6c8]
         movs r1, #0x2000000; str r1, [r0, #0x514]; str r1, [r0, #0x304]
         ldr r2, =0xe000e104; movs r1, #1; str r1, [r2]
         ldr r2, =0x4000c000; ldr r3, [r2, #0x508]; nop; nop; nop; nop
         touch: ldr r2, =0x4000d000; ldr r3, [r2, #0x508]; nop; nop; nop; nop
         done: b done
         irq: mrs r5, ipsr; adds r7, #1; ldr r6, [r0, #0x404]; movs r1, #0; str r1, [r0, #0x164]; ldr r1, [r0, #0x164]; bx lr",
    );
    bench.run_until("touch");
    assert_eq!(bench.r(7), 0, "the thermometer is not watched");
    bench.run_until("done");
    assert_eq!((bench.r(5), bench.r(7), bench.r(6)), (16 + 32, 1, 1 << 13));
}

/// An event that is on its way when the processor falls asleep wakes it at once.
#[test]
fn an_access_just_before_the_sleep_wakes_the_processor() {
    for (enable, handler) in [(0x304, "irq"), (0x324, "nmi")] {
        let mut bench = Bench::with_nmi(&format!(
            "main: ldr r0, =0x40020000; ldr r1, =0x20000100; str r1, [r0, #0x600]; str r1, [r0, #0x604]
             ldr r2, =0xe000e104; movs r3, #1; str r3, [r2]; str r3, [r0, #{enable:#x}]; str r3, [r0, #0x514]; nop; nop
             touch: strb r3, [r1]; wfi; b touch
             irq: b irq
             nmi: b nmi"
        ));
        let from = bench.run_until("touch");
        let took = bench.run_until(handler) - from;
        assert!(took < 8, "{handler}: {took}");
    }
}

/// What the serial port moves by itself is not seen, and the same bytes for the processor are.
#[test]
fn a_device_that_moves_a_buffer_is_not_seen() {
    let deed = deeds()
        .into_iter()
        .find(|deed| deed.number == 2)
        .expect("the port");
    let mut bench = before_with(&deed, "main: b main");
    bench.watches(0x2000_0100, 0x2000_01FF, BOTH);
    bench.store(deed.base() + deed.task, 1).expect("the task");
    let now = bench.chip.ticks();
    bench.run_to(now + deed.takes + 10);
    assert_eq!(
        bench.load(deed.base() + deed.event),
        Ok(1),
        "it has sent them"
    );
    assert_eq!(bench.seen(), [0, 0]);
    bench.load(0x2000_0100).expect("the memory");
    assert_eq!(bench.seen(), [0, 1]);
    bench.store(0x2000_0100, 0).expect("the memory");
    assert_eq!(bench.seen(), [1, 0]);
}

/// The width of an access counts, and the way for instructions to the same memory is not watched.
#[test]
fn an_access_is_seen_with_all_of_its_bytes() {
    let mut bench = Bench::new("main: b main");
    bench.watches(0x2000_0101, 0x2000_0101, BOTH);
    for (addr, width, wanted) in [
        (0x2000_0100, AccessWidth::B, 0),
        (0x2000_0101, AccessWidth::B, 1),
        (0x2000_0102, AccessWidth::B, 0),
        (0x2000_0100, AccessWidth::H, 1),
        (0x2000_0102, AccessWidth::H, 0),
        (0x2000_0100, AccessWidth::W, 1),
        (0x0080_0101, AccessWidth::B, 0),
    ] {
        bench
            .ask(Request::Load { width, addr })
            .expect("the memory");
        assert_eq!(
            bench.seen(),
            [0, wanted],
            "a load of {width:?} at {addr:#x}"
        );
        let data = 0;
        bench
            .ask(Request::Store { width, addr, data })
            .expect("the memory");
        assert_eq!(
            bench.seen(),
            [wanted, 0],
            "a store of {width:?} at {addr:#x}"
        );
    }
}

/// A place without a device answers with a fault, and is watched like the others.
#[test]
fn an_access_that_is_refused_is_seen() {
    let mut bench = Bench::new("main: b main");
    bench.watches(0x4000_1000, 0x4000_1FFF, BOTH);
    refused(bench.load(0x4000_1000));
    assert_eq!(bench.seen(), [0, 1]);
    refused(bench.store(0x4000_1000, 0));
    assert_eq!(bench.seen(), [1, 0]);
}

/// The settings from before an access decide, also when it changes them.
#[test]
fn a_store_that_begins_to_watch_is_not_seen_itself() {
    let mut bench = Bench::new("main: b main");
    bench.watches(WATCH, WATCH + 0xFFF, BOTH);
    let now = bench.chip.ticks();
    bench.run_to(now + 2);
    let events = [0x100, 0x104].map(|event| bench.load(WATCH + event));
    // The first load is seen, but the second one comes at the same time.
    assert_eq!(events, [Ok(0), Ok(0)]);
    assert_eq!(bench.seen(), [0, 1]);
    bench.store(WATCH + 0x510, 0).expect("the watcher");
    assert_eq!(bench.seen()[0], 1, "the store that ends it is seen");
}

/// An event of the watcher starts a task of another device.
#[test]
fn the_interconnect_takes_the_events_of_the_watcher() {
    let mut bench = Bench::new("main: b main");
    for (offset, data) in [(0x510, WATCH + 0x100), (0x514, 0x4001_4000), (0x504, 1)] {
        bench
            .store(0x4001_F000 + offset, data)
            .expect("the interconnect");
    }
    bench.watches(0x2000_0100, 0x2000_0103, BOTH);
    bench.load(0x2000_0100).expect("the memory");
    assert_eq!(bench.seen(), [0, 1]);
    assert_eq!(bench.load(0x4001_4100), Ok(0), "a load");
    bench.store(0x2000_0100, 1).expect("the memory");
    let now = bench.chip.ticks();
    bench.run_to(now + 5);
    assert_eq!(bench.load(0x4001_4100), Ok(1), "a store");
}

/// A program that jumps to where it is does nothing, unless the instruction itself is watched: then each time makes an event.
#[test]
fn a_loop_in_watched_memory_never_rests() {
    for (place, is_watched) in [(0x2000_0200, true), (0x0080_0200, false)] {
        let mut bench = Bench::new(&format!(
            "main: ldr r0, =0x20000200; ldr r1, =0xe7fee7fe; str r1, [r0]; ldr r0, ={:#x}; bx r0",
            place + 1
        ));
        bench.run_to(200);
        assert!(bench.chip.rests(), "nothing is watched");
        bench.watches(0x2000_0200, 0x2000_0203, 2);
        bench.run_to(220);
        assert_eq!(bench.chip.rests(), !is_watched);
        for _ in 0..2 {
            assert_eq!(bench.seen(), [0, is_watched.into()]);
        }
        // An instruction of two bytes is not seen in the bytes behind it.
        bench.watches(0x2000_0202, 0x2000_0203, 2);
        bench.seen();
        bench.run_to(260);
        assert!(bench.chip.rests() && bench.seen() == [0, 0]);
    }
}

/// A reset ends the watch.
#[test]
fn a_reset_ends_the_watch() {
    let mut bench = Bench::new(
        "main: ldr r0, =0xe000ed0c; ldr r1, =0x05fa0004; ldr r2, =0x20000100; ldr r3, [r2]; cmp r3, #1; beq done; movs r3, #1; str r3, [r2]
         ready: nop; str r1, [r0]; stay: b stay
         done: b done",
    );
    bench.run_until("ready");
    bench.watches(0x2000_0100, 0x2000_0103, BOTH);
    bench.store(WATCH + 0x320, 3).expect("the watcher");
    bench.run_until("done");
    for offset in [0x320, 0x510, 0x600, 0x604] {
        assert_eq!(bench.load(WATCH + offset), Ok(0), "{offset:#x}");
    }
    assert_eq!(bench.seen(), [0, 0]);
}
