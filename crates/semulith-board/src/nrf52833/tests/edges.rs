//! Where the memories, their sections and the pins begin and end, and how long an access takes.
use super::super::bus::{section, Memory};
use super::super::pins::PINS;
use super::*;
use crate::nrf52_dma::Ram as _;

impl Bench {
    fn byte(&mut self, addr: u64) -> Result<Response, BoundaryError> {
        let width = AccessWidth::B;
        self.ask(Request::Load { width, addr })
    }
}

/// The first and the last byte of every place on the map (§4.2.3), and the byte behind it.
#[test]
fn where_each_place_begins_and_ends() {
    for (first, last, is_end) in [
        (0, 0x7_FFFF, true),
        (0x80_0000, 0x81_FFFF, true),
        (0x1000_1000, 0x1000_1307, false),
        (0x2000_0000, 0x2001_FFFF, true),
        (0x5000_0000, 0x5000_0FFF, true),
    ] {
        let mut bench = Bench::new("main: b main");
        for addr in [first, last] {
            assert!(
                bench.byte(addr).is_ok() || first == 0x5000_0000,
                "{addr:#x}"
            );
        }
        assert_eq!(bench.chip.notes().unmapped, 0, "{first:#x}");
        if is_end {
            refused(bench.byte(last + 1));
            assert_eq!(bench.chip.notes().unmapped, 1, "{last:#x}");
        }
    }
    // The registers of the factory answer words only.
    let mut bench = Bench::new("main: b main");
    for addr in [0x1000_0000, 0x1000_0FFC] {
        assert!(bench.load(addr).is_ok(), "{addr:#x}");
    }
    assert_eq!(bench.chip.notes().unmapped, 0);
    refused(bench.load(0x0FFF_FFFC));
    assert_eq!(bench.chip.notes().unmapped, 1);
    refused(bench.load(0x1000_0FFD));
    assert_eq!(bench.chip.notes().unmapped, 2);
    // Behind the settings of the user is room without a register, up to the end of their page.
    let mut bench = Bench::with("main: b main", &[(0x304, 0x1234_5678)]);
    assert_eq!(bench.load(0x1000_1304), Ok(0x1234_5678));
    assert_eq!(bench.chip.notes().strays, 0);
    for count in 1..3 {
        assert_eq!(bench.load(0x1000_1308), Ok(0));
        assert_eq!(bench.chip.notes().strays, count);
    }
    assert_eq!(bench.load(0x1000_1FFC), Ok(0));
    refused(bench.byte(0x1000_2000));
    // The last device has the number 47, and there is no place behind it.
    assert_eq!(bench.load(0x4002_FFFC), Ok(0));
    assert_eq!(
        (bench.chip.notes().unmodelled, bench.chip.notes().unmapped),
        (0, 1)
    );
    refused(bench.byte(0x4003_0000));
    assert_eq!(
        (bench.chip.notes().unmodelled, bench.chip.notes().unmapped),
        (0, 2)
    );
}

/// The two ports of pins share a page. The second one begins with its register for the levels.
#[test]
fn the_second_port_begins_behind_the_first() {
    let mut bench = Bench::new("main: b main");
    bench.store(0x5000_0504, 0x55).expect("the pins");
    bench.store(0x5000_0804, 0xAA).expect("the pins");
    bench
        .store(0x5000_077C, 1)
        .expect("the last pin of the first port");
    assert_eq!(bench.load(0x5000_0504), Ok(0x55));
    assert_eq!(bench.load(0x5000_0804), Ok(0xAA));
    assert_eq!(bench.load(0x5000_077C), Ok(1));
    assert_eq!(bench.chip.notes().strays, 0);
    for (addr, strays) in [(0x5000_0500, 1), (0x5000_0800, 2), (0x5000_0500, 3)] {
        assert_eq!(bench.load(addr), Ok(0));
        assert_eq!(bench.chip.notes().strays, strays);
    }
}

