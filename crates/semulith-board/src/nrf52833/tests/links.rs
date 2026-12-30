//! How the parts of the chip act on each other: interrupts and the processor, its sleep and its timer, the supply, the serial ports and
//! their four pins.
use super::places::{before_with, deeds};
use super::*;

/// A program that sleeps with every interrupt on. The handler keeps the number of the exception.
const LISTENS: &str = "main: ldr r0, =0xe000e100; movs r1, #0; mvns r1, r1; str r1, [r0]; str r1, [r0, #4]; again: wfi; b again
     irq: mrs r5, ipsr; done: b done";

/// The interrupt of every device reaches the processor at its own number, and ends the sleep at once.
#[test]
fn every_interrupt_reaches_the_processor() {
    for deed in deeds() {
        let mut bench = before_with(&deed, LISTENS);
        let name = format!("{} {:#x}", deed.number, deed.event);
        let base = deed.base();
        bench
            .store(base + 0x304, 1 << deed.bit)
            .expect("a register");
        let from = bench.chip.ticks();
        bench.store(base + deed.task, 1).expect("the task");
        let took = bench.run_until("done") - from;
        assert_eq!(bench.r(5), 16 + deed.number, "{name}");
        // The way into the handler, in cycles of 16 MHz: at most the end of a pause in the sleep, and some of the processor's.
        assert!(
            (deed.takes..=deed.takes + 12).contains(&took),
            "{name}: {took}"
        );
    }
}

/// A reset ends the sleep as well, and no time passes between it and the first instruction.
#[test]
fn a_reset_ends_the_sleep() {
    let mut bench = Bench::new("main: wfi; b main");
    for (offset, data) in [(0x504, 15), (0, 1)] {
        bench
            .store(0x4001_0000 + offset, data)
            .expect("the watchdog");
    }
    // Whatever part of a pause has gone by when it comes.
    for reload in 15..25 {
        let resets = bench.chip.notes().resets;
        while bench.chip.notes().resets == resets {
            bench.step();
        }
        let rest = &bench.chip.rest;
        assert_eq!(
            (rest.ahead, rest.lines, rest.beat, bench.chip.part),
            (0, 0, 0, 0)
        );
        assert_eq!(bench.chip.processor().pc(), bench.at("main"));
        for (offset, data) in [(0x504, reload), (0, 1)] {
            bench
                .store(0x4001_0000 + offset, data)
                .expect("the watchdog");
        }
    }
}

/// A processor that has just begun a handler does something.
#[test]
fn an_exception_is_no_rest() {
    let mut bench = Bench::new("main: svc #0");
    bench.run_until("stuck");
    assert!(!bench.chip.rests());
    bench.step();
    assert!(bench.chip.rests());
}

/// A serial port hears its own pin alone, and only from the moment that its program starts it.
#[test]
fn which_pin_a_port_hears() {
    for (base, on) in [(0x4000_2000, 8), (0x4002_8000, 8), (0x4000_2000, 4)] {
        for pin in [0, 13, 31, 32, 41] {
            let mut bench = Bench::new("main: b main");
            let heard = |bench: &Bench| {
                (0..64)
                    .filter(|pin| bench.chip.hears(*pin))
                    .collect::<Vec<u32>>()
            };
            for (offset, data) in [
                (0x514, u64::from(pin)),
                (0x500, on),
                (0x534, 0x2000_0100),
                (0x538, 1),
            ] {
                bench.store(base + offset, data).expect("the port");
            }
            assert_eq!(heard(&bench), [0; 0], "{base:#x} {pin}");
            bench.store(base, 1).expect("the task");
            bench.run_to(100);
            assert_eq!(heard(&bench), [pin], "{base:#x} {on} {pin}");
            bench.store(base + 0x500, 0).expect("the port");
            assert_eq!(heard(&bench), [0; 0], "{base:#x} {pin}");
        }
    }
}

