//! What the chip adds to its devices, checked against the manual's tables (v19p07).
use super::*;
use crate::flash::Flash;
use semulith_core::exec_rv64gc::NoHartObserver;
use std::collections::{BTreeMap, VecDeque};

const FAST: u64 = 16_000_000;
const SLOW: u64 = 32_000;
/// Cycles of the fast clock in one of the slow clock, after a reset.
const APART: u64 = FAST / SLOW;
/// Cycles of the slow clock that the power unit's program takes until the core runs.
const WAKES: u64 = 1 + 256 + 1;

const KEY: u32 = 0x0051_F15E;
const WDOGCFG: u64 = 0x1000_0000;
const WDOGCOUNT: u64 = 0x1000_0008;
const WDOGKEY: u64 = 0x1000_001C;
const WDOGCMP: u64 = 0x1000_0020;
const RTCCFG: u64 = 0x1000_0040;
const RTCCMP: u64 = 0x1000_0060;
const BACKUP: u64 = 0x1000_0080;
const PMUIE: u64 = 0x1000_0140;
const PMUCAUSE: u64 = 0x1000_0144;
const PMUSLEEP: u64 = 0x1000_0148;
const PMUKEY: u64 = 0x1000_014C;
const HFROSCCFG: u64 = 0x1000_8000;
const HFXOSCCFG: u64 = 0x1000_8004;
const PLLCFG: u64 = 0x1000_8008;
const PLIC: u64 = 0x0C00_0000;
const MTIMECMP: u64 = 0x0200_4000;
const MTIME: u64 = 0x0200_BFF8;
const GPIO: u64 = 0x1001_2000;
const IOF_EN: u64 = GPIO + 0x38;
const IOF_SEL: u64 = GPIO + 0x3C;
const UARTS: [u64; 2] = [0x1001_3000, 0x1002_3000];
const SPIS: [u64; 3] = [0x1001_4000, 0x1002_4000, 0x1003_4000];
const PWMS: [u64; 3] = [0x1001_5000, 0x1002_5000, 0x1003_5000];
const DTIM: u64 = 0x8000_0000;
const ITIM: u64 = 0x0800_0000;

/// What is around a chip that is alone on a table: a flash memory, and somebody who listens.
#[derive(Default)]
struct Table {
    flash: Flash,
    heard: Vec<Character>,
    says: VecDeque<u8>,
    ours: Control,
    drives: Control,
    /// How many cycles of each frequency have passed.
    passed: BTreeMap<u64, u64>,
}

impl Around for Table {
    fn flash(&mut self) -> &mut impl Wires {
        &mut self.flash
    }
    fn pins(&mut self, ours: Control) -> Control {
        self.ours = ours;
        self.drives
    }
    fn hear(&mut self, character: Character) {
        self.heard.push(character);
    }
    fn speak(&mut self, _hz: u64, _bit: u64) -> Option<u8> {
        self.says.pop_front()
    }

    fn passes(&mut self, hz: u64) {
        *self.passed.entry(hz).or_default() += 1;
    }
}

struct Bench {
    chip: Fe310,
    hart: ArchitecturalState,
    table: Table,
}

/// A chip whose ring oscillator gives 80 MHz, a fifth of which is the clock after a reset.
fn made(mode: u32) -> Made {
    Made {
        clocks: prci::Sources {
            ring: [80_000_000; 32],
            crystal: 8_000_000,
        },
        slow: aon::Sources {
            ring: [160_000; 32],
            external: SLOW as u32,
            selects_external: false,
        },
        mode,
        otp: vec![0x5A; 16],
        depth: 8,
    }
}

impl Bench {
    /// Power has just been applied.
    fn powered(mode: u32) -> Self {
        Self {
            chip: Fe310::new(made(mode)),
            hart: ArchitecturalState::zeroed_at(0),
            table: Table::default(),
        }
    }

    /// The core runs, and has not done anything yet. In mode 0 it goes round in the mode ROM.
    fn started() -> Self {
        let mut bench = Self::powered(0);
        bench.until("the core runs", |b| b.chip.runs());
        bench
    }

    fn steps(&mut self, count: u64) {
        for _ in 0..count {
            let step = self
                .chip
                .step(&mut self.hart, &mut self.table, &mut NoHartObserver);
            step.unwrap();
        }
    }