/// The memory has nine parts of two sections each: 4 KiB in the first eight, and 32 KiB in the last one (§4.2.1). A section that is off is
/// off from its first byte to its last, for the processor and for the devices, and no other one is.
#[test]
fn every_section_of_the_memory() {
    let bounds = |n: u64| {
        if n < 16 {
            (n * 0x1000, 0x1000)
        } else {
            (0x1_0000 + (n - 16) * 0x8000, 0x8000)
        }
    };
    let edges: Vec<(u64, u64)> = (0..18)
        .flat_map(|n| {
            let (at, size) = bounds(n);
            [(n, 0x2000_0000 + at), (n, 0x2000_0000 + at + size - 1)]
        })
        .collect();
    for n in 0..18 {
        let mut bench = Bench::new("main: b main");
        let (at, size) = bounds(n);
        assert_eq!(
            section(n as usize / 2, n as u32 % 2),
            (at as usize, size as usize)
        );
        for (_, addr) in &edges {
            let store = Request::Store {
                width: AccessWidth::B,
                addr: *addr,
                data: 0x5A,
            };
            assert!(bench.ask(store).is_ok());
        }
        // `POWERCLR` of the part.
        bench
            .store(0x4000_0908 + 0x10 * (n / 2), 1 << (n % 2))
            .expect("the supply");
        let mut memory = Memory {
            ram: &mut bench.chip.rest.ram,
            lost: bench.chip.rest.lost,
        };
        for (owner, addr) in &edges {
            let has = (*owner != n).then_some(0x5A);
            assert_eq!(memory.get(*addr as u32), has, "{n} {addr:#x}");
            assert_eq!(memory.put(*addr as u32, 0x5A).is_some(), *owner != n);
        }
        assert_eq!(memory.get(0x2002_0000), None);
        assert_eq!(memory.get(0x1FFF_FFFF), None);
        for (count, (owner, addr)) in (0..).zip(&edges) {
            let has = u64::from(*owner != n) * 0x5A;
            assert_eq!(bench.byte(*addr), Ok(Response::Load(has)), "{count}");
        }
        assert_eq!(bench.chip.notes().powered_down, 2);
    }
}

/// How long an instruction is that loads a word or stores one: a program does nothing else ten times.
#[test]
fn how_long_an_access_takes() {
    let time = |addr: u64, what: &str| {
        let ten = format!("{what} r1, [r0]; ").repeat(10);
        let mut bench = Bench::new(&format!(
            "main: ldr r0, ={addr:#x}; b.w from; .balign 16; from: {ten} to: b to"
        ));
        bench.run_until("from");
        let from = bench.chip.processor().cycles();
        bench.run_until("to");
        bench.chip.processor().cycles() - from
    };
    // The timer of the processor is its own affair, and answers at once.
    let own = time(0xE000_E014, "ldr");
    for (addr, waits) in [
        (0x2000_0000, 0),
        (0x0080_0000, 0),
        (0x5000_0510, 0),
        (0x100, 20),
        (0x1000_0060, 20),
        (0x1000_1080, 20),
        (0x4000_8540, 20),
        (0x4000_2500, 20),
    ] {
        assert_eq!(time(addr, "ldr"), own + waits, "{addr:#x}");
    }
    let own = time(0xE000_E014, "str");
    for addr in [0x2000_0000, 0x5000_0510, 0x4000_8540] {
        assert_eq!(time(addr, "str"), own, "{addr:#x}");
    }
}

/// Each jump goes to the first half of a word that the processor does not have yet, or that it has.
#[test]
fn a_jump_waits_for_its_word() {
    let time = |cache: u32, body: &str| {
        let mut bench = Bench::new(&format!(
            "main: ldr r0, =0x4001e540; movs r1, #{cache}; str r1, [r0]; b.w from; .balign 16; {body}; .balign 16; to: b to"
        ));
        bench.run_until("from");
        let from = bench.chip.processor().cycles();
        bench.run_until("to");
        bench.chip.processor().cycles() - from
    };
    let far = "from: b one; nop; two: b to; nop; one: b two";
    let near = "from: b one; one: b two; two: b three; three: b to";
    let (far, near) = (
        [0, 1].map(|cache| time(cache, far)),
        [0, 1].map(|cache| time(cache, near)),
    );
    // Three jumps against four, and three words against two. All of them are in one line of the cache.
    let jump = (near[1] - 3) / 4;
    assert_eq!(near, [4 * jump + 2 * 2, 4 * jump + 3]);
    assert_eq!(far, [3 * jump + 3 * 2, 3 * jump + 3]);
}