/// The chip has the temperature that it is given.
#[test]
fn a_chip_becomes_warmer() {
    let mut bench = Bench::new("main: b main");
    for (quarters, wanted) in [(None, 100), (Some(-37), (-37_i32) as u32), (Some(301), 301)] {
        if let Some(quarters) = quarters {
            bench.chip.warm_to(quarters);
        }
        bench.store(0x4000_C000, 1).expect("the thermometer");
        for _ in 0..600 {
            bench.chip.rest.tick(&mut bench.outside);
        }
        assert_eq!(bench.load(0x4000_C508), Ok(wanted.into()));
        // A reset does not cool the chip.
        bench.chip.reset(Reset::Soft).expect("the contract");
        bench.store(0x4000_C000, 1).expect("the thermometer");
        for _ in 0..600 {
            bench.chip.rest.tick(&mut bench.outside);
        }
        assert_eq!(bench.load(0x4000_C508), Ok(wanted.into()));
    }
}

/// The supply falls: first a warning, which interrupts and locks the flash, and then a reset.
#[test]
fn the_supply_falls() {
    let mut bench = Bench::new("main: b main");
    let volts = |vdd: u32| Supply { vdd, vddh: None };
    // The comparator is on, at 2.8 V.
    for (offset, data) in [(0x304, 1 << 2), (0x510, 0b11111)] {
        bench.store(0x4000_0000 + offset, data).expect("the supply");
    }
    for _ in 0..200 {
        bench.chip.rest.tick(&mut bench.outside);
    }
    assert_eq!(bench.chip.rest.lines, 0);
    bench.chip.supply(volts(2500)).expect("the contract");
    assert_eq!(bench.chip.rest.lines, 1);
    assert_eq!(bench.load(0x4000_0108), Ok(1));
    assert_eq!(bench.chip.notes().resets, 0);
    assert!(!takes_a_word(&mut bench));
    bench.chip.supply(volts(3300)).expect("the contract");
    assert!(takes_a_word(&mut bench));
    bench.chip.supply(volts(2500)).expect("the contract");
    assert!(!takes_a_word(&mut bench));
    // A reset switches the comparator off, and nobody asks for the supply any more.
    bench.chip.reset(Reset::Soft).expect("the contract");
    assert!(takes_a_word(&mut bench));
    let resets = bench.chip.notes().resets;
    bench.chip.supply(volts(1000)).expect("the contract");
    assert_eq!(bench.chip.notes().resets, resets + 1);
    assert_eq!(bench.chip.rest.lines, 0);
}

/// Whether the flash takes a word now.
fn takes_a_word(bench: &mut Bench) -> bool {
    bench.store(0x4001_E504, 1).expect("the controller");
    let is_taken = bench.store(0x4_0000, 0xFFFF_FFFF).is_ok();
    assert_eq!(bench.chip.rest.flash.is_busy(), is_taken);
    while bench.chip.rest.flash.is_busy() {
        bench.chip.rest.tick(&mut bench.outside);
    }
    is_taken
}

