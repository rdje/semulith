//! The four SPI masters in the chip: their pins, their buffers, and what the first two share with the two-wire masters.
use super::*;

/// The masters with their numbers. The fourth one can do more than the others.
const MASTERS: [(u64, u32); 4] = [
    (0x4000_3000, 3),
    (0x4000_4000, 4),
    (0x4002_3000, 35),
    (0x4002_F000, 47),
];
const FOURTH: u64 = 0x4002_F000;
/// Where the buffers are.
const OUT: u64 = 0x2000_0400;
const IN: u64 = 0x2000_0500;
/// Cycles from the start to the first bit.
const HEAD: u64 = 16;

impl Bench {
    /// A master is on, with SCK at pin 13, MOSI at 14 and MISO at 15, and has buffers of these sizes.
    fn spi(&mut self, base: u64, rate: u64, sizes: [u64; 2]) {
        for (offset, data) in [
            (0x508, 13),
            (0x50C, 14),
            (0x510, 15),
            (0x524, rate),
            (0x544, OUT),
            (0x548, sizes[0]),
            (0x534, IN),
            (0x538, sizes[1]),
            (0x500, 7),
        ] {
            self.store(base + offset, data).expect("the master");
        }
    }

    fn passes(&mut self, ticks: u64) {
        self.run_to(self.chip.ticks() + ticks);
    }
}

