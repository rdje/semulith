//! The radio in the chip: a conversation with another radio, its interrupt, what the interconnect does with it, and its buffers.
use super::*;
use crate::nrf52833_radio::tests::Small;
use crate::nrf52833_radio::Way;

const RADIO: u64 = 0x4000_1000;
/// Where the packets are, in the chip's memory and in that of the friend.
const PLACE: u64 = 0x2000_0100;
/// A radio is ready so many cycles after it was turned on.
const RAMP: u64 = 140 * 16;

/// The settings of the original MicroPython for the micro:bit: Nordic's 1 Mbps at 2407 MHz, up to 32 bytes with their number before them,
/// whitened, and with a CRC of 16 bits.
const SETTINGS: [(u64, u64); 14] = [
    (0x504, PLACE),
    (0x508, 7),
    (0x50C, 0),
    (0x510, 0),
    (0x514, 8),
    (0x518, 0x0204_0020),
    (0x51C, 0x7562_6974),
    (0x524, 0),
    (0x52C, 0),
    (0x530, 1),
    (0x534, 2),
    (0x538, 0x1_1021),
    (0x53C, 0xFFFF),
    (0x554, 0x18),
];
/// Bits of such a packet without its payload: a preamble, five bytes of an address, the number of bytes, and the CRC.
const BITS: u64 = 8 + 40 + 8 + 16;

/// Another radio with a memory of its own.
pub(super) struct Friend {
    radio: Radio,
    memory: Small,
    /// What the chip gave to the air whenever that changed, but for the levels: the frequency, or nothing.
    seen: Vec<Option<u32>>,
    is_met: bool,
}

impl Friend {
    /// It has the usual settings, and after its ramp-up it begins at once and goes on with one packet after the other.
    fn new(task: u32) -> Self {
        let mut radio = Radio::new();
        // READY, or END, starts the next packet.
        for (offset, data) in SETTINGS.into_iter().chain([(0x200, 1 | 1 << 5)]) {
            radio
                .store(offset, AccessWidth::W, data)
                .expect("a register");
        }
        radio.start(task);
        Self {
            radio,
            memory: Small([0; 1024]),
            seen: Vec::new(),
            is_met: false,
        }
    }

    fn talks(text: &[u8]) -> Self {
        let mut friend = Self::new(0);
        friend.memory.0[0x100] = text.len() as u8;
        friend.memory.0[0x101..][..text.len()].copy_from_slice(text);
        friend
    }

    fn listens() -> Self {
        Self::new(1)
    }

    /// What has come to it.
    fn heard(&self) -> &[u8] {
        &self.memory.0[0x101..][..self.memory.0[0x100].into()]
    }

    /// The two radios give each other what they have for this cycle.
    pub fn meets(&mut self, ours: Option<Signal>) -> Option<Signal> {
        assert!(!self.is_met, "once in a cycle");
        self.is_met = true;
        let megahertz = ours.map(|signal| signal.megahertz);
        if self.seen.last() != Some(&megahertz) {
            self.seen.push(megahertz);
        }
        let theirs = self.radio.sends();
        self.radio.hears(ours);
        theirs
    }

    /// A cycle passes for it.
    pub fn passes(&mut self) {
        if !std::mem::take(&mut self.is_met) {
            self.radio.hears(None);
        }
        self.radio.advance(1, &mut self.memory);
    }
}

impl Bench {
    /// The radio with the usual settings, and with others.
    fn tunes(&mut self, more: &[(u64, u64)]) {
        for (offset, data) in SETTINGS.iter().chain(more) {
            self.store(RADIO + offset, *data).expect("the radio");
        }
    }

    fn radio(&mut self, offset: u64) -> u64 {
        self.load(RADIO + offset).expect("the radio")
    }

    /// The bytes of the memory from `PLACE` on.
    fn packet(&self) -> [u8; 8] {
        let mut bytes = [0; 8];
        self.chip.read_ram(PLACE, &mut bytes).expect("the memory");
        bytes
    }

