//! The serial port against its dossier's expected steps, against its table of registers, and against lines that are
//! drawn here bit by bit.
//!
//! The values of the expectation files were derived from the data sheet by hand. Only the stimulus, prose there, is
//! written here.
use super::*;
use crate::atmega328p_bus::tests::every_place;
use crate::atmega328p_bus::ALL;
use crate::expectations::{pins, steps};

const LETTER: &str =
    include_str!("../../../../profiles/atmega328p-usart-lab-v0/expectations/letter.expected.sexp");
const UNREAD: &str =
    include_str!("../../../../profiles/atmega328p-usart-lab-v0/expectations/unread.expected.sexp");
const ERRORS: &str =
    include_str!("../../../../profiles/atmega328p-usart-lab-v0/expectations/errors.expected.sexp");
const ADDRESS: &str =
    include_str!("../../../../profiles/atmega328p-usart-lab-v0/expectations/address.expected.sexp");
const SPI: &str =
    include_str!("../../../../profiles/atmega328p-usart-lab-v0/expectations/spi.expected.sexp");
const REGISTERS: &str = include_str!("../../../../profiles/atmega328p-usart-lab-v0/registers.sexp");

/// Pins at rest.
const REST: Inputs = Inputs {
    receive: true,
    clock: false,
    gives_clock: true,
};

/// A store and its cycle.
fn store(port: &mut Usart, at: u16, data: u8) {
    port.write(at, data, ALL).unwrap();
    port.cycle(REST);
}

fn cycles(port: &mut Usart, count: u32) {
    (0..count).for_each(|_| port.cycle(REST));
}

/// RXD has these levels, sixteen cycles each.
fn hear(port: &mut Usart, levels: &[bool]) {
    for receive in levels {
        (0..16).for_each(|_| {
            port.cycle(Inputs {
                receive: *receive,
                ..REST
            })
        });
    }
}

/// The start bit and the data of a character of `size` bits, and then `rest`.
fn drawn(data: u16, size: u32, rest: &[bool]) -> Vec<bool> {
    let bits = (0..size).map(|bit| data >> bit & 1 != 0);
    std::iter::once(false)
        .chain(bits)
        .chain(rest.iter().copied())
        .collect()
}