/// The supply is watched only while the fast clock runs (§5.3.1.5). A chip that sleeps is warned when it wakes.
#[test]
fn a_sleeping_chip_is_warned_later() {
    let on = |base: u64, stores: &[(u64, u64)]| {
        stores
            .iter()
            .map(|(at, data)| (base + at, *data))
            .collect::<Vec<_>>()
    };
    let port = [(0x514, 40), (0x534, 0x2000_0100), (0x538, 1)];
    for (what, stores, watches) in [
        ("nobody", vec![], false),
        ("a slow counter", on(0x4000_B000, &[(0, 1)]), false),
        ("a timer", on(0x4000_9000, &[(0, 1)]), true),
        ("random numbers", on(0x4000_D000, &[(0, 1)]), true),
        ("the crystal", on(0x4000_0000, &[(0, 1)]), true),
        ("constant answers", on(0x4000_0000, &[(0x78, 1)]), true),
        (
            "a port",
            on(0x4002_8000, &[&port[..], &[(0x500, 8), (0, 1)]].concat()),
            true,
        ),
        (
            "the older port",
            on(0x4000_2000, &[&port[..], &[(0x500, 4), (0, 1)]].concat()),
            true,
        ),
    ] {
        let mut bench = Bench::new(LISTENS);
        bench.outside.plan = vec![(
            0,
            Levels {
                driven: 1 << 40,
                pulled: 0,
                high: 1 << 40,
            },
        )];
        bench.store(0x4000_0510, 0b11111).expect("the comparator");
        for (addr, data) in stores {
            bench.store(addr, data).expect("the device");
        }
        // The crystal needs its time.
        bench.run_to(6000);
        assert!(bench.chip.rest.power.is_asleep());
        bench
            .chip
            .supply(Supply {
                vdd: 2500,
                vddh: None,
            })
            .expect("the contract");
        assert_eq!(bench.load(0x4000_0108), Ok(watches.into()), "{what}");
        bench.store(0x4001_4304, 1).expect("the interrupt");
        bench.store(0x4001_4000, 1).expect("the task");
        bench.run_until("done");
        assert_eq!(bench.load(0x4000_0108), Ok(1), "{what}");
        assert!(!takes_a_word(&mut bench), "{what}");
    }
}

/// The supply of the USB socket comes and goes with an interrupt each time, and it ends the deepest sleep.
#[test]
fn the_socket_gets_its_supply() {
    let mut bench = Bench::new("main: b main");
    bench.store(0x4000_0304, 0b11 << 7).expect("the interrupts");
    for (is_there, event) in [(true, 0x4000_011C), (false, 0x4000_0120)] {
        assert_eq!(bench.chip.rest.lines, 0);
        bench.chip.usb_supply(is_there).expect("the contract");
        assert_eq!(bench.chip.rest.lines, 1, "{is_there}");
        bench.store(event, 0).expect("the event");
    }
    bench.store(0x4000_0500, 1).expect("the deepest sleep");
    assert!(bench.chip.is_off() && bench.chip.rests());
    assert_eq!(bench.chip.notes().resets, 0);
    bench.chip.usb_supply(true).expect("the contract");
    assert!(!bench.chip.is_off());
    assert_eq!(bench.chip.notes().resets, 1);
}

/// Every clock stands in the deepest sleep.
#[test]
fn no_clock_runs_in_the_deepest_sleep() {
    let mut bench = Bench::new("main: b main");
    bench.store(0x4000_0000, 1).expect("the crystal");
    bench.store(0x4000_0008, 1).expect("the slow clock");
    bench.run_to(20_000);
    let running =
        [0x4000_040C, 0x4000_0418].map(|addr| bench.load(addr).expect("a register") >> 16 & 1);
    assert_eq!(running, [1, 1]);
    bench.store(0x4000_0500, 1).expect("the deepest sleep");
    let running =
        [0x4000_040C, 0x4000_0418].map(|addr| bench.load(addr).expect("a register") >> 16 & 1);
    assert_eq!(running, [0, 0]);
}

/// The control of the supply notices when the processor goes to sleep and when it wakes (§5.3.5).
#[test]
fn the_supply_notices_the_sleep() {
    let mut bench = Bench::new(
        "main: ldr r0, =0xe000e100; movs r1, #1; lsls r1, r1, #8; str r1, [r0]; asleep: wfi; b asleep
         irq: b irq",
    );
    let events = |bench: &mut Bench| [0x4000_0114, 0x4000_0118].map(|addr| bench.load(addr));
    bench.run_until("asleep");
    assert_eq!(events(&mut bench), [Ok(0), Ok(0)]);
    bench.run_to(200);
    assert_eq!(events(&mut bench), [Ok(1), Ok(0)]);
    for (offset, data) in [(0x304, 1 << 16), (0x540, 50), (0x510, 0), (0, 1)] {
        bench.store(0x4000_8000 + offset, data).expect("the timer");
    }
    bench.run_until("irq");
    bench.step();
    assert_eq!(events(&mut bench), [Ok(1), Ok(1)]);
}