    /// The steps until `there` holds.
    fn until(&mut self, what: &str, there: impl Fn(&Self) -> bool) -> u64 {
        for count in 0..1_000_000 {
            if there(self) {
                return count;
            }
            self.steps(1);
        }
        panic!("{what}: never");
    }

    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        OnBus {
            chip: &mut self.chip,
            around: &mut self.table,
        }
        .request(request)
    }

    fn try_load(&mut self, addr: u64, width: AccessWidth) -> Option<u64> {
        match self.request(Request::Load { width, addr }) {
            Ok(Response::Load(value)) => Some(value),
            Err(BoundaryError::Target(Failure::AccessFault)) => None,
            other => panic!("{addr:#x}: {other:?}"),
        }
    }

    fn try_store(&mut self, addr: u64, data: u32) -> bool {
        let width = AccessWidth::W;
        let data = data.into();
        match self.request(Request::Store { width, addr, data }) {
            Ok(Response::StoreDone) => true,
            Err(BoundaryError::Target(Failure::AccessFault)) => false,
            other => panic!("{addr:#x}: {other:?}"),
        }
    }

    fn try_fetch(&mut self, addr: u64) -> Option<u16> {
        match self.request(Request::FetchParcel { addr }) {
            Ok(Response::FetchParcel(parcel)) => Some(parcel),
            Err(BoundaryError::Target(Failure::AccessFault)) => None,
            other => panic!("{addr:#x}: {other:?}"),
        }
    }

    fn load(&mut self, addr: u64) -> u32 {
        self.try_load(addr, AccessWidth::W).unwrap() as u32
    }

    fn store(&mut self, addr: u64, data: u32) {
        assert!(self.try_store(addr, data), "{addr:#x}");
    }

    /// A register of the always-on domain that is behind a key.
    fn store_with(&mut self, key: u64, addr: u64, data: u32) {
        self.store(key, KEY);
        self.store(addr, data);
    }

    /// The core goes on at `addr`, where `program` is.
    fn at(&mut self, addr: u64, program: &[u32]) {
        let bytes: Vec<u8> = program.iter().flat_map(|w| w.to_le_bytes()).collect();
        self.chip.load_image(addr, &bytes).unwrap();
        self.hart.reset(addr);
    }

    /// The sources that ask at the interrupt controller, each at its bit.
    fn asking(&mut self) -> u64 {
        let [low, high] = [0, 4].map(|at| u64::from(self.load(PLIC + 0x1000 + at)));
        high << 32 | low
    }

    /// Every counter is far from its mark, and nothing asks. After a reset the marks are zero, and each counter is there.
    fn quiet(&mut self) {
        self.store_with(WDOGKEY, WDOGCMP, 0xFFFF);
        self.store(RTCCMP, 0xFFFF_FFFF);
        for pwm in PWMS {
            (0..4).for_each(|n| self.store(pwm + 0x20 + 4 * n, 0xFFFF));
        }
        self.steps(1);
        self.store_with(WDOGKEY, WDOGCFG, 0);
        for source in 1..=51 {
            self.store(PLIC + 4 * source, 1);
        }
        self.store(PLIC + 0x2000, u32::MAX);
        self.store(PLIC + 0x2004, u32::MAX);
        self.steps(APART + 1);
        loop {
            let claimed = self.load(PLIC + 0x20_0004);
            if claimed == 0 {
                break;
            }
            self.store(PLIC + 0x20_0004, claimed);
        }
        self.store(PLIC + 0x2000, 0);
        self.store(PLIC + 0x2004, 0);
        assert_eq!(self.asking(), 0);
    }
}

// ---- instructions --------------------------------------------------------------------------------------------------

const NOP: u32 = 0x0000_0013;
/// `jal x0, 0`
const HERE: u32 = 0x0000_006F;

fn atomic(function: u32, rd: u32, rs1: u32, rs2: u32) -> u32 {
    function << 27 | rs2 << 20 | rs1 << 15 | 2 << 12 | rd << 7 | 0x2F
}

// ---- the way from a reset to the first program ------------------------------------------------------------------------

#[test]
fn the_mode_pins_choose_where_the_core_goes() {
    // Table 5, with the two jumps of §5.1.1 on the way from the mask ROM.
    for (mode, targets) in [
        (0b01, vec![0x2000_0000]),
        (0b10, vec![0x2_0000]),
        (0b11, vec![0x1_0000, 0x2_0000]),
    ] {
        let mut bench = Bench::powered(mode);
        bench.until("the core runs", |b| b.chip.runs());
        assert_eq!(bench.hart.pc(), 0x1004);
        assert_eq!(bench.load(0x1000), mode, "the ROM shows the pins");
        let mut went = Vec::new();
        for _ in 0..targets.len() + 5 {
            bench.steps(1);
            let pc = bench.hart.pc();
            if !(0x1000..0x2000).contains(&pc) {
                went.push(pc);
            }
        }
        assert_eq!(went, targets, "mode {mode:#b}");
    }
}

#[test]
fn in_mode_0_the_core_goes_round_for_ever() {
    let mut bench = Bench::started();
    for _ in 0..1_000 {
        assert!((0x1004..0x101C).contains(&bench.hart.pc()));
        bench.steps(1);
    }
    assert_eq!(bench.load(0x1000), 0);
}

#[test]
fn the_core_waits_for_the_power_units_program() {
    // §15.3: the first instruction lasts one cycle of the slow clock, the second 256, and the third, which begins with the
    // edge after them, lets the core go.
    let mut bench = Bench::powered(0);
    let waited = bench.until("the core runs", |b| b.chip.runs());
    assert_eq!(waited, WAKES);
    assert_eq!(
        bench.chip.cycles(),
        (0, WAKES),
        "only the slow clock has run"
    );
    assert_eq!(bench.load(MTIME), 0, "the timer is in the core's domain");
    bench.steps(1);
    assert_eq!(bench.chip.cycles().0, 1);
}

#[test]
fn the_memories_hold_no_zeros_when_power_is_applied() {
    let mut bench = Bench::started();
    for addr in [DTIM, DTIM + 0x3FF8, ITIM, ITIM + 0x1FF8] {
        assert_eq!(bench.load(addr), !(addr as u32), "{addr:#x}");
    }
}

// ---- the address map --------------------------------------------------------------------------------------------------

/// Table 4: where a range begins, its last word, and what may be done there.
const TABLE_4: [(u64, u64, &str); 34] = [
    (0x0000_2000, 0x0000_2FFC, ""),
    (0x0000_1000, 0x0000_1FFC, "RX"),
    // "Error Device": every access to it is refused.
    (0x0000_3000, 0x0000_3FFC, ""),
    (0x0000_4000, 0x0000_FFFC, ""),
    (0x0001_0000, 0x0001_1FFC, "RX"),
    (0x0001_2000, 0x0001_FFFC, ""),
    (0x0002_0000, 0x0002_1FFC, "RX"),
    (0x0002_2000, 0x01FF_FFFC, ""),
    (0x0200_0000, 0x0200_FFFC, "RWA"),
    (0x0201_0000, 0x07FF_FFFC, ""),
    (0x0800_0000, 0x0800_1FFC, "RWXA"),
    (0x0800_2000, 0x0BFF_FFFC, ""),
    (0x0C00_0000, 0x0FFF_FFFC, "RWA"),
    (0x1000_0000, 0x1000_0FFC, "RWA"),
    (0x1000_1000, 0x1000_7FFC, ""),
    (0x1000_8000, 0x1000_8FFC, "RWA"),
    (0x1000_9000, 0x1000_FFFC, ""),
    (0x1001_0000, 0x1001_0FFC, "RWA"),
    (0x1001_1000, 0x1001_1FFC, ""),
    (0x1001_2000, 0x1001_2FFC, "RWA"),
    (0x1001_3000, 0x1001_3FFC, "RWA"),
    (0x1001_4000, 0x1001_4FFC, "RWA"),
    (0x1001_5000, 0x1001_5FFC, "RWA"),
    (0x1001_7000, 0x1002_2FFC, ""),
    (0x1002_3000, 0x1002_3FFC, "RWA"),
    (0x1002_4000, 0x1002_4FFC, "RWA"),
    (0x1002_5000, 0x1002_5FFC, "RWA"),
    (0x1002_6000, 0x1003_3FFC, ""),
    (0x1003_4000, 0x1003_4FFC, "RWA"),
    (0x1003_5000, 0x1003_5FFC, "RWA"),
    (0x1003_6000, 0x1FFF_FFFC, ""),
    (0x2000_0000, 0x3FFF_FFFC, "RX"),
    (0x4000_0000, 0x7FFF_FFFC, ""),
    (0x8000_0000, 0x8000_3FFC, "RWXA"),
];

