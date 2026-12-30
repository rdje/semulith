//! The address map, and what an access costs.
use super::*;

const W: AccessWidth = AccessWidth::W;

fn load(addr: u32, width: AccessWidth) -> Request {
    Request::Load {
        width,
        addr: addr.into(),
    }
}

fn store(addr: u32, width: AccessWidth, data: u32) -> Request {
    Request::Store {
        width,
        addr: addr.into(),
        data: data.into(),
    }
}

fn started() -> Bench {
    let mut bench = Bench::new("main: b main");
    bench.until(0, "main");
    bench.write(0x4000_F000, 0x1FF_FFFF);
    bench
}

/// Four memories take turns with their words, and each stands once more by itself. Two small ones follow.
#[test]
fn the_six_memories() {
    let mut bench = started();
    for n in 0..16 {
        bench.write(0x2000_0000 + 4 * n, 0x100 + n);
    }
    for bank in 0..4 {
        for n in 0..4 {
            assert_eq!(
                bench.read(0x2100_0000 + 0x1_0000 * bank + 4 * n),
                0x100 + 4 * n + bank
            );
        }
    }
    bench.write(0x2103_FFFC, 0xAABB_CCDD);
    assert_eq!(bench.read(0x2003_FFFC), 0xAABB_CCDD);
    let bytes: Vec<_> = (0..4)
        .map(|n| bench.access(1, load(0x2103_FFFC + n, AccessWidth::B)).0)
        .collect();
    assert_eq!(bytes, [Ok(0xDD), Ok(0xCC), Ok(0xBB), Ok(0xAA)]);
    let (answer, _) = bench.access(0, store(0x2101_0006, AccessWidth::H, 0x1234));
    assert_eq!(answer, Ok(0));
    assert_eq!(bench.read(0x2000_0014), 0x1234_0105);
    for (addr, value) in [
        (0x2004_0000, 1),
        (0x2004_0FFC, 2),
        (0x2004_1000, 3),
        (0x2004_1FFC, 4),
    ] {
        bench.write(addr, value);
        assert_eq!((bench.read(addr), bench.word(addr.into())), (value, value));
    }
    assert!(bench.chip.load_image(0x2004_1FFD, &[0; 4]).is_err());
    assert!(bench.chip.read_ram(0x2100_0000, &mut [0; 4]).is_err());
}

/// The counters of the bus say which memory an access has reached, and a memory that is powered down is noted.
#[test]
fn who_answers_an_access() {
    let mut bench = started();
    // The first address and the last, the event of its port, and its bit in MEMPOWERDOWN.
    for (first, last, event, down) in [
        (0x0000_0000, 0x0000_3FFC, 0x13, None),
        (0x2000_0000, 0x2003_FFF0, 0x0F, Some(0)),
        (0x2000_0004, 0x2003_FFF4, 0x0D, Some(1)),
        (0x2000_0008, 0x2003_FFF8, 0x0B, Some(2)),
        (0x2000_000C, 0x2003_FFFC, 0x09, Some(3)),
        (0x2100_0000, 0x2100_FFFC, 0x0F, Some(0)),
        (0x2103_0000, 0x2103_FFFC, 0x09, Some(3)),
        (0x2004_0000, 0x2004_0FFC, 0x07, Some(4)),
        (0x2004_1000, 0x2004_1FFC, 0x05, Some(5)),
        (0x5040_0000, 0x5040_3FFC, 0x03, None),
        (0x4005_4000, 0x4005_7000, 0x01, None),
        (0x1400_0000, 0x1400_0008, 0x11, None),
        (0x1800_0000, 0x1800_0028, 0x11, None),
    ] {
        bench.write(0x4003_000C, event);
        bench.write(0x4000_4018, down.map_or(0, |bit| 1 << bit));
        let is_down = u64::from(down.is_some());
        let before = bench.chip.notes().powered_down;
        bench.write(0x4003_0008, 0);
        // The reads and writes of the counter are counted too, behind the bridge.
        let extra = u32::from(event == 1);
        for addr in [first, last] {
            bench.read(addr);
        }
        assert_eq!(bench.read(0x4003_0008), 2 + extra, "{first:#x}");
        assert_eq!(
            bench.chip.notes().powered_down,
            before + 2 * is_down,
            "{first:#x}"
        );
        bench.write(0x4000_4018, down.map_or(0x3F, |bit| 0x3F & !(1 << bit)));
        if (0x2000_0000..0x3000_0000).contains(&first) {
            bench.read(first);
            assert_eq!(bench.chip.notes().powered_down, before + 2, "{first:#x}");
        }
    }
}