    /// Cycles until this event of the radio.
    fn waits_for(&mut self, event: u64, most: u64) -> u64 {
        self.store(RADIO + event, 0).expect("the radio");
        let from = self.chip.ticks();
        while self.radio(event) == 0 {
            assert!(self.chip.ticks() - from <= most, "{event:#x} does not come");
            self.chip.rest.tick(&mut self.outside);
        }
        self.chip.ticks() - from
    }
}

/// The program of these tests: the usual settings, and then `body` with the radio in r0.
fn program(body: &str) -> String {
    let settings: String = SETTINGS
        .iter()
        .map(|(offset, data)| format!("ldr r1, ={data:#x}; str.w r1, [r0, #{offset:#x}]\n"))
        .collect();
    format!("main: ldr r0, ={RADIO:#x}\n{settings}{body}")
}

/// What MicroPython does for `radio.receive()`: the processor sleeps until a packet is there, and reads its bytes and its strength.
#[test]
fn a_program_sleeps_until_a_packet_comes() {
    let mut bench = Bench::new(&program(
        "movs r1, #8; str.w r1, [r0, #0x304]; ldr r3, =0xe000e100; movs r1, #2; str r1, [r3]
         movs r1, #0x10; str.w r1, [r0, #0x200]
         movs r1, #1; str r1, [r0, #4]
         ready: ldr.w r1, [r0, #0x100]; cmp r1, #0; beq ready
         movs r1, #1; str r1, [r0, #8]
         sleep: wfi; b sleep
         irq: ldr.w r5, [r0, #0x400]; ldr.w r6, [r0, #0x548]; there: b there",
    ));
    bench.outside.friend = Some(Friend::talks(b"hello"));
    bench.run_until("there");
    assert_eq!(bench.packet()[..6], *b"\x05hello");
    assert_eq!(
        (bench.r(5), bench.r(6)),
        (1, 0),
        "the CRC is right, and the friend is near"
    );
    assert_eq!(bench.chip.rest.lines, 1 << 1);
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// What it does for `radio.send()`: the friend has the packet, and hears nothing more once the radio is off.
#[test]
fn a_program_sends() {
    let mut bench = Bench::new(&program(
        "ldr r5, =0x20000100; ldr r1, =0x626f6804; str r1, [r5]; movs r1, #0x74; str r1, [r5, #4]
         movs r1, #1; str r1, [r0]
         ready: ldr.w r1, [r0, #0x100]; cmp r1, #0; beq ready
         movs r1, #1; str r1, [r0, #8]
         end: ldr.w r1, [r0, #0x10c]; cmp r1, #0; beq end
         movs r1, #1; str r1, [r0, #16]
         off: ldr.w r1, [r0, #0x110]; cmp r1, #0; beq off
         done: wfi; b done",
    ));
    bench.outside.friend = Some(Friend::listens());
    bench.run_until("done");
    let friend = bench.outside.friend.as_ref().expect("a friend");
    assert_eq!(friend.heard(), b"hobt");
    let end = bench.chip.ticks();
    bench.run_to(end + 100);
    assert!(bench.chip.rests());
    let friend = bench.outside.friend.as_ref().expect("a friend");
    assert_eq!(
        friend.seen,
        [Some(2407), None],
        "it is there, and then it is not"
    );
    assert_eq!(bench.chip.notes(), Notes::default());
}

/// A receiver that waits lets the chip rest. A signal wakes it, and when that has gone the chip rests again.
#[test]
fn a_receiver_that_waits_is_at_rest() {
    let mut bench = Bench::new("main: wfi; b main");
    bench.tunes(&[(0x200, 1), (4, 1)]);
    bench.run_to(RAMP + 200);
    assert_eq!(bench.radio(0x550), 3, "it receives");
    assert!(bench.chip.rests());
    bench.outside.friend = Some(Friend::talks(b"x"));
    let from = bench.chip.ticks();
    bench.run_to(from + RAMP + 100);
    assert!(!bench.chip.rests(), "something is in the air");
    let end = bench.waits_for(0x10C, (BITS + 8) * 16);
    assert!(end > 60 * 16);
    bench.outside.friend = None;
    let now = bench.chip.ticks();
    bench.run_to(now + 100);
    assert!(bench.chip.rests());
}

/// Without a friend a packet goes out all the same, and none comes.
#[test]
fn alone_in_the_air() {
    let mut bench = Bench::new("main: wfi; b main");
    bench.tunes(&[(0x200, 1), (0, 1)]);
    assert_eq!(bench.waits_for(0x100, RAMP), RAMP);
    let size = u64::from(bench.packet()[0]).min(32);
    assert_eq!(bench.waits_for(0x10C, 10_000), (BITS + 8 * size) * 16);
    bench.store(RADIO + 0x10, 1).expect("the radio");
    assert_eq!(bench.waits_for(0x110, 200), 6 * 16);
    bench.store(RADIO + 4, 1).expect("the radio");
    let now = bench.chip.ticks();
    bench.run_to(now + 100_000);
    assert_eq!((bench.radio(0x10C), bench.radio(0x550)), (1, 3));
}

/// The channels of the interconnect that are wired already (§6.16.1): a timer turns the radio on and off, and catches two moments of a packet.
#[test]
fn a_timer_and_the_radio() {
    let mut bench = Bench::new("main: wfi; b main");
    bench.tunes(&[(0x200, 1), (0x650, 1)]);
    let mut blank = [0; 1];
    bench.chip.read_ram(PLACE, &mut blank).expect("the memory");
    for (addr, data) in [
        (0x4000_8510, 0),
        (0x4000_8540, 1000),
        (0x4000_8508, 3),
        (0x4001_F504, 1 << 20 | 1 << 26 | 1 << 27),
        (0x4000_8000, 1),
    ] {
        bench.store(addr, data).expect("a register");
    }
    bench.waits_for(0x10C, 20_000);
    for _ in 0..3 {
        bench.chip.rest.tick(&mut bench.outside);
    }
    let [turned_on, address, end] =
        [0x540, 0x544, 0x548].map(|time| bench.load(0x4000_8000 + time).unwrap());
    let size = u64::from(blank[0]).min(32);
    assert_eq!(end - address, (BITS - 48 + 8 * size) * 16);
    // The fast ramp-up takes 40 microseconds, and the way through the interconnect a cycle each.
    let first = address - turned_on - 48 * 16;
    assert!((40 * 16..40 * 16 + 4).contains(&first), "{first}");
    // Channel 22 turns it off.
    bench.store(0x4000_800C, 1).expect("the timer");
    bench.store(0x4000_8544, 500).expect("the timer");
    bench.store(0x4001_F504, 1 << 22).expect("the interconnect");
    let took = bench.waits_for(0x110, 1000);
    assert!((500 + 96..500 + 96 + 4).contains(&took), "{took}");
}

/// A mode without a model: nothing goes out, and the chip counts it, before a reset and after it.
#[test]
fn what_has_no_model_is_a_note() {
    let mut bench = Bench::new("main: wfi; b main");
    bench.tunes(&[(0x510, 15), (0x200, 1), (0, 1)]);
    bench.run_to(RAMP + 200);
    assert_eq!(bench.chip.notes().unmodelled, 1);
    assert_eq!(bench.radio(0x550), 10, "it is idle");
    bench.chip.reset(Reset::Pin).expect("the contract");
    assert_eq!(bench.chip.notes().unmodelled, 1);
    bench.tunes(&[(0x510, 5), (0x200, 1), (4, 1)]);
    bench.run_to(2 * RAMP + 400);
    assert_eq!(bench.chip.notes().unmodelled, 2);
}

/// A reset ends a packet, and the friend knows of it.
#[test]
fn a_reset_ends_a_packet() {
    let mut bench = Bench::new("main: wfi; b main");
    bench.tunes(&[(0x200, 1), (0, 1)]);
    bench.outside.friend = Some(Friend::listens());
    bench.run_to(RAMP + 500);
    assert_eq!(bench.radio(0x550), 11, "it transmits");
    bench.chip.reset(Reset::Pin).expect("the contract");
    assert_eq!(bench.radio(0x550), 0, "it is off");
    let now = bench.chip.ticks();
    bench.run_to(now + 100);
    let friend = bench.outside.friend.as_ref().expect("a friend");
    assert_eq!(friend.seen, [Some(2407), None]);
}

/// In its deepest sleep the chip has no radio.
#[test]
fn the_deepest_sleep_ends_a_packet() {
    let mut bench = Bench::new("main: wfi; b main");
    bench.tunes(&[(0x200, 1), (0, 1)]);
    bench.outside.friend = Some(Friend::listens());
    bench.run_to(RAMP + 500);
    assert_eq!(bench.radio(0x550), 11, "it transmits");
    bench.store(0x4000_0500, 1).expect("the power control");
    assert!(bench.chip.is_off());
    let now = bench.chip.ticks();
    for later in [1, 10] {
        bench.run_to(now + later);
        let friend = bench.outside.friend.as_ref().expect("a friend");
        assert_eq!(friend.seen, [Some(2407), None], "{later} cycles later");
    }
}

/// A section of the memory that is off gives zeros and takes nothing.
#[test]
fn a_packet_from_a_section_that_is_off() {
    let mut bench = Bench::new("main: wfi; b main");
    bench.tunes(&[(0x200, 1), (0x504, 0x2000_1100)]);
    // The second section of the first part.
    bench.store(0x4000_0908, 2).expect("the power control");
    bench.outside.friend = Some(Friend::listens());
    bench.store(RADIO, 1).expect("the radio");
    let took = bench.waits_for(0x10C, 10_000);
    assert_eq!(took, RAMP + BITS * 16, "a packet without a byte");
    let friend = bench.outside.friend.as_ref().expect("a friend");
    assert_eq!(friend.heard(), b"");
}

/// The watchdog of the supply works while the radio listens, though the processor sleeps (§5.3.1.5).
#[test]
fn a_radio_in_the_air_needs_the_fast_clock() {
    for (task, is_needed) in [(None, false), (Some(4), true), (Some(0), true)] {
        let mut bench = Bench::new("main: wfi; b main");
        bench.tunes(&[(0x200, 1)]);
        if let Some(task) = task {
            bench.store(RADIO + task, 1).expect("the radio");
        }
        bench.run_to(RAMP + 200);
        // The supply falls below the level that the program asked for: 2.5 volts.
        bench
            .store(0x4000_0510, 1 | 12 << 1)
            .expect("the power control");
        bench
            .chip
            .supply(Supply {
                vdd: 2000,
                vddh: None,
            })
            .expect("the contract");
        let warned = bench.load(0x4000_0108);
        assert_eq!(warned, Ok(is_needed.into()), "{task:?}");
    }
}

/// The two ways of Nordic and Bluetooth do not understand each other, and a frequency has to be the same.
#[test]
fn only_the_same_kind_is_heard() {
    for (offset, data) in [
        (0x508, 8),
        (0x510, 3),
        (0x510, 1),
        (0x51C, 1),
        (0x524, 1),
        (0x554, 1),
    ] {
        let mut bench = Bench::new("main: wfi; b main");
        bench.outside.friend = Some(Friend::talks(b"hello"));
        bench.tunes(&[(0x200, 1), (offset, data), (4, 1)]);
        bench.run_to(3 * RAMP + 2 * (BITS + 40) * 16);
        let is_right = bench.radio(0x10C) == 1 && bench.radio(0x400) == 1;
        assert!(!is_right, "{offset:#x} {data}");
    }
    assert_eq!(Radio::new().sends().map(|signal| signal.way), None::<Way>);
}