#[test]
fn each_range_of_the_map_allows_what_the_table_says() {
    let width = AccessWidth::W;
    for (first, last, allows) in TABLE_4 {
        for addr in [first, last] {
            let mut bench = Bench::started();
            let may = |what| allows.contains(what);
            assert_eq!(bench.try_fetch(addr).is_some(), may('X'), "fetch {addr:#x}");
            assert_eq!(
                bench.try_load(addr, width).is_some(),
                may('R'),
                "load {addr:#x}"
            );
            let atomic = bench.request(Request::AtomicLoad { width, addr });
            assert_eq!(atomic.is_ok(), may('A'), "atomic {addr:#x}");
            assert_eq!(bench.try_store(addr, 0), may('W'), "store {addr:#x}");
        }
    }
    let mut bench = Bench::started();
    for addr in [0x8000_4000, 0xFFFF_FFFC] {
        assert_eq!(bench.try_load(addr, width), None, "{addr:#x}");
    }
}

#[test]
fn the_block_without_a_model_refuses_and_is_counted() {
    let mut bench = Bench::started();
    assert_eq!(bench.chip.unmodelled(), 0);
    assert_eq!(bench.try_load(0x1001_6000, AccessWidth::B), None);
    assert!(!bench.try_store(0x1001_6FFC, 1));
    assert_eq!(bench.chip.unmodelled(), 2);
    // An address that nobody has is not counted: the program is told, and nothing is missing here.
    assert!(!bench.try_store(0x1001_7000, 1));
    // Nor is a jump into the block: no program can be there on the chip either.
    assert_eq!(bench.try_fetch(0x1001_6000), None);
    assert_eq!(bench.chip.unmodelled(), 2);
}

#[test]
fn the_two_roms_and_the_flash_window_show_their_content() {
    let mut bench = Bench::started();
    assert!(bench.table.flash.put(0, &[0x11, 0x22, 0x33, 0x44, 0x55]));
    assert_eq!(bench.load(0x2000_0000), 0x4433_2211);
    assert_eq!(bench.try_load(0x2000_0004, AccessWidth::B), Some(0x55));
    assert_eq!(bench.try_fetch(0x2000_0002), Some(0x4433));
    assert_eq!(bench.load(0x1_0000), 0x0001_006F);
    assert_eq!(bench.try_load(0x1_0002, AccessWidth::H), Some(1));
    assert_eq!(bench.try_load(0x1_0000, AccessWidth::B), Some(0x6F));
    assert_eq!(bench.try_load(0x1004, AccessWidth::H), Some(0x0297));
    assert_eq!(bench.load(0x1_0004), 0);
    // Table 7: the four addresses, each eight bytes from the last.
    let targets: Vec<u32> = (0..4).map(|n| bench.load(0x1100 + 8 * n)).collect();
    assert_eq!(targets, [0x1004, 0x2000_0000, 0x2_0000, 0x1_0000]);
    assert_eq!(bench.load(0x1104), 0);
    assert_eq!(bench.load(0x2_0000), 0x5A5A_5A5A);
}

#[test]
fn the_timer_block_answers_words() {
    let mut bench = Bench::started();
    for addr in [0x0200_0000, 0x0200_0004, MTIME] {
        assert_eq!(bench.try_load(addr, AccessWidth::B), None, "{addr:#x}");
        assert_eq!(bench.try_load(addr, AccessWidth::H), None, "{addr:#x}");
        assert!(bench.try_load(addr, AccessWidth::W).is_some(), "{addr:#x}");
    }
}

#[test]
fn an_image_goes_into_the_two_memories_and_nowhere_else() {
    let mut chip = Fe310::new(made(0));
    for (from, size) in [(DTIM, 0x4000), (ITIM, 0x2000)] {
        chip.load_image(from + size - 4, &[1, 2, 3, 4]).unwrap();
        let mut out = [0; 4];
        chip.read_ram(from + size - 4, &mut out).unwrap();
        assert_eq!(out, [1, 2, 3, 4]);
        let past = from + size - 3;
        assert_eq!(chip.load_image(past, &[0; 4]), Err(bus::OutsideRam));
        assert_eq!(chip.read_ram(past, &mut out), Err(bus::OutsideRam));
        assert_eq!(out, [1, 2, 3, 4], "nothing was copied");
    }
    assert_eq!(chip.load_image(0x2000_0000, &[0]), Err(bus::OutsideRam));
}

// ---- atomics ----------------------------------------------------------------------------------------------------------