/// Where nothing is, and where something is that has no model, a program gets a fault.
#[test]
fn the_holes_in_the_map() {
    let mut bench = started();
    for (addr, is_missing) in [
        (0x0000_4000, false),
        (0x0FFF_FFFC, false),
        (0x1400_4000, false),
        (0x1600_0000, false),
        (0x1800_4000, false),
        (0x2004_2000, false),
        (0x2104_0000, false),
        (0x4006_8000, false),
        (0x4007_0000, false),
        (0x5040_4000, false),
        (0xD000_1000, false),
        (0x4003_C000, true),
        (0x4004_0000, true),
        (0x4004_4000, true),
        (0x4004_8000, true),
        (0x4004_C000, true),
        (0x4005_0000, true),
        (0x4005_C000, true),
        (0x5000_0000, true),
        (0x5010_0000, true),
        (0x5020_0000, true),
        (0x5030_0000, true),
    ] {
        for request in [load(addr, W), store(addr, W, 0)] {
            let before = bench.chip.notes();
            let (answer, _) = bench.access(0, request);
            assert_eq!(answer, Err(Failure::AccessFault), "{addr:#x}");
            let after = bench.chip.notes();
            let more = (
                after.unmapped - before.unmapped,
                after.unmodelled - before.unmodelled,
            );
            assert_eq!(more, if is_missing { (0, 1) } else { (1, 0) }, "{addr:#x}");
        }
    }
    // A write to the ROM has no effect, but it is noted. The queue of the cache takes nothing.
    let (first, notes) = (bench.access(0, load(0, W)).0, bench.chip.notes());
    for (n, addr, width) in [
        (1, 0, W),
        (2, 2, AccessWidth::H),
        (3, 0x3FFF, AccessWidth::B),
    ] {
        assert_eq!(bench.access(0, store(addr, width, 0x55)).0, Ok(0));
        assert_eq!(bench.chip.notes().rom_writes, notes.rom_writes + n);
    }
    assert_eq!(bench.access(0, load(0, W)).0, first);
    assert_eq!(bench.access(0, load(0x3FFC, W)).0, Ok(0));
    assert_eq!(bench.chip.notes().unmapped, notes.unmapped);
    assert_eq!(bench.access(0, store(0x5040_0000, W, 0)).0, Ok(0));
    assert_eq!(bench.access(0, load(0x5040_0000, W)).0, Ok(0));
    // An access that begins inside and ends outside is no access.
    let halves = load(0x2004_1FFE, W);
    assert_eq!(bench.access(0, halves).0, Err(Failure::AccessFault));
}

/// Every device at its place, by a register that tells it from the others.
#[test]
fn every_device_is_at_its_place() {
    let mut bench = started();
    for (addr, value) in [
        (0x4000_0000, 0x2000_2927), // SYSINFO: CHIP_ID
        (0x4000_4014, 0x66),        // SYSCFG: DBGFORCE
        (0x4000_80A4, 0x7FFF),      // CLOCKS: WAKE_EN1
        (0x4000_C008, 0x1FF_FFFF),  // RESETS: RESET_DONE
        (0x4001_000C, 0x1_FFFF),    // PSM: DONE
        (0x4001_40EC, 0x1F),        // IO_BANK0: GPIO29_CTRL
        (0x4001_802C, 0x1F),        // IO_QSPI: GPIO_QSPI_SD3_CTRL
        (0x4001_C080, 0x5A),        // PADS_BANK0: SWD
        (0x4002_0018, 0x5A),        // PADS_QSPI: GPIO_QSPI_SS
        (0x4002_800C, 0x7_7000),    // PLL_SYS: PRIM
        (0x4002_C00C, 0x7_7000),    // PLL_USB: PRIM
        (0x4003_000C, 0x1F),        // BUSCTRL: PERFSEL0
        (0x4003_4034, 0x12),        // UART0: UARTIFLS
        (0x4003_8018, 0x91),        // UART1: UARTFR, and no pin holds its CTS high
        (0x4005_402C, 6),           // TIMER: DBGPAUSE
        (0x4005_802C, 0x200),       // WATCHDOG: TICK
        (0x4006_0000, 0xFA_BAA0),   // ROSC: CTRL, which runs
        (0x4006_4000, 0x10B1),      // VREG_AND_CHIP_RESET: VREG, and its output is good
        (0x4006_C000, 1),           // TBMAN: PLATFORM
        (0x1400_0000, 3),           // XIP: CTRL
        (0xD000_0050, 2),           // SIO: FIFO_ST
        (0xD000_0000, 0),           // SIO: CPUID
    ] {
        assert_eq!(bench.read(addr), value, "{addr:#x}");
    }
    assert_eq!(bench.access(1, load(0xD000_0000, W)).0, Ok(1));
    // Which of two equal devices is which: a value in one is not in the other.
    for (one, other) in [
        (0x4001_4004, 0x4001_8004),
        (0x4001_C004, 0x4002_0004),
        (0x4002_8008, 0x4002_C008),
        (0x4003_4024, 0x4003_8024),
    ] {
        let before = bench.read(other);
        bench.write(one, 0x11);
        assert_eq!(
            (bench.read(one), bench.read(other)),
            (0x11, before),
            "{one:#x}"
        );
    }
}