/// The last halfword of the flash is one, and what a list keeps from being read is no program.
#[test]
fn the_last_halfword_of_a_program() {
    let mut bench = Bench::new("main: b main");
    bench.chip.flash_mut().code_mut()[0x7_FFFE..].copy_from_slice(&[0x34, 0x12]);
    assert_eq!(
        bench.ask(Request::FetchParcel { addr: 0x7_FFFE }),
        Ok(Response::FetchParcel(0x1234))
    );
    for (offset, data) in [(0x800, 0x7_F000), (0x804, 0x1000), (0x808, 4)] {
        bench.store(0x4001_E000 + offset, data).expect("the lists");
    }
    bench.run_to(10);
    refused(bench.ask(Request::FetchParcel { addr: 0x7_FFFE }));
    assert!(bench.ask(Request::FetchParcel { addr: 0x7_EFFE }).is_ok());
    // 0 in the register that erases everything does nothing, so no list stands against it.
    bench.store(0x4001_E808, 2).expect("the lists are locked");
    let mut bench = Bench::new("main: b main");
    for (offset, data) in [(0x800, 0x7_F000), (0x804, 0x1000), (0x808, 2)] {
        bench.store(0x4001_E000 + offset, data).expect("the lists");
    }
    bench.run_to(10);
    assert_eq!(bench.store(0x4001_E50C, 0), Ok(()));
    refused(bench.store(0x4001_E50C, 1));
}

/// Only two values of its lowest byte open the port for a debugger (§4.8). While it is closed, the user's settings cannot be erased.
#[test]
fn the_settings_can_be_protected() {
    for (guard, is_open) in [
        (0xFFFF_FFFF, true),
        (0xFFFF_FF5A, true),
        (0xFFFF_FF00, false),
        (0xFF, true),
        (0x5A00, false),
        (0xFFFF_FF5B, false),
    ] {
        let mut bench = Bench::with("main: b main", &[(0x208, guard)]);
        bench.store(0x4001_E504, 2).expect("the controller");
        bench.store(0x4001_E514, 1).expect("the controller");
        assert_eq!(bench.chip.rest.flash.is_busy(), is_open, "{guard:#x}");
    }
}

/// The pin that resets the chip: both settings name it, with 0 in their highest bit (§4.5.1.4).
#[test]
fn which_pin_resets_the_chip() {
    for (first, second, pin) in [
        (21, 21, Some(21)),
        (0x4000_0015, 0x4000_0015, Some(21)),
        (0, 0, Some(0)),
        (41, 41, Some(41)),
        (42, 42, None),
        (63, 63, None),
        (0x8000_0015, 0x8000_0015, None),
        (0x115, 0x15, None),
        (0x1_0015, 0x15, None),
        (0x100_0015, 0x15, None),
        (0xFFFF_FFFF, 0xFFFF_FFFF, None),
    ] {
        let mut bench = Bench::with("main: b main", &[(0x200, first), (0x204, second)]);
        bench.run_to(10);
        assert!(!bench.chip.rest.wiring.is_held(), "{first:#x}");
        let pulled = bench.chip.levels().pulled;
        assert_eq!(pulled, pin.map_or(0, |pin| 1 << pin), "{first:#x}");
        // Every pin goes down, one after the other.
        for down in 0..PINS {
            bench.outside.plan = vec![(
                0,
                Levels {
                    driven: 1 << down,
                    ..Levels::default()
                },
            )];
            bench.chip.rest.tick(&mut bench.outside);
            assert_eq!(
                bench.chip.rest.wiring.is_held(),
                pin == Some(down),
                "{first:#x} {down}"
            );
        }
    }
    // A program that makes an output of it and drives it down does not reset the chip.
    let mut bench = Bench::with("main: b main", &[(0x200, 21), (0x204, 21)]);
    bench.store(0x5000_0754, 1).expect("the pins");
    bench.run_to(10);
    let ours = bench.chip.levels();
    assert_eq!((ours.driven, ours.pulled, ours.high), (0, 1 << 21, 1 << 21));
    assert_eq!(bench.chip.notes().resets, 0);
}