#[test]
fn an_atomic_operation_works_and_a_reservation_does_not() {
    // §3.5: the memories and the devices take atomic operations, and no place takes load-reserved or store-conditional.
    const ADD: u32 = 0;
    const RESERVE: u32 = 2;
    const CONDITIONAL: u32 = 3;
    for place in [DTIM + 0x100, ITIM + 0x100, GPIO + 0x0C] {
        for (function, cause) in [(ADD, 0), (RESERVE, 5), (CONDITIONAL, 7)] {
            let mut bench = Bench::started();
            bench.store(place, 40);
            // A load-reserved has no second source.
            let rs2 = if function == RESERVE { 0 } else { 7 };
            bench.at(DTIM, &[atomic(function, 5, 6, rs2), HERE]);
            bench.at(DTIM + 0x40, &[HERE]);
            bench.hart.reset(DTIM);
            semulith_core::privilege::csr_write(&mut bench.hart, 0x305, DTIM + 0x40).unwrap();
            bench.hart.write_x(6, place);
            bench.hart.write_x(7, 2);
            bench.steps(1);
            let found = semulith_core::privilege::csr_read(&bench.hart, 0x342).unwrap();
            assert_eq!(found, cause, "{place:#x} {function}");
            let kept = if cause == 0 { 42 } else { 40 };
            assert_eq!(bench.load(place), kept, "{place:#x} {function}");
            let after = if cause == 0 { DTIM + 4 } else { DTIM + 0x40 };
            assert_eq!(bench.hart.pc(), after, "{place:#x} {function}");
        }
    }
}

// ---- interrupts -------------------------------------------------------------------------------------------------------

#[test]
fn each_device_asks_with_its_own_number() {
    // Table 26. What makes a device ask is its own unit's matter: here it is the simplest way.
    let mut ways: Vec<(u32, Vec<(u64, u32)>)> = vec![
        (1, vec![(WDOGKEY, KEY), (WDOGCMP, 0)]),
        (2, vec![(RTCCMP, 0)]),
    ];
    for (source, uart) in (3..).zip(UARTS) {
        ways.push((source, vec![(uart + 0x08, 1 << 16), (uart + 0x10, 1)]));
    }
    for (source, spi) in (5..).zip(SPIS) {
        ways.push((source, vec![(spi + 0x50, 1), (spi + 0x70, 1)]));
    }
    for pin in [0, 1, 17, 31] {
        ways.push((8 + pin, vec![(GPIO + 0x30, 1 << pin)]));
    }
    for (first, pwm) in (40..).step_by(4).zip(PWMS) {
        for which in 0..4 {
            ways.push((first + which as u32, vec![(pwm + 0x20 + 4 * which, 0)]));
        }
    }
    assert_eq!(ways.len(), 2 + 2 + 3 + 4 + 12);
    for (source, way) in ways {
        let mut bench = Bench::started();
        bench.quiet();
        for (addr, value) in way {
            bench.store(addr, value);
        }
        bench.steps(APART + 1);
        assert_eq!(bench.asking(), 1 << source, "source {source}");
    }
}

#[test]
fn the_controller_tells_the_core() {
    let mut bench = Bench::started();
    bench.quiet();
    let external = |b: &Bench| b.chip.inputs().machine_external;
    bench.store(GPIO + 0x30, 1);
    bench.steps(1);
    assert!(!external(&bench), "no source is enabled");
    bench.store(PLIC + 4 * 8, 2);
    bench.store(PLIC + 0x2000, 1 << 8);
    assert!(external(&bench), "at once with the write");
    // Seven priorities, and a threshold: Table 27.
    bench.store(PLIC + 0x20_0000, 2);
    assert!(!external(&bench));
    bench.store(PLIC + 4 * 8, 0xFFFF_FFFF);
    assert_eq!(bench.load(PLIC + 4 * 8), 7);
    assert!(external(&bench));
    assert_eq!(bench.load(PLIC + 0x20_0004), 8);
    assert!(!external(&bench), "claimed");
    bench.store(GPIO + 0x30, 0);
    bench.steps(1);
    bench.store(PLIC + 0x20_0004, 8);
    bench.steps(1);
    assert!(!external(&bench), "and the device asks no more");
}

#[test]
fn the_core_takes_the_three_interrupts() {
    use semulith_core::privilege::{csr_read, csr_write};
    // §8.4: software 3, timer 7, external 11.
    for (cause, way) in [
        (3, vec![(0x0200_0000, 1)]),
        (7, vec![(MTIMECMP, 0), (MTIMECMP + 4, 0)]),
        (
            11,
            vec![(PLIC + 32, 1), (PLIC + 0x2000, 1 << 8), (GPIO + 0x30, 1)],
        ),
    ] {
        let mut bench = Bench::started();
        bench.quiet();
        bench.store(MTIMECMP, 0xFFFF_FFFF);
        bench.store(MTIMECMP + 4, 0xFFFF_FFFF);
        bench.at(DTIM + 0x80, &[HERE]);
        bench.at(DTIM, &[NOP, NOP, HERE]);
        csr_write(&mut bench.hart, 0x305, DTIM + 0x80).unwrap();
        csr_write(&mut bench.hart, 0x304, 0x888).unwrap();
        csr_write(&mut bench.hart, 0x300, 8).unwrap();
        bench.steps(2);
        assert_eq!(bench.hart.pc(), DTIM + 8, "nothing yet");
        for (addr, value) in way {
            bench.store(addr, value);
        }
        bench.steps(2);
        let found = csr_read(&bench.hart, 0x342).unwrap();
        assert_eq!(found, 1 << 31 | cause);
        assert_eq!(csr_read(&bench.hart, 0x341).unwrap(), DTIM + 8);
    }
}

// ---- the clocks -------------------------------------------------------------------------------------------------------

#[test]
fn the_timer_counts_the_slow_clock() {
    let mut bench = Bench::started();
    assert_eq!(bench.chip.hfclk(), Some(FAST));
    let from = bench.load(MTIME);
    bench.steps(APART - 1);
    assert_eq!(bench.load(MTIME), from);
    bench.steps(1);
    assert_eq!(bench.load(MTIME), from + 1);
    bench.steps(10 * APART);
    assert_eq!(bench.load(MTIME), from + 11);
}

#[test]
fn a_part_of_a_cycle_of_the_slow_clock_is_not_lost() {
    // 80 MHz by 7, and 32 kHz: a cycle of the slow clock is 357.14 of the fast one, and 21 of them are 7,500.
    let mut bench = Bench::started();
    bench.store(HFROSCCFG, 1 << 30 | 6);
    assert_eq!(bench.chip.hfclk(), Some(11_428_571));
    let from = bench.load(MTIME);
    bench.steps(7_499);
    assert_eq!(bench.load(MTIME), from + 20);
    bench.steps(2);
    assert_eq!(bench.load(MTIME), from + 21);
}