/// How long an instruction waits, for one that takes two cycles with a memory that answers at once.
#[test]
fn what_an_access_costs() {
    let mut bench = started();
    let mut cost = |request| bench.access(0, request).1 + 1;
    for (addr, reads, writes) in [
        (0x2000_0000, 2, 2),
        (0x2004_1000, 2, 2),
        (0xD000_0010, 1, 1),
        (0x4005_8010, 4, 5),
        (0x4005_A010, 4, 5),
        (0x4003_4024, 4, 5),
        (0x4003_5024, 4, 7),
        (0x4003_6024, 4, 7),
        (0x4003_7024, 4, 7),
        (0x1800_0004, 4, 5),
        (0x1800_1004, 4, 7),
        (0x1400_0014, 2, 2),
    ] {
        assert_eq!(cost(load(addr, W)), reads, "{addr:#x}");
        assert_eq!(cost(store(addr, W, 0)), writes, "{addr:#x}");
    }
    assert_eq!(cost(load(0, W)), 2);
    // Behind what the program fills the ROM is empty.
    assert_eq!(bench.read(0x3FFC), 0);
    // And in a program: the cycles from one label to the next, by the counter of the processor.
    let mut bench = Bench::new(
        "main: ldr r0, =0xd0000000; ldr r1, =0x40058000; ldr r2, =0x20000000; movs r3, #1
        a: ldr r4, [r0]; b1: ldr r4, [r1]; c: ldr r4, [r2]; d: str r3, [r1, #0xc]; e: str r3, [r0, #0x14]
        f: push {r3, r4}; g: nop; h: b h",
    );
    bench.until(0, "a");
    let mut last = bench.chip.processor(0).cycles();
    for (label, cycles) in [
        ("b1", 1),
        ("c", 4),
        ("d", 2),
        ("e", 5),
        ("f", 1),
        ("g", 3),
        ("h", 1),
    ] {
        let now = bench.until(0, label).chip.processor(0).cycles();
        assert_eq!(now - last, cycles, "to {label}");
        last = now;
    }
}

/// A program that goes straight on fetches a word for two instructions, and one that jumps fetches it again.
#[test]
fn a_word_is_fetched_once() {
    let mut bench = Bench::new(
        ".balign 4, 0\nmain: nop; nop; nop; nop; .word 0xbf00bf00, 0xbf00bf00\nend: b back
        .balign 4, 0\nback: nop; movs r0, #0\ndone: b done",
    );
    // Processor 1 is held, so that only one of them reads the ROM.
    bench.until(0, "start");
    bench.write(0x4001_0004, 0x1_0000);
    bench.until(0, "main");
    bench.write(0x4000_F000, 1 << 1);
    bench.write(0x4003_000C, 0x13);
    bench.write(0x4003_0008, 0);
    bench.until(0, "done");
    // Four words, the branch, and the word behind it.
    assert_eq!(bench.read(0x4003_0008), 4 + 1 + 1);
    // A program that jumps to where it is fetches that word each time.
    bench.write(0x4003_0008, 0);
    for _ in 0..10 {
        bench.step();
    }
    assert_eq!(bench.read(0x4003_0008), 10);
    let fetch = |addr| Request::FetchParcel { addr };
    let mut held = None;
    let (chip, outside) = (&mut bench.chip, &mut bench.outside);
    chip.load_image(0x2000_0000, &[1, 0, 2, 0])
        .expect("a memory");
    let mut bus = OnBus::new(&mut chip.rest, outside, 0, &mut held);
    for (addr, wanted) in [(0x2000_0000, 1), (0x2000_0002, 2), (0x2000_0000, 1)] {
        assert_eq!(bus.request(fetch(addr)), Ok(Response::FetchParcel(wanted)));
    }
    // What a program has written since is what it gets.
    let write = store(0x2000_0002, AccessWidth::H, 9);
    assert_eq!(bus.request(write), Ok(Response::StoreDone));
    assert_eq!(
        bus.request(fetch(0x2000_0002)),
        Ok(Response::FetchParcel(9))
    );
}