/// Each of the 42 pins is one of its port, whoever makes its level.
#[test]
fn every_pin_can_be_driven() {
    let mut bench = Bench::with("main: b main", &[(0x20C, 0xFFFF_FFFE)]);
    for pin in 0..PINS {
        let base = 0x5000_0000 + if pin < 32 { 0 } else { 0x300 };
        let bit = 1 << (pin % 32);
        for (offset, wanted) in [
            (0x518, (1, 0)),
            (0x508, (1, 1)),
            (0x50C, (1, 0)),
            (0x51C, (0, 0)),
        ] {
            bench.store(base + offset, bit).expect("the pins");
            bench.chip.rest.tick(&mut bench.outside);
            let ours = bench.chip.levels();
            assert_eq!(
                (ours.driven, ours.high),
                (wanted.0 << pin, wanted.1 << pin),
                "{pin}"
            );
        }
        // The same by a channel of the events of pins, which begins with 1 and then changes.
        let (port, number) = (u64::from(pin / 32), u64::from(pin % 32));
        let task = 0x0013_0003 | port << 13 | number << 8;
        bench.store(0x4000_6510, task).expect("the events of pins");
        bench.chip.rest.tick(&mut bench.outside);
        let ours = bench.chip.levels();
        assert_eq!((ours.driven, ours.high), (1 << pin, 1 << pin), "{pin}");
        bench.store(0x4000_6000, 1).expect("the task");
        bench.chip.rest.tick(&mut bench.outside);
        assert_eq!(
            (bench.chip.levels().driven, bench.chip.levels().high),
            (1 << pin, 0),
            "{pin}"
        );
        bench.store(0x4000_6510, 0).expect("the events of pins");
        bench.chip.rest.tick(&mut bench.outside);
        assert_eq!(bench.chip.levels().driven, 0, "{pin}");
    }
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// A reset gives back every pin. Nothing else has to be written for that.
#[test]
fn a_reset_lets_the_pins_go() {
    let mut bench = Bench::new("main: b main");
    bench.store(0x5000_0518, 1 << 3).expect("the pins");
    bench.run_to(10);
    assert_eq!(bench.chip.levels().driven, 1 << 3);
    bench.chip.reset(Reset::Soft).expect("the contract");
    bench.run_to(20);
    assert_eq!(bench.chip.levels(), Levels::default());
}

/// An edge is an event in the cycle in which it comes, at both ports, and only the one that the program waits for.
#[test]
fn an_edge_is_an_event_at_once() {
    for pin in [0_u32, 13, 32, 41] {
        let mut bench = Bench::new("main: b main");
        let place = 0x700 + 4 * u64::from(pin % 32) + if pin < 32 { 0 } else { 0x300 };
        bench.store(0x5000_0000 + place, 0).expect("the pins");
        // An event when it goes up.
        let config = 0x0001_0001 | u64::from(pin % 32) << 8 | u64::from(pin / 32) << 13;
        bench
            .store(0x4000_6510, config)
            .expect("the events of pins");
        bench.store(0x4000_6304, 1).expect("the interrupt");
        let high = Levels {
            driven: 1 << pin,
            pulled: 0,
            high: 1 << pin,
        };
        // What is said of a pin that nobody drives or pulls does not count.
        let nothing = Levels {
            driven: 0,
            pulled: 0,
            high: u64::MAX,
        };
        bench.outside.plan = vec![(10, nothing), (20, high), (30, nothing), (40, high)];
        let mut came = Vec::new();
        while bench.outside.time < 50 {
            bench.chip.rest.tick(&mut bench.outside);
            if bench.chip.rest.lines != 0 {
                assert_eq!(bench.chip.rest.lines, 1 << 6);
                came.push(bench.outside.time);
                bench.store(0x4000_6100, 0).expect("the event");
                assert_eq!(bench.chip.rest.lines, 0);
            }
        }
        assert_eq!(came, [20, 40], "{pin}");
    }
}