#[test]
fn a_new_frequency_keeps_the_part_of_a_slow_cycle_that_has_passed() {
    let mut bench = Bench::started();
    // The crystal of 8 MHz runs beside the ring oscillator, and then takes its place through the bypassed PLL.
    bench.store(HFXOSCCFG, 1 << 30);
    let from = bench.load(MTIME);
    bench.steps(APART / 5);
    bench.store(PLLCFG, 1 << 18 | 1 << 17 | 1 << 16);
    assert_eq!(bench.chip.hfclk(), Some(FAST / 2));
    // Four fifths of a cycle of the slow clock are left, at half the frequency.
    let left = APART / 2 * 4 / 5;
    bench.steps(left - 1);
    assert_eq!(bench.load(MTIME), from);
    bench.steps(1);
    assert_eq!(bench.load(MTIME), from + 1);
    bench.steps(APART / 2);
    assert_eq!(bench.load(MTIME), from + 2);
}

#[test]
fn a_core_whose_clock_stands_still_waits_for_the_watchdog() {
    let mut bench = Bench::started();
    bench.quiet();
    bench.store_with(WDOGKEY, WDOGCMP, 100);
    bench.store_with(WDOGKEY, WDOGCOUNT, 0);
    bench.store_with(WDOGKEY, WDOGCFG, 1 << 12 | 1 << 8);
    // `sw x0, 0(x6)`: the program switches off the oscillator that it runs on.
    bench.at(DTIM, &[0x0003_2023, HERE]);
    bench.hart.write_x(6, HFROSCCFG);
    bench.steps(1);
    assert_eq!(bench.chip.hfclk(), None);
    assert!(!bench.chip.runs());
    let (fast, slow) = bench.chip.cycles();
    bench.steps(50);
    assert_eq!(bench.chip.cycles(), (fast, slow + 50));
    assert_eq!(bench.hart.pc(), DTIM + 4, "it does nothing");
    bench.until("the watchdog bites", |b| b.chip.runs());
    assert_eq!(bench.hart.pc(), 0x1004);
    assert_eq!(bench.chip.hfclk(), Some(FAST));
}

// ---- resets and sleep --------------------------------------------------------------------------------------------------

/// Something in every part: a word in each memory, a register of each device, and one that power alone takes away.
const PLACES: [(u64, u32); 12] = [
    (0x0200_0000, 1),
    (PLIC + 0x20, 5),
    (0x1001_0028, 0x77),
    (GPIO + 0x0C, 0x55),
    (0x1001_3018, 99),
    (0x1002_3018, 98),
    (0x1001_4000, 9),
    (0x1002_4000, 8),
    (0x1003_4000, 7),
    (0x1001_5020, 0x21),
    (0x1002_5020, 0x22),
    (0x1003_5020, 0x23),
];

fn filled() -> (Bench, Vec<u32>) {
    let mut fresh = Bench::started();
    let after_a_reset = PLACES.map(|(addr, _)| fresh.load(addr)).to_vec();
    let mut bench = Bench::started();
    bench.quiet();
    for (addr, value) in PLACES {
        bench.store(addr, value);
        assert_eq!(bench.load(addr), value, "{addr:#x}");
    }
    bench.store(HFXOSCCFG, 0);
    bench.store(MTIMECMP, 0x1234);
    bench.store(DTIM + 0x20, 0xDDDD);
    bench.store(ITIM + 0x20, 0x1111);
    bench.store(BACKUP, 0xBACC);
    (bench, after_a_reset)
}

fn devices_are_reset(bench: &mut Bench, after_a_reset: &[u32]) {
    for ((addr, value), fresh) in PLACES.iter().zip(after_a_reset) {
        assert_ne!(value, fresh, "{addr:#x}: a poor example");
        assert_eq!(bench.load(*addr), *fresh, "{addr:#x}");
    }
    assert_eq!(bench.load(HFXOSCCFG) >> 30 & 1, 1);
    assert_eq!(bench.hart.pc(), 0x1004);
    // §9.3: "The mtimecmp registers are not reset."
    assert_eq!(bench.load(MTIMECMP), 0x1234);
}

#[test]
fn the_reset_pin_resets_all_but_the_memories() {
    let (mut bench, fresh) = filled();
    bench.chip.press_reset();
    assert!(!bench.chip.runs());
    assert_eq!(bench.until("the core runs", |b| b.chip.runs()), WAKES);
    devices_are_reset(&mut bench, &fresh);
    // Table 5 of chapter 15: the cause stands in the two bits at 8.
    assert_eq!(bench.load(PMUCAUSE) >> 8 & 3, 1);
    assert_eq!(bench.load(DTIM + 0x20), 0xDDDD);
    assert_eq!(bench.load(ITIM + 0x20), 0x1111);
    assert_eq!(bench.load(BACKUP), 0xBACC);
}

#[test]
fn a_device_that_still_asks_after_a_reset_is_heard() {
    // The counter of time is in the domain that stays, and the controller has forgotten everything.
    let mut bench = Bench::started();
    bench.quiet();
    bench.store(RTCCMP, 0);
    bench.steps(1);
    assert_eq!(bench.asking(), 1 << 2);
    bench.store(PLIC + 0x2000, 1 << 2);
    assert!(bench.chip.inputs().machine_external);
    bench.chip.press_reset();
    bench.until("the core runs", |b| b.chip.runs());
    assert!(!bench.chip.inputs().machine_external);
    assert_eq!(bench.asking() & 1 << 2, 1 << 2);
}