/// Replay `file` after these stores. Each step does its own thing, and then everything that it names is looked at, in
/// its order.
fn hold(file: &str, stores: &[(u16, u8)], stimulus: &[&dyn Fn(&mut Usart)]) {
    let mut port = Usart::new();
    stores
        .iter()
        .for_each(|(at, data)| store(&mut port, *at, *data));
    cycles(&mut port, 16);
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, act)) in steps.iter().zip(stimulus).enumerate() {
        act(&mut port);
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match *name {
                "ucsr0a" => port.read(UCSR0A).unwrap(),
                "ucsr0b" => port.read(UCSR0B).unwrap(),
                "udr0" => port.read(UDR0).unwrap(),
                "txd" => port.pins().transmit.unwrap().into(),
                "xck" => port.pins().clock.unwrap().into(),
                _ => panic!("{name}"),
            };
            let (mask, bits) = pins(value);
            assert_eq!(
                u32::from(found) & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

/// Write a character, and wait until TXD goes low.
fn begin(port: &mut Usart, data: u8) {
    store(port, UDR0, data);
    while port.pins().transmit.unwrap() {
        cycles(port, 1);
    }
}

#[test]
fn a_letter_leaves() {
    const BIT: u32 = 1664;
    let wait = |half_bits: u32| move |port: &mut Usart| cycles(port, half_bits * BIT / 2);
    hold(
        LETTER,
        &[(UBRR0L, 0x67), (UCSR0B, 0x08)],
        &[
            &|port| {
                begin(port, 0x48);
                cycles(port, BIT / 2);
            },
            &wait(6),
            &wait(2),
            &wait(6),
            &wait(2),
            &wait(2),
            &wait(1),
        ],
    );
}

#[test]
fn four_characters_that_nobody_reads() {
    let comes = |port: &mut Usart, data| hear(port, &drawn(data, 8, &[true]));
    let nothing = |_: &mut Usart| {};
    hold(
        UNREAD,
        &[(UCSR0B, 0x10)],
        &[
            &|port| comes(port, 0x53),
            &|port| {
                comes(port, 0x50);
                comes(port, 0x49);
            },
            &|port| comes(port, 0x21),
            &nothing,
            &nothing,
            &nothing,
        ],
    );
}

#[test]
fn a_noisy_line() {
    let comes = |data, parity, stop| {
        move |port: &mut Usart| {
            hear(port, &[true]);
            hear(port, &drawn(data, 8, &[parity, stop]));
        }
    };
    hold(
        ERRORS,
        &[(UCSR0C, 0x26), (UCSR0B, 0x10)],
        &[
            &comes(0x41, false, true),
            &comes(0x41, true, true),
            &comes(0x43, true, false),
            &comes(0x43, false, false),
            &comes(0x43, true, true),
        ],
    );
}

#[test]
fn one_of_several_chips() {
    let comes = |port: &mut Usart, data| hear(port, &drawn(data, 9, &[true]));
    hold(
        ADDRESS,
        &[(UCSR0A, 0x01), (UCSR0B, 0x14)],
        &[
            &|port| comes(port, 0x010),
            &|port| comes(port, 0x102),
            &|port| {
                store(port, UCSR0A, 0);
                comes(port, 0x010);
            },
        ],
    );
}

#[test]
fn a_byte_in_each_direction() {
    // How many falling edges the slave has seen.
    let falls = std::cell::Cell::new(0);
    let turn = |port: &mut Usart, count: u32| {
        for _ in 0..count {
            let was_high = port.pins().clock.unwrap();
            port.cycle(Inputs {
                receive: 0x35 << falls.get() & 0x80 != 0,
                ..REST
            });
            falls.set(falls.get() + u32::from(was_high && !port.pins().clock.unwrap()));
        }
    };
    hold(
        SPI,
        &[(UCSR0C, 0xC0), (UCSR0B, 0x18), (UBRR0L, 1)],
        &[
            &|_| {},
            &|port| {
                store(port, UDR0, 0x5E);
                while port.pins().transmit.unwrap() {
                    turn(port, 1);
                }
            },
            &|port| turn(port, 2),
            &|port| turn(port, 2),
            &|port| turn(port, 26),
            &|port| turn(port, 2),
        ],
    );
}

/// Numbers that look random, and are the same in each run.
struct Random(u32);

impl Random {
    fn below(&mut self, end: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 4) % end
    }

    fn is(&mut self) -> bool {
        self.below(2) != 0
    }
}

/// A format, as the registers have it and as the line shows it.
struct Drawing {
    control: u8,
    format: u8,
    size: u32,
    parity: u32,
    stops: usize,
}

impl Drawing {
    /// Sizes from 5 to 9, parity 0 (none), 1 (even) and 2 (odd), and one or two stop bits.
    fn new(size: u32, parity: u32, stops: usize) -> Self {
        let code = [0, 2, 4, 6, 6][size as usize - 5];
        Self {
            control: if size == 9 { 1 << 2 } else { 0 },
            format: code | [0, 0x20, 0x30][parity as usize] | if stops == 2 { 8 } else { 0 },
            size,
            parity,
            stops,
        }
    }

    fn any(random: &mut Random) -> Self {
        Self::new(
            5 + random.below(5),
            random.below(3),
            1 + random.below(2) as usize,
        )
    }

    fn levels(&self, data: u16) -> Vec<bool> {
        let mut levels = drawn(data, self.size, &[]);
        let ones = levels.iter().filter(|level| **level).count();
        match self.parity {
            0 => {}
            1 => levels.push(ones % 2 == 1),
            _ => levels.push(ones % 2 == 0),
        }
        levels.extend(vec![true; self.stops]);
        levels
    }
}

/// Random characters in every format leave as they are drawn, without a gap, at every rate.
#[test]
fn every_format_on_the_line() {
    let mut random = Random(0x2468_ACE1);
    for _ in 0..400 {
        let drawing = Drawing::any(&mut random);
        let (divisor, is_double) = (random.below(5), random.is());
        let every = if is_double { 8 } else { 16 } * (divisor + 1);
        let mut port = Usart::new();
        store(&mut port, UCSR0A, if is_double { 2 } else { 0 });
        store(&mut port, UBRR0L, divisor as u8);
        store(&mut port, UCSR0C, drawing.format);
        cycles(&mut port, random.below(100));
        let characters: Vec<u16> = (0..1 + random.below(4))
            .map(|_| random.below(512) as u16)
            .collect();
        let line: Vec<bool> = characters
            .iter()
            .flat_map(|data| drawing.levels(*data))
            .collect();
        // The ninth bit is written first, and the others a cycle later.
        let ninth = |data: u16| 1 << 3 | drawing.control | (data >> 8) as u8;
        store(&mut port, UCSR0B, ninth(characters[0]));
        store(&mut port, UDR0, characters[0] as u8);
        while port.pins().transmit.unwrap() {
            cycles(&mut port, 1);
        }
        // Each other character is written somewhere in the frame before it.
        let frame = drawing.levels(0).len() as u32 * every;
        let moment = random.below(frame - 2);
        for cycle in 0..line.len() as u32 * every {
            assert_eq!(
                port.pins().transmit,
                Some(line[(cycle / every) as usize]),
                "cycle {cycle}"
            );
            assert_eq!(port.read(UCSR0A).unwrap() & 1 << 6, 0, "cycle {cycle}");
            if let Some(data) = characters.get(1 + (cycle / frame) as usize) {
                if cycle % frame == moment {
                    port.write(UCSR0B, ninth(*data), ALL).unwrap();
                } else if cycle % frame == moment + 1 {
                    assert_eq!(port.read(UCSR0A).unwrap() & 1 << 5, 1 << 5, "cycle {cycle}");
                    port.write(UDR0, *data as u8, ALL).unwrap();
                }
            }
            cycles(&mut port, 1);
        }
        assert_eq!(port.read(UCSR0A).unwrap() & 1 << 6, 1 << 6);
        assert_eq!(port.pins().transmit, Some(true));
        // Only its own interrupt takes the flag away.
        port.taken(1 << 7 | 1 << 5);
        assert_eq!(port.read(UCSR0A).unwrap() & 1 << 6, 1 << 6);
        port.taken(1 << 6);
        assert_eq!(port.read(UCSR0A).unwrap() & 1 << 6, 0);
    }
}

/// Tables 20-2 and 20-3: data with parity from 5 to 10 bits, and how slow and how fast the other side may be, in
/// hundredths of a percent.
const NORMAL: [(u32, u64, u64); 6] = [
    (5, 9320, 10667),
    (6, 9412, 10579),
    (7, 9481, 10511),
    (8, 9536, 10458),
    (9, 9581, 10414),
    (10, 9617, 10378),
];
const DOUBLED: [(u32, u64, u64); 6] = [
    (5, 9412, 10566),
    (6, 9492, 10492),
    (7, 9552, 10435),
    (8, 9600, 10390),
    (9, 9639, 10353),
    (10, 9670, 10323),
];

/// Whether a character arrives as it should when the other side sends at `rate`, at each moment within a sample.
fn arrives(bits: u32, is_double: bool, rate: u64, data: u16) -> bool {
    let (size, parity) = if bits == 10 { (9, 1) } else { (bits, 0) };
    let drawing = Drawing::new(size, parity, 1);
    let data = data & ((1 << size) - 1);
    // The next frame follows at once.
    let line = [drawing.levels(data), vec![false; 3]].concat();
    let every: u64 = if is_double { 8 * 16 } else { 16 * 16 };
    (0..16).all(|moment| {
        let mut port = Usart::new();
        store(&mut port, UCSR0A, if is_double { 2 } else { 0 });
        store(&mut port, UCSR0C, drawing.format);
        store(&mut port, UCSR0B, 1 << 4 | drawing.control);
        store(&mut port, UBRR0L, 15);
        cycles(&mut port, 64 + moment);
        for cycle in 0.. {
            let bit = (cycle * rate / (every * 10_000)) as usize;
            let Some(receive) = line.get(bit) else { break };
            port.cycle(Inputs {
                receive: *receive,
                ..REST
            });
            if port.read(UCSR0A).unwrap() & 1 << 7 != 0 {
                break;
            }
        }
        let errors = port.read(UCSR0A).unwrap() & 0x9C;
        let ninth = u16::from(port.read(UCSR0B).unwrap() >> 1 & 1) << 8;
        errors == 1 << 7 && ninth | u16::from(port.read(UDR0).unwrap()) == data
    })
}

#[test]
fn as_slow_and_as_fast_as_the_tables_say() {
    let mut random = Random(0x0F1E_2D3C);
    for (table, is_double) in [(NORMAL, false), (DOUBLED, true)] {
        for (bits, slow, fast) in table {
            let data: Vec<u16> = [0, 0x1FF, 0x0AA, 0x155]
                .into_iter()
                .chain((0..8).map(|_| random.below(512) as u16))
                .collect();
            for rate in [slow, 10_000, fast] {
                for data in &data {
                    assert!(
                        arrives(bits, is_double, rate, *data),
                        "{bits} bits at {rate}: {data:#x}"
                    );
                }
            }
            for rate in [slow - 400, fast + 400] {
                assert!(
                    !data
                        .iter()
                        .all(|data| arrives(bits, is_double, rate, *data)),
                    "{bits} bits at {rate}"
                );
            }
        }
    }
}

/// Characters come while a program reads now and then. A list says what is unread.
#[test]
fn nobody_reads_in_time() {
    let mut random = Random(0x1020_3040);
    let mut losses = 0;
    for _ in 0..60 {
        let mut port = Usart::new();
        store(&mut port, UCSR0B, 1 << 4);
        cycles(&mut port, 16);
        // The cycles in which the start bit of each character was heard and in which its stop bit was.
        let (mut line, mut heard, mut complete) = (Vec::new(), Vec::new(), Vec::new());
        for _ in 0..40 {
            line.extend(vec![true; random.below(3) as usize * 40]);
            let data = random.below(256) as u16;
            heard.push(line.len() + 9);
            complete.push((line.len() + 9 * 16 + 9, data as u8));
            line.extend(
                drawn(data, 8, &[true])
                    .into_iter()
                    .flat_map(|level| [level; 16]),
            );
        }
        let pace = 1 + random.below(300);
        let (mut unread, mut has_lost) = (Vec::<(u8, bool)>::new(), false);
        for (cycle, receive) in line.into_iter().enumerate() {
            port.cycle(Inputs { receive, ..REST });
            if heard.contains(&cycle) && unread.len() == 3 {
                unread.pop();
                has_lost = true;
                losses += 1;
            }
            if let Some((_, data)) = complete.iter().find(|(end, _)| *end == cycle) {
                unread.push((*data, std::mem::take(&mut has_lost)));
            }
            let status = port.read(UCSR0A).unwrap();
            let first = unread.first().copied();
            assert_eq!(
                status,
                1 << 5
                    | u8::from(first.is_some()) << 7
                    | u8::from(first.is_some_and(|(_, lost)| lost)) << 3
            );
            if random.below(pace) == 0 {
                assert_eq!(port.read(UDR0), Some(first.map_or(0, |(data, _)| data)));
                unread.drain(..first.iter().len());
            }
        }
    }
    assert!(losses > 100, "{losses}");
}

/// Two ports on a common clock: one makes it, and the other one gets it.
#[test]
fn two_ports_with_a_common_clock() {
    let mut random = Random(0x5566_7788);
    for _ in 0..100 {
        let drawing = Drawing::any(&mut random);
        let polarity = random.below(2) as u8;
        let mut ports = [Usart::new(), Usart::new()];
        for port in &mut ports {
            store(port, UCSR0C, 1 << 6 | drawing.format | polarity);
        }
        // A quarter of the clock of the chip is too fast for the second one.
        store(&mut ports[0], UBRR0L, 2 + random.below(4) as u8);
        let mut expected = [Vec::new(), Vec::new()];
        let mut found = [Vec::new(), Vec::new()];
        for port in &mut ports {
            store(port, UCSR0B, 0b11 << 3 | drawing.control);
        }
        for cycle in 0..3000 {
            let clock = ports[0].pins().clock.unwrap();
            let lines = [0, 1].map(|which| ports[which].pins().transmit.unwrap());
            for (which, port) in ports.iter_mut().enumerate() {
                let status = port.read(UCSR0A).unwrap();
                if status & 1 << 7 != 0 {
                    assert_eq!(status & 0b1_1100, 0);
                    let ninth = u16::from(port.read(UCSR0B).unwrap() >> 1 & 1) << 8;
                    found[1 - which].push(ninth | u16::from(port.read(UDR0).unwrap()));
                }
                if status & 1 << 5 != 0 && (100..2000).contains(&cycle) && random.below(90) == 0 {
                    let data = random.below(1 << drawing.size.min(8)) as u16;
                    expected[which].push(data);
                    port.write(UDR0, data as u8, ALL).unwrap();
                }
                port.cycle(Inputs {
                    receive: lines[1 - which],
                    clock,
                    gives_clock: which == 0,
                });
            }
        }
        assert!(expected[0].len() > 2 && expected[1].len() > 2);
        assert_eq!(found, expected);
    }
}

/// An SPI slave that is written here, in all four modes and both orders.
#[test]
fn a_slave_in_every_mode() {
    let mut random = Random(0x99AA_BBCC);
    for _ in 0..200 {
        let (polarity, phase, lowest_first) = (random.is(), random.is(), random.is());
        let mut port = Usart::new();
        store(
            &mut port,
            UCSR0C,
            0xC0 | u8::from(lowest_first) << 2 | u8::from(phase) << 1 | u8::from(polarity),
        );
        store(&mut port, UCSR0B, 0b11 << 3);
        store(&mut port, UBRR0L, random.below(6) as u8);
        cycles(&mut port, random.below(50));
        let place = |bit: usize| if lowest_first { bit } else { 7 - bit };
        let sent: Vec<u8> = (0..2).map(|_| random.below(256) as u8).collect();
        let answers: Vec<u8> = (0..2).map(|_| random.below(256) as u8).collect();
        port.write(UDR0, sent[0], ALL).unwrap();
        port.cycle(REST);
        port.write(UDR0, sent[1], ALL).unwrap();
        let (mut got, mut edges) = ([0, 0], 0);
        let answer = |edges: usize| {
            // The first bit is there before the first edge, or comes with it.
            let bit = if phase {
                edges.saturating_sub(1) / 2
            } else {
                edges / 2
            };
            answers
                .get(bit / 8)
                .is_some_and(|byte| byte >> place(bit % 8) & 1 != 0)
        };
        for _ in 0..300 {
            let before = port.pins();
            port.cycle(Inputs {
                receive: answer(edges),
                ..REST
            });
            let after = port.pins();
            if before.clock != after.clock {
                // The first edge of each clock samples, or the second one.
                if (edges % 2 == 1) == phase {
                    let bit = edges / 2;
                    assert_eq!(before.transmit, after.transmit, "edge {edges}");
                    got[bit / 8] |= u8::from(after.transmit.unwrap()) << place(bit % 8);
                }
                edges += 1;
            }
        }
        assert_eq!((edges, got.to_vec()), (32, sent));
        assert_eq!(port.pins().clock, Some(polarity));
        for answer in answers {
            assert_eq!(port.read(UCSR0A), Some(0xE0));
            assert_eq!(port.read(UDR0), Some(answer));
        }
        assert_eq!(port.read(UCSR0A), Some(0x60));
    }
}

/// The SPI mode begins or ends while something is on its way. That is given up, and the next one is whole.
#[test]
fn a_mode_that_changes_too_early() {
    for cycles_before in 1..32 {
        let mut port = Usart::new();
        store(&mut port, UCSR0C, 0xC0);
        store(&mut port, UCSR0B, 0b11 << 3);
        store(&mut port, UBRR0L, 0);
        store(&mut port, UDR0, 0x00);
        cycles(&mut port, cycles_before % 15);
        store(&mut port, UCSR0C, 0x06);
        store(&mut port, UCSR0C, 0xC0);
        for _ in 0..40 {
            assert_eq!(
                port.pins().clock,
                Some(false),
                "after {cycles_before} cycles"
            );
            cycles(&mut port, 1);
        }
        assert_eq!(port.read(UCSR0A), Some(0x20));
        store(&mut port, UDR0, 0x5A);
        // The buffer is empty again a cycle later, and nothing else shows in the register.
        cycles(&mut port, 40);
        assert_eq!(
            (port.read(UCSR0A), port.read(UDR0)),
            (Some(0xE0), Some(0xFF))
        );
        // A character is heard only in part.
        store(&mut port, UCSR0C, 0x06);
        let part: Vec<bool> = drawn(0x55, 8, &[true]);
        for receive in part
            .iter()
            .flat_map(|level| [*level; 16])
            .take(cycles_before as usize * 4)
        {
            port.cycle(Inputs { receive, ..REST });
        }
        store(&mut port, UCSR0C, 0xC0);
        store(&mut port, UCSR0C, 0x06);
        // A receiver that still counted would take the start bit for a part of another one.
        cycles(&mut port, 1 + cycles_before % 16);
        // One of the three samples in the middle of the start bit is wrong, and it has no other vote beside it.
        (0..16).for_each(|sample| {
            port.cycle(Inputs {
                receive: sample == 8,
                ..REST
            })
        });
        hear(&mut port, &drawn(0xA7, 8, &[true])[1..]);
        assert_eq!(
            (port.read(UCSR0A).unwrap() & 0x9C, port.read(UDR0)),
            (0x80, Some(0xA7))
        );
    }
}

/// While the buffer of the transmitter is full, `UCSR0A` shows nothing else.
#[test]
fn a_full_buffer() {
    let mut port = Usart::new();
    store(&mut port, UCSR0B, 1 << 3);
    store(&mut port, UDR0, 1);
    store(&mut port, UDR0, 2);
    assert_eq!((port.read(UCSR0A), port.requests()), (Some(0), 0));
}

/// Each half of the rate leaves the other one alone.
#[test]
fn both_halves_of_the_rate() {
    let mut port = Usart::new();
    store(&mut port, UBRR0L, 0xFF);
    store(&mut port, UBRR0H, 0x05);
    assert_eq!(
        (port.read(UBRR0L), port.read(UBRR0H)),
        (Some(0xFF), Some(0x05))
    );
    store(&mut port, UBRR0L, 0x5A);
    assert_eq!(
        (port.read(UBRR0L), port.read(UBRR0H)),
        (Some(0x5A), Some(0x05))
    );
}

/// A store that names some bits of a register leaves the others alone.
#[test]
fn some_bits_of_a_register() {
    for (at, all) in [
        (UCSR0A, 0b11),
        (UCSR0B, 0xFD),
        (UCSR0C, 0xFF),
        (UBRR0L, 0xFF),
        (UBRR0H, 0x0F),
    ] {
        for bit in 0..8 {
            let mut port = Usart::new();
            store(&mut port, at, 0xFF);
            port.write(at, 0, 1 << bit).unwrap();
            port.cycle(REST);
            let found = port.read(at).unwrap() & if at == UCSR0A { 0b11 } else { 0xFF };
            assert_eq!(found, all & !(1 << bit), "bit {bit} of {at:#x}");
        }
    }
}

#[test]
fn every_register_is_where_the_table_says() {
    every_place(REGISTERS, Usart::new);
}