/// A sleeping program hears that four bytes have gone out and four have come in.
#[test]
fn every_master_talks_to_a_device() {
    for (base, number) in MASTERS {
        let mut bench = Bench::new(&format!(
            "main:
             ldr r0, =0x20000400; ldr r1, =0x64636261; str r1, [r0]
             ldr r2, ={base}; movs r1, #13; str.w r1, [r2, #0x508]; movs r1, #14; str.w r1, [r2, #0x50c]
             movs r1, #15; str.w r1, [r2, #0x510]; ldr r1, =0x10000000; str.w r1, [r2, #0x524]
             str.w r0, [r2, #0x544]; movs r1, #4; str.w r1, [r2, #0x548]; str.w r1, [r2, #0x538]
             ldr r1, =0x20000500; str.w r1, [r2, #0x534]; movs r1, #7; str.w r1, [r2, #0x500]
             movs r1, #0x40; str.w r1, [r2, #0x304]; ldr r3, =0xe000e100; ldr r1, ={}; str r1, [r3, #{}]
             movs r1, #1; str r1, [r2, #0x10]
             sleep: wfi; b sleep
             irq: b irq",
            1_u32 << (number % 32),
            number / 32 * 4,
        ));
        let other = SpiOther::new(&[0x33, 0x44, 0x55, 0x66]);
        bench.outside.spi = Some((other, [13, 14, 15]));
        bench.run_until("irq");
        assert_eq!(bench.word(IN), 0x6655_4433, "{number}");
        let (other, _) = bench.outside.spi.as_ref().unwrap();
        assert_eq!(other.heard(), b"abcd", "{number}");
        assert_eq!(bench.chip.notes(), Notes::default(), "{number}");
        // A bit has 16 cycles, and SCK rises in its middle.
        let clock = bench.outside.edges(13);
        let rises: Vec<_> = clock.iter().filter(|(_, level)| *level).collect();
        assert_eq!(rises.len(), 32, "{number}");
        assert!(
            rises.windows(2).all(|two| two[1].0 - two[0].0 == 16),
            "{number}"
        );
    }
}

/// The fourth one selects the device by itself, and says which bytes are commands. The pins can be in both ports.
#[test]
fn the_fourth_one_has_two_lines_more() {
    for (csn, dcx) in [(20, 41), (32, 21)] {
        for base in [FOURTH, 0x4002_3000] {
            let mut bench = Bench::new("main: b main");
            bench.spi(base, 0x8000_0000, [2, 0]);
            for (offset, data) in [(0x514, csn), (0x56C, dcx), (0x570, 1), (0x564, 8)] {
                bench.store(base + offset, data.into()).expect("the master");
            }
            bench.passes(10);
            let from = bench.chip.ticks();
            bench.store(base + 0x10, 1).expect("the task");
            bench.passes(100);
            let since = |pin| {
                let edges = bench.outside.edges(pin).into_iter();
                edges
                    .filter(|(at, _)| *at > from)
                    .map(|(at, level)| (at - from, level))
                    .collect::<Vec<_>>()
            };
            if base == FOURTH {
                // Two bytes of 16 cycles each. CSNDUR is two cycles.
                assert_eq!(since(csn), [(1, false), (HEAD + 32 + 2, true)]);
                assert_eq!(since(dcx), [(HEAD, false), (HEAD + 16, true)]);
            } else {
                assert_eq!((since(csn), since(dcx)), (Vec::new(), Vec::new()));
            }
            assert_eq!(since(13).len(), 32);
        }
    }
}

/// The pins of the chip change once in a cycle of 16 MHz. The two rates above 8 Mbps take as long as that one, and lose nothing.
#[test]
fn the_fast_rates_are_eight() {
    for rate in [0x8000_0000, 0x0A00_0000, 0x1400_0000] {
        let mut bench = Bench::new("main: b main");
        bench.spi(FOURTH, rate, [4, 4]);
        bench.store(OUT, 0x5A00_FF81).expect("the memory");
        let other = SpiOther::new(&[0x7E, 0x01, 0xA5, 0xC3]);
        bench.outside.spi = Some((other, [13, 14, 15]));
        let from = bench.chip.ticks();
        bench.store(FOURTH + 0x10, 1).expect("the task");
        while bench.load(FOURTH + 0x118) == Ok(0) {
            bench.step();
        }
        let took = bench.chip.ticks() - from;
        assert!((HEAD + 64..HEAD + 68).contains(&took), "{rate:#x}: {took}");
        assert_eq!(bench.word(IN), 0xC3A5_017E, "{rate:#x}");
        let (other, _) = bench.outside.spi.as_ref().unwrap();
        assert_eq!(other.heard(), [0x81, 0xFF, 0x00, 0x5A], "{rate:#x}");
    }
}

/// A pin is the master's while that is on, whatever goes on, and the register's when it is off.
#[test]
fn the_pins_belong_to_a_master_that_is_on() {
    for (base, _) in MASTERS {
        let mut bench = Bench::new("main: b main");
        let levels = |bench: &Bench| {
            let ours = bench.chip.levels();
            [13, 14, 15]
                .map(|pin| (ours.driven >> pin & 1 != 0).then_some(ours.high >> pin & 1 != 0))
        };
        // The registers say that all three are outputs, and high.
        bench.store(0x5000_0508, 7 << 13).expect("the port");
        bench.store(0x5000_0518, 7 << 13).expect("the port");
        bench.passes(4);
        assert_eq!(levels(&bench), [Some(true); 3]);
        bench.spi(base, 0x8000_0000, [1, 1]);
        bench.passes(4);
        assert_eq!(levels(&bench), [Some(false), Some(false), Some(true)]);
        bench.store(base + 0x500, 0).expect("the master");
        bench.passes(4);
        assert_eq!(levels(&bench), [Some(true); 3]);
    }
}

/// Two devices at one place have the same registers. What both have is read from the one that was on last.
#[test]
fn the_one_that_was_on_last_answers() {
    for (base, _) in &MASTERS[..2] {
        let mut bench = Bench::new("main: b main");
        bench.spi(*base, 0x8000_0000, [3, 2]);
        bench.store(base + 0x544, OUT + 1).expect("the master");
        bench.store(base + 0x550, 1).expect("the master");
        bench.store(base + 0x10, 1).expect("the task");
        bench.passes(100);
        let read = |bench: &mut Bench| {
            [0x500, 0x53C, 0x544, 0x54C]
                .map(|offset| bench.load(base + offset).expect("a register"))
        };
        // A list, so the next buffer is three bytes further. The two-wire master has not moved.
        assert_eq!(read(&mut bench), [7, 2, OUT + 4, 3]);
        bench.store(base + 0x500, 0).expect("the master");
        assert_eq!(read(&mut bench), [0, 2, OUT + 4, 3]);
        bench.store(base + 0x500, 6).expect("the other one");
        assert_eq!(read(&mut bench), [6, 0, OUT + 1, 0]);
        bench.store(base + 0x500, 0).expect("the other one");
        assert_eq!(read(&mut bench), [0, 0, OUT + 1, 0]);
        bench.store(base + 0x500, 7).expect("the master");
        assert_eq!(read(&mut bench), [7, 2, OUT + 4, 3]);
        // The events are those of both, and so are the registers that one of them has alone.
        assert_eq!(bench.load(base + 0x118), Ok(1));
        assert_eq!(bench.load(base + 0x510), Ok(15));
        bench.store(base + 0x588, 0x29).expect("the other one");
        assert_eq!(bench.load(base + 0x588), Ok(0x29));
        assert_eq!(bench.chip.notes(), Notes::default());
    }
}

/// The older kinds of both masters and the two that listen share the places too, and have no model. To turn one on is a fault, and counted.
#[test]
fn a_kind_without_a_model_is_missed() {
    let mut bench = Bench::new("main: b main");
    let mut count = 0;
    for (base, missing) in [
        (0x4000_3000, &[1, 2, 5, 9][..]),
        (0x4000_4000, &[1, 2, 5, 9]),
        (0x4002_3000, &[1, 2]),
        (0x4002_F000, &[]),
        (0x4002_8000, &[]),
    ] {
        for value in 0..16 {
            // The bits above the field do not count.
            let answer = bench.store(base + 0x500, value | 0x10);
            if missing.contains(&value) {
                refused(answer);
                count += 1;
                let last = if value == 9 { 8 } else { value - 1 };
                assert_eq!(
                    bench.load(base + 0x500),
                    Ok(if value == 2 { 0 } else { last }),
                    "nothing is written"
                );
            } else {
                assert_eq!(answer, Ok(()), "{base:#x} {value}");
            }
            assert_eq!(bench.chip.notes().unmodelled, count, "{base:#x} {value}");
        }
        // Other registers take the same numbers.
        bench.store(base + 0x524, 1).expect("the speed");
    }
}

/// The first two places are apart from each other, and from the serial ports.
#[test]
fn each_place_remembers_for_itself() {
    let mut bench = Bench::new("main: b main");
    let places = [0x4000_2000, 0x4000_3000, 0x4000_4000];
    // The numbers in ENABLE of the first and of the second device at each place.
    let numbers = [[8, 4], [6, 7], [6, 7]];
    let mut wanted = [false; 3];
    for step in 0..40_usize {
        let (place, which) = (step * 5 % 3, step / 3 % 2);
        bench
            .store(places[place] + 0x500, numbers[place][which])
            .expect("a device");
        wanted[place] = which == 1;
        assert_eq!(bench.chip.rest.is_second, wanted, "{step}");
        if step % 4 == 0 {
            bench.store(places[place] + 0x500, 0).expect("a device");
            assert_eq!(bench.chip.rest.is_second, wanted, "{step}");
        }
    }
}

/// A buffer in a section of the memory that is off sends zeros, and what comes in is lost. The memory has its pattern when it is on again.
#[test]
fn a_buffer_needs_its_memory() {
    for is_on in [true, false] {
        let mut bench = Bench::new("main: b main");
        bench.spi(MASTERS[2].0, 0x8000_0000, [4, 4]);
        bench.store(OUT, 0x1234_5678).expect("the memory");
        let other = SpiOther::new(&[1, 2, 3, 4]);
        bench.outside.spi = Some((other, [13, 14, 15]));
        if !is_on {
            bench.store(0x4000_0908, 1).expect("the power control");
        }
        bench.store(MASTERS[2].0 + 0x10, 1).expect("the task");
        bench.passes(100);
        bench.store(0x4000_0904, 1).expect("the power control");
        let (other, _) = bench.outside.spi.as_ref().unwrap();
        if is_on {
            assert_eq!(other.heard(), [0x78, 0x56, 0x34, 0x12]);
            assert_eq!(bench.word(IN), 0x0403_0201);
        } else {
            assert_eq!(other.heard(), [0; 4]);
            assert_eq!(bench.word(IN), !(IN as u32));
        }
    }
}

/// The interconnect starts a master, and hears of its end.
#[test]
fn an_event_starts_a_transaction() {
    let mut bench = Bench::new("main: b main");
    bench.spi(FOURTH, 0x8000_0000, [1, 0]);
    for (addr, data) in [
        (0x4001_F510, 0x4001_4100),
        (0x4001_F514, FOURTH + 0x10),
        (0x4001_F518, FOURTH + 0x118),
        (0x4001_F51C, 0x4001_4004),
        (0x4001_F504, 3),
    ] {
        bench.store(addr, data).expect("the interconnect");
    }
    bench.store(0x4001_4000, 1).expect("the generator");
    bench.passes(30);
    assert_eq!(bench.load(0x4001_4104), Ok(0), "the byte is on its way");
    bench.passes(10);
    assert_eq!(bench.load(0x4001_4104), Ok(1), "its end");
}