#[test]
fn the_watchdog_resets_the_same() {
    let (mut bench, fresh) = filled();
    bench.store_with(WDOGKEY, WDOGCMP, 3);
    bench.store_with(WDOGKEY, WDOGCOUNT, 0);
    bench.store_with(WDOGKEY, WDOGCFG, 1 << 12 | 1 << 8);
    bench.until("the watchdog bites", |b| !b.chip.runs());
    bench.until("the core runs", |b| b.chip.runs());
    devices_are_reset(&mut bench, &fresh);
    assert_eq!(bench.load(PMUCAUSE) >> 8 & 3, 2);
    assert_eq!(bench.load(DTIM + 0x20), 0xDDDD);
}

#[test]
fn sleep_takes_the_memories_and_an_alarm_ends_it() {
    let (mut bench, fresh) = filled();
    bench.store(RTCCMP, 5_000);
    bench.store(RTCCFG, 1 << 12);
    bench.store_with(PMUKEY, PMUIE, 0b0010);
    bench.store_with(PMUKEY, PMUSLEEP, 0);
    bench.until("the core sleeps", |b| !b.chip.runs());
    let (_, asleep) = bench.chip.cycles();
    bench.until("the alarm", |b| b.chip.runs());
    assert!(
        bench.chip.cycles().1 - asleep > 4_000,
        "not before its time"
    );
    devices_are_reset(&mut bench, &fresh);
    assert_eq!(bench.load(PMUCAUSE) & 3, 1, "the counter of time");
    assert_eq!(bench.load(DTIM + 0x20), !(DTIM as u32 + 0x20));
    assert_eq!(bench.load(ITIM + 0x20), !(ITIM as u32 + 0x20));
    assert_eq!(bench.load(BACKUP), 0xBACC, "the domain that is always on");
}

#[test]
fn the_wake_pin_ends_a_sleep() {
    let mut bench = Bench::started();
    bench.quiet();
    bench.store_with(PMUKEY, PMUIE, 0b0100);
    bench.store_with(PMUKEY, PMUSLEEP, 0);
    bench.until("the core sleeps", |b| !b.chip.runs());
    bench.steps(5_000);
    assert!(!bench.chip.runs());
    bench.chip.press_wakeup(true);
    bench.until("the pin", |b| b.chip.runs());
    assert_eq!(bench.load(PMUCAUSE) & 3, 2, "the pin");
}

// ---- the pins -----------------------------------------------------------------------------------------------------------

#[test]
fn a_character_leaves_only_through_a_pin_that_is_given_to_the_port() {
    for (port, uart, pin) in [(0, UARTS[0], 17), (1, UARTS[1], 18)] {
        let mut bench = Bench::started();
        bench.store(uart + 0x18, 19);
        bench.store(uart + 0x08, 1);
        bench.store(uart, b'a'.into());
        bench.steps(300);
        assert!(bench.table.heard.is_empty(), "the pin is not the port's");
        bench.store(IOF_EN, 1 << pin);
        bench.store(uart, b'b'.into());
        // It begins with the next cycle: a start bit, eight of the character, and a stop bit of 20 cycles each.
        bench.steps(200);
        assert!(bench.table.heard.is_empty(), "not whole");
        bench.steps(1);
        let whole = Character {
            port,
            byte: b'b',
            bit: 20,
            hz: FAST,
        };
        assert_eq!(bench.table.heard, [whole]);
        // The same pin given to the other function is no way out.
        bench.store(IOF_SEL, 1 << pin);
        bench.store(uart, b'c'.into());
        bench.steps(300);
        assert_eq!(bench.table.heard, [whole]);
    }
}

#[test]
fn a_character_arrives_only_through_a_pin_that_is_given_to_the_port() {
    const EMPTY: u32 = 1 << 31;
    let mut bench = Bench::started();
    bench.table.says = [b'x', b'y'].into();
    bench.steps(10);
    bench.store(UARTS[0] + 0x0C, 1);
    bench.steps(10);
    assert_eq!(bench.load(UARTS[0] + 4), EMPTY, "the pin is not the port's");
    bench.store(UARTS[0] + 0x0C, 0);
    bench.store(IOF_EN, 1 << 16);
    bench.steps(10);
    assert_eq!(bench.load(UARTS[0] + 4), EMPTY, "the port does not listen");
    assert_eq!(bench.table.says.len(), 2, "nothing is lost");
    bench.store(UARTS[0] + 0x0C, 1);
    bench.steps(10);
    let read = [0; 3].map(|_| bench.load(UARTS[0] + 4));
    assert_eq!(read, [b'x'.into(), b'y'.into(), EMPTY]);
}

/// The level that the chip drives `pin` to, if it drives it.
fn level(bench: &Bench, pin: u32) -> Option<bool> {
    let Control { pins, value } = bench.table.ours;
    (pins >> pin & 1 != 0).then_some(value >> pin & 1 != 0)
}

#[test]
fn each_modulator_moves_its_own_pins() {
    // Table 53, second function.
    let pins = [[0, 1, 2, 3], [20, 19, 21, 22], [10, 11, 12, 13]];
    for (pwm, pins) in PWMS.into_iter().zip(pins) {
        for (which, pin) in (0..).zip(pins) {
            let mut bench = Bench::started();
            bench.quiet();
            bench.store(pwm + 0x20 + 4 * which, 0);
            bench.store(IOF_EN, u32::MAX);
            bench.store(IOF_SEL, u32::MAX);
            bench.store(pwm, 1 << 12);
            bench.steps(3);
            for other in (0..32).filter(|n| 0x0078_3C0F_u32 >> n & 1 != 0) {
                assert_eq!(level(&bench, other), Some(other == pin), "{pin}, {other}");
            }
        }
    }
}

#[test]
fn the_serial_interfaces_have_their_select_and_clock_pins() {
    // Table 53, first function. A clock that rests high has polarity 1 (bit 1 of `sckmode`).
    let mut bench = Bench::started();
    bench.store(IOF_EN, u32::MAX);
    let mut place = |spi: u64, offset: u64, value: u32, pin: u32| {
        bench.steps(1);
        let before = level(&bench, pin);
        bench.store(spi + offset, value);
        bench.steps(1);
        (before, level(&bench, pin))
    };
    let (high, low) = (Some(true), Some(false));
    for (which, pin) in [2, 8, 9, 10].into_iter().enumerate() {
        assert_eq!(place(SPIS[1], 0x14, 0xF & !(1 << which), pin), (high, low));
        assert_eq!(place(SPIS[1], 0x14, 0xF, pin), (low, high));
    }
    assert_eq!(place(SPIS[1], 0x04, 0b10, 5), (low, high));
    assert_eq!(place(SPIS[2], 0x14, 0, 26), (high, low));
    assert_eq!(place(SPIS[2], 0x04, 0b10, 29), (low, high));
}