/// The processor's timer keeps a program from being over, but not one that sleeps: it stands then (§4.1).
#[test]
fn the_timer_of_the_processor() {
    for (wait, rests) in [("b done", false), ("wfi; b done", true)] {
        let mut bench = Bench::new(&format!(
            "main: ldr r0, =0xe000e010; ldr r1, =0xffffff; str r1, [r0, #4]; str r1, [r0, #8]; movs r1, #7; str r1, [r0]
             done: {wait}"
        ));
        bench.run_to(300);
        assert_eq!(bench.chip.rests(), rests, "{wait}");
    }
    let mut bench = Bench::new("main: b main");
    bench.run_to(300);
    assert!(bench.chip.rests());
}

/// It goes on while the flash is busy and the processor stands (§4.3): part of a page takes a little more than a millisecond.
#[test]
fn the_timer_goes_on_while_the_flash_is_busy() {
    let mut bench = Bench::new(
        "main: ldr r0, =0xe000e010; ldr r1, =0xffffff; str r1, [r0, #4]; str r1, [r0, #8]; movs r1, #5; str r1, [r0]
         ldr r2, =0x4001e500; movs r1, #2; str r1, [r2, #4]; movs r1, #1; str.w r1, [r2, #0x1c]; ldr r1, =0x40000; ldr r3, [r0, #8]
         str.w r1, [r2, #0x18]; dsb; nop; nop; ldr r4, [r0, #8]; done: b done",
    );
    bench.run_until("done");
    let took = bench.r(3) - bench.r(4);
    assert!((4 * 17_440..4 * 17_440 + 60).contains(&took), "{took}");
}

/// A processor that jumps to where it is but moves its stack does something.
#[test]
fn a_moving_stack_is_no_rest() {
    let mut bench = Bench::new(
        "main: ldr r0, =loop+1; movs r1, #40; fill: push {r0}; subs r1, #1; bne fill; nop; loop: pop {pc}",
    );
    bench.run_until("loop");
    for _ in 0..30 {
        bench.step();
        assert_eq!(bench.chip.processor().pc(), bench.at("loop"));
        assert!(!bench.chip.rests());
    }
}

/// A pin that is already at the level for which a program begins to wait is an event at once.
#[test]
fn a_pin_that_is_already_high() {
    let mut bench = Bench::new("main: b main");
    let high = Levels {
        driven: 1 << 5 | 1 << 40,
        pulled: 0,
        high: 1 << 5 | 1 << 40,
    };
    bench.outside.plan = vec![(0, high)];
    bench.run_to(100);
    bench.store(0x4000_6304, 1 << 31).expect("the interrupt");
    for place in [0x5000_0714, 0x5000_0A20] {
        assert_eq!(bench.chip.rest.lines, 0);
        bench.store(place, 0x0002_0000).expect("the pin");
        bench.chip.rest.tick(&mut bench.outside);
        assert_eq!(bench.chip.rest.lines, 1 << 6, "{place:#x}");
        bench.store(0x4000_617C, 0).expect("the event");
        bench.store(place, 2).expect("the pin");
        bench.chip.rest.tick(&mut bench.outside);
    }
}

/// With flow control a port sends only while CTS is low, and says at RTS whether it can take a character (§6.34.4).
#[test]
fn a_port_with_four_pins() {
    let (rts, txd, cts, rxd) = (2, 3, 4, 33);
    for (base, on) in [(0x4000_2000, 8), (0x4002_8000, 8), (0x4000_2000, 4)] {
        let name = format!("{base:#x} {on}");
        let mut bench = Bench::new("main: b main");
        let level = |cts: u64| Levels {
            driven: 1 << 4 | 1 << 33,
            pulled: 0,
            high: cts << 4 | 1 << 33,
        };
        bench.outside.plan = vec![(0, level(1)), (5000, level(0))];
        for (offset, data) in [
            (0x508, rts),
            (0x50C, txd),
            (0x510, cts),
            (0x514, rxd),
            (0x524, 0x01D7_E000),
            (0x56C, 1),
            (0x534, 0x2000_0100),
            (0x538, 4),
            (0x544, 0x2000_0200),
            (0x548, 1),
            (0x500, on),
        ] {
            bench.store(base + offset, data).expect("the port");
        }
        bench.store(0x2000_0200, 0x41).expect("the memory");
        bench.run_to(100);
        assert_eq!(
            bench.outside.edges(2).last().map(|edge| edge.1),
            Some(true),
            "{name}: RTS"
        );
        bench.store(base, 1).expect("the receiver");
        bench.run_to(200);
        let edges = bench.outside.edges(2);
        assert_eq!(edges.last().map(|edge| edge.1), Some(false), "{name}: RTS");
        assert!(
            (100..=120).contains(&edges[edges.len() - 1].0),
            "{name}: {edges:?}"
        );
        bench.store(base + 8, 1).expect("the sender");
        if on == 4 {
            bench.store(base + 0x51C, 0x41).expect("the character");
        }
        bench.run_to(8000);
        assert_eq!(bench.outside.heard(3, 138), "A", "{name}");
        let first = bench
            .outside
            .edges(3)
            .into_iter()
            .find(|(_, level)| !level)
            .expect("a beginning");
        assert!((5000..5020).contains(&first.0), "{name}: {first:?}");
    }
}

/// The slow clock stands again when the last one that needed it stops.
#[test]
fn nobody_needs_the_slow_clock_any_more() {
    let mut bench = Bench::new("main: wfi; b main");
    let edges = |bench: &mut Bench, task: Option<u64>| {
        if let Some(task) = task {
            bench.store(0x4000_B000 + task, 1).expect("the counter");
        }
        // The task waits for the clock, and the oscillator for its start.
        for _ in 0..20_000 {
            bench.chip.rest.tick(&mut bench.outside);
        }
        // From here on the chip itself does not see the edges.
        (0..5000)
            .filter(|_| bench.chip.rest.clock.tick().is_some())
            .count()
    };
    assert_eq!(edges(&mut bench, None), 0);
    assert!((20..22).contains(&edges(&mut bench, Some(0))));
    assert_eq!(edges(&mut bench, Some(4)), 0);
}

/// What a port does with its pins is there in the same cycle.
#[test]
fn a_port_moves_its_pins_at_once() {
    for (base, on, which) in [
        (0x4000_2000, 8, 0),
        (0x4002_8000, 8, 1),
        (0x4000_2000, 4, 2),
    ] {
        let mut bench = Bench::new("main: b main");
        for (offset, data) in [
            (0x50C, 3),
            (0x524, 0x01D7_E000),
            (0x544, 0x2000_0200),
            (0x548, 1),
            (0x500, on),
            (8, 1),
        ] {
            bench.store(base + offset, data).expect("the port");
        }
        bench.store(0x2000_0200, 0x55).expect("the memory");
        if on == 4 {
            bench.store(base + 0x51C, 0x55).expect("the character");
        }
        let mut changes = 0;
        let mut last = true;
        for _ in 0..2000 {
            bench.chip.rest.tick(&mut bench.outside);
            let rest = &bench.chip.rest;
            let outputs = if which == 2 {
                rest.older.outputs()
            } else {
                rest.serials[which].outputs()
            };
            let level = outputs
                .iter()
                .flatten()
                .find(|(pin, _)| *pin == 3)
                .expect("its pin")
                .1;
            assert_eq!(
                bench.chip.levels().high >> 3 & 1 != 0,
                level,
                "{base:#x} {on}"
            );
            changes += u32::from(level != last);
            last = level;
        }
        assert_eq!(changes, 10, "a beginning, eight bits and an end");
    }
}

/// The older port has room for six characters. A read brings the next one at once, with its event.
#[test]
fn the_older_port_keeps_six_characters() {
    let mut bench = Bench::new("main: b main");
    bench.outside.wires = vec![(3, 5)];
    for (base, stores) in [
        (
            0x4002_8000,
            vec![
                (0x50C, 3),
                (0x524, 0x01D7_E000),
                (0x544, 0x2000_0200),
                (0x548, 6),
                (0x500, 8),
            ],
        ),
        (
            0x4000_2000,
            vec![
                (0x514, 5),
                (0x524, 0x01D7_E000),
                (0x304, 1 << 2),
                (0x500, 4),
                (0, 1),
            ],
        ),
    ] {
        for (offset, data) in stores {
            bench.store(base + offset, data).expect("the port");
        }
    }
    for (at, word) in [(0, 0x4443_4241), (4, 0x4645)] {
        bench.store(0x2000_0200 + at, word).expect("the memory");
    }
    bench.run_to(100);
    bench.store(0x4002_8008, 1).expect("the sender");
    bench.run_to(100 + 7 * 1400);
    let mut heard = String::new();
    while bench.load(0x4000_2108) == Ok(1) {
        assert_eq!(bench.chip.rest.lines, 1 << 2);
        bench.store(0x4000_2108, 0).expect("the event");
        assert_eq!(bench.chip.rest.lines, 0);
        heard.push(bench.load(0x4000_2518).expect("a character") as u8 as char);
        // No cycle has passed.
        assert_eq!(
            bench.chip.rest.lines >> 2 & 1,
            bench.load(0x4000_2108).expect("the event")
        );
    }
    assert_eq!(heard, "ABCDEF");
}

/// What a program writes too early is lost, and the chip counts it over a reset.
#[test]
fn the_older_port_loses_characters() {
    let mut bench = Bench::new("main: b main");
    for (offset, data) in [
        (0x50C, 3),
        (0x500, 4),
        (8, 1),
        (0x51C, 1),
        (0x51C, 2),
        (0x51C, 3),
        (0x51C, 4),
    ] {
        bench.store(0x4000_2000 + offset, data).expect("the port");
    }
    let lost = bench.chip.notes().lost;
    assert!(lost > 0);
    for _ in 0..2 {
        bench.chip.reset(Reset::Soft).expect("the contract");
        assert_eq!(bench.chip.notes().lost, lost);
    }
}

/// A store that waited for the flash has the flash go on meanwhile, and the time is not counted twice: three words take three times as long.
#[test]
fn three_words_take_three_times_as_long() {
    let mut bench = Bench::new("main: b main");
    bench.store(0x4001_E504, 1).expect("the controller");
    for n in 0..3 {
        bench.store(0x4_0000 + 4 * n, 0).expect("the flash");
    }
    let mut ticks = 0;
    while bench.load(0x4001_E400) == Ok(0) {
        bench.chip.rest.tick(&mut bench.outside);
        ticks += 1;
    }
    assert_eq!(ticks, 3 * 680);
}

/// The last word of the flash is one like the others.
#[test]
fn a_program_at_the_end_of_the_flash() {
    let time = |at: u32| {
        let mut bench = Bench::new(&format!(
            "main: ldr r0, ={at:#x}+1; b.w from; .balign 16; from: blx r0; to: b to"
        ));
        let code = bench.chip.flash_mut().code_mut();
        // `nop; bx lr`
        code[at as usize..][..4].copy_from_slice(&[0x00, 0xBF, 0x70, 0x47]);
        bench.run_until("from");
        let from = bench.chip.processor().cycles();
        bench.run_until("to");
        bench.chip.processor().cycles() - from
    };
    assert_eq!(time(0x7_FFFC), time(0x6_FFFC));
}