#[test]
fn the_pins_that_the_ports_own_rest_high() {
    let mut bench = Bench::started();
    bench.steps(1);
    assert_eq!([17, 18].map(|pin| level(&bench, pin)), [None, None]);
    bench.store(IOF_EN, 0b11 << 17);
    bench.steps(1);
    assert_eq!([17, 18].map(|pin| level(&bench, pin)), [Some(true); 2]);
}

#[test]
fn a_program_reads_what_the_outside_drives() {
    let mut bench = Bench::started();
    bench.store(GPIO + 0x04, 0b110);
    bench.table.drives = Control {
        pins: 0b111,
        value: 0b011,
    };
    bench.steps(1);
    assert_eq!(
        bench.load(GPIO),
        0b010,
        "pin 0 lets nothing in, pin 2 is low"
    );
}

// ---- the devices get their time ------------------------------------------------------------------------------------------

#[test]
fn a_program_talks_to_the_flash_memory() {
    // Enable writing, then read the status, with the interface under the program's control (`fctrl` 0).
    let mut bench = Bench::started();
    let spi = SPIS[0];
    bench.store(spi + 0x60, 0);
    // Frames of 8 bits whose answers are kept: after a reset this interface keeps none.
    bench.store(spi + 0x40, 8 << 16);
    let mut say = |frames: &[u32]| -> Vec<u32> {
        bench.store(spi + 0x18, 2);
        let answers = frames.iter().map(|frame| {
            bench.store(spi + 0x48, *frame);
            bench.steps(100);
            bench.load(spi + 0x4C)
        });
        let answers = answers.collect();
        bench.store(spi + 0x18, 0);
        bench.steps(1);
        answers
    };
    assert_eq!(say(&[0x05, 0])[1], 0);
    say(&[0x06]);
    assert_eq!(say(&[0x05, 0])[1], 0b10, "writing is enabled");
}

#[test]
fn what_is_around_the_chip_gets_the_time_of_the_clock_that_runs() {
    let mut bench = Bench::started();
    let passes = |bench: &mut Bench, steps: u64| {
        bench.table.passed.clear();
        bench.steps(steps);
        bench
            .table
            .passed
            .iter()
            .map(|(hz, count)| (*hz, *count))
            .collect::<Vec<_>>()
    };
    assert_eq!(passes(&mut bench, 700), [(FAST, 700)]);
    bench.quiet();
    bench.store_with(PMUKEY, PMUSLEEP, 0);
    bench.until("the core sleeps", |b| !b.chip.runs());
    assert_eq!(passes(&mut bench, 300), [(SLOW, 300)]);
    // Without a clock there is no time.
    let mut bench = Bench::started();
    bench.store(LFROSCCFG, 0);
    bench.store(HFXOSCCFG, 0);
    bench.store(PLLCFG, 0b111 << 16);
    bench.steps(1);
    assert_eq!(passes(&mut bench, 300), []);
}

#[test]
fn nothing_answers_at_the_other_serial_interfaces() {
    for spi in &SPIS[1..] {
        let mut bench = Bench::started();
        bench.store(spi + 0x48, 0xA5);
        assert_eq!(bench.load(spi + 0x4C), 1 << 31, "not yet");
        bench.steps(200);
        assert_eq!(bench.load(spi + 0x4C), 0, "a line without a pull-up");
    }
}

#[test]
fn a_queue_of_a_serial_interface_holds_what_the_maker_says() {
    for spi in SPIS {
        let mut bench = Bench::started();
        let mut count = 0;
        while bench.load(spi + 0x48) >> 31 == 0 {
            bench.store(spi + 0x48, 0);
            count += 1;
        }
        assert_eq!(count, 8);
    }
}

#[test]
fn a_program_writes_a_bit_that_stays() {
    // §12.6: 20 microseconds for the voltages, and a pulse of 50.
    let otp = 0x1001_0000;
    for (settles, pulse, is_written) in [(320, 800, true), (300, 800, false), (320, 780, false)] {
        let mut bench = Bench::started();
        bench.store(otp, 1);
        for (register, value) in [(0x28, 100), (0x2C, 1 << 3), (0x18, 4), (0x1C, 0), (0x24, 0)] {
            bench.store(otp + register, value);
        }
        bench.steps(settles);
        bench.store(otp + 0x04, 1);
        bench.steps(pulse);
        bench.store(otp + 0x04, 0);
        bench.store(otp, 0);
        let expected = if is_written { 1 << 3 } else { 0 };
        assert_eq!(bench.load(0x2_0000 + 400), expected, "{settles} {pulse}");
        // It outlasts a reset.
        bench.chip.press_reset();
        bench.until("the core runs", |b| b.chip.runs());
        assert_eq!(bench.load(0x2_0000 + 400), expected);
    }
}

// ---- when nothing more can happen ----------------------------------------------------------------------------------------

const LFROSCCFG: u64 = 0x1000_0070;
const CSR_MIE: u16 = 0x304;
const CSR_MSTATUS: u16 = 0x300;

impl Bench {
    /// The core runs, and the power unit's program has ended too, five of whose eight steps come after that.
    fn awake() -> Self {
        let mut bench = Self::started();
        assert!(!bench.rests());
        bench.steps(5 * APART);
        bench
    }

    fn rests(&mut self) -> bool {
        self.chip.rests(&mut self.hart)
    }

    fn csr(&mut self, address: u16, value: u64) {
        let index = self.hart.csr_index(address).unwrap();
        self.hart.csr_write_raw(index, value);
    }
}

#[test]
fn a_core_that_listens_to_nothing_rests() {
    let mut bench = Bench::awake();
    // The timer's time has not come yet.
    bench.store(MTIMECMP + 4, 1);
    assert!(bench.rests());
    // Globally on, and none of the three enabled.
    bench.csr(CSR_MSTATUS, 1 << 3);
    assert!(bench.rests());
    for (enabled, comes) in [(1 << 7, true), (1 << 11, true), (1 << 3, false)] {
        bench.csr(CSR_MIE, enabled);
        assert_eq!(!bench.rests(), comes, "{enabled:#x}");
    }
    // The program itself has asked for a software interrupt.
    bench.store(0x0200_0000, 1);
    assert!(!bench.rests());
    bench.csr(CSR_MSTATUS, 0);
    assert!(bench.rests(), "one that does not wait takes none");
}

#[test]
fn a_character_that_leaves_is_waited_for() {
    let mut bench = Bench::awake();
    bench.store(UARTS[1] + 0x08, 1);
    bench.store(UARTS[1], 0x55);
    bench.steps(1);
    assert!(!bench.rests());
    // Ten bits of four cycles each.
    bench.steps(40);
    assert!(bench.rests());
}

#[test]
fn a_chip_that_starts_or_goes_to_sleep_does_not_rest() {
    let mut bench = Bench::powered(0);
    assert!(!bench.rests());
    let mut bench = Bench::awake();
    bench.store_with(PMUKEY, PMUIE, 0b100);
    bench.store_with(PMUKEY, PMUSLEEP, 0);
    assert!(!bench.rests(), "it wants to sleep");
    bench.until("the core stops", |b| !b.chip.runs());
    assert!(!bench.rests(), "the program of the power unit goes on");
    bench.steps(600);
    assert!(!bench.chip.runs() && bench.rests());
    bench.chip.press_wakeup(true);
    assert!(!bench.rests());
    // A pin that nobody listens to, and interrupts that the core would listen to.
    let mut bench = Bench::awake();
    bench.store_with(PMUKEY, PMUIE, 0);
    bench.store_with(PMUKEY, PMUSLEEP, 0);
    bench.until("the core stops", |b| !b.chip.runs());
    bench.steps(600);
    bench.chip.press_wakeup(true);
    bench.csr(CSR_MSTATUS, 1 << 3);
    bench.csr(CSR_MIE, 1 << 7 | 1 << 11);
    assert!(bench.rests());
}

#[test]
fn a_counter_that_can_wake_the_chip_is_waited_for() {
    for (counts, compare, event, wakes) in [
        (true, 5_000, 0b010, true),
        (true, 5_000, 0b100, false),
        (false, 5_000, 0b010, false),
        (false, 0, 0b100, false),
        (false, 0, 0b010, true),
    ] {
        let mut bench = Bench::awake();
        bench.store(RTCCMP, compare);
        bench.store(RTCCFG, u32::from(counts) << 12);
        bench.store_with(PMUKEY, PMUIE, event);
        bench.store_with(PMUKEY, PMUSLEEP, 0);
        bench.until("the core stops", |b| !b.chip.runs());
        if wakes {
            // One whose time has come wakes the chip in the first cycle of its sleep.
            while !bench.chip.runs() {
                assert!(!bench.rests(), "{counts} {compare}");
                bench.steps(1);
            }
            continue;
        }
        bench.steps(600);
        assert!(bench.rests(), "{counts} {compare} {event:#b}");
        bench.steps(6_000);
        assert!(!bench.chip.runs(), "{counts} {compare} {event:#b}");
    }
}

#[test]
fn a_watchdog_that_can_bite_is_waited_for() {
    let (resets, always, awake) = (1 << 8, 1 << 12, 1 << 13);
    for (config, rests) in [
        (resets | always, false),
        (resets | awake, false),
        (always, true),
        (awake, true),
        (resets, true),
    ] {
        let mut bench = Bench::awake();
        bench.store_with(WDOGKEY, WDOGCMP, 100);
        bench.store_with(WDOGKEY, WDOGCFG, config);
        assert_eq!(bench.rests(), rests, "{config:#x}");
        // Asleep: only one that always counts goes on.
        bench.store_with(PMUKEY, PMUIE, 0);
        bench.store_with(PMUKEY, PMUSLEEP, 0);
        bench.until("the core stops", |b| !b.chip.runs());
        bench.store_with(WDOGKEY, WDOGCOUNT, 0);
        bench.steps(60);
        let bites = config == resets | always;
        bench.until("it sleeps, or not", |b| {
            b.chip.aon.outputs() == 0x3C0 || b.chip.cycles().1 > 2_000
        });
        bench.steps(1);
        assert_eq!(!bench.rests(), bites, "{config:#x}, asleep");
    }
    // One that does not count, and that has reached its compare value.
    let mut bench = Bench::awake();
    bench.store_with(WDOGKEY, WDOGCMP, 100);
    bench.store_with(WDOGKEY, WDOGCOUNT, 100);
    bench.store_with(WDOGKEY, WDOGCFG, resets);
    assert!(!bench.rests());
}

#[test]
fn a_chip_without_any_clock_stands_still_until_a_reset() {
    let mut bench = Bench::awake();
    bench.store(RTCCFG, 1 << 12);
    bench.store_with(WDOGKEY, WDOGCMP, 10);
    bench.store_with(WDOGKEY, WDOGCFG, 1 << 12 | 1 << 8);
    bench.store(LFROSCCFG, 0);
    assert!(bench.rests(), "the watchdog has no clock");
    // The PLL is passed by, and what it takes is the crystal's oscillator, which is off.
    bench.store(HFXOSCCFG, 0);
    bench.store(PLLCFG, 0b111 << 16);
    bench.steps(1);
    assert!(!bench.chip.runs());
    let before = bench.chip.cycles();
    bench.steps(1_000);
    assert_eq!(bench.chip.cycles(), before);
    assert!(bench.rests());
    bench.chip.press_reset();
    assert!(!bench.rests());
    bench.until("the core runs", |b| b.chip.runs());
}
