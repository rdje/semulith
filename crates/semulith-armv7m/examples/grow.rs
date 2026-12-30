//! Grows a random program while it runs, for a comparison with another simulator: `grow SEED STEPS KIND IMAGE`.
//!
//! Wherever the processor comes to memory without code, a random encoding is put there. It stays if the instruction has a meaning and does
//! nothing that the two simulators may do differently; otherwise the next one is tried. So every program is as long as wanted, and every
//! encoding comes as often as any other. The registers before each step go to the standard output, one line each, and the program from
//! address 0 on goes into the file IMAGE at the end.
//!
//! KIND is `plain` for instructions, and `system` for programs that also write the registers of the processor, raise interrupts, change
//! privilege and run into faults on purpose. `float` and `float-system` are the same for a processor with the floating-point unit; every other
//! instruction is then one for the unit, and a line has FPSCR and S0 to S31 at its end.
use semulith_armv7m::definition::{Pattern, PATTERNS};
use semulith_armv7m::{Options, Processor, Step};
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};
use std::collections::VecDeque;
use std::io::Write;

/// The memory at 0 holds code, the one at 0x2000_0000 data. QEMU's mps2-an386 has 4 MiB in each place.
const CODE: u32 = 0x4_0000;
const DATA: u32 = 0x1_0000;
const RAM: u32 = 0x2000_0000;
/// Exception n begins at HANDLERS + 0x400 n.
const HANDLERS: u32 = 0x1000;

struct Random(u64);

impl Random {
    fn word(&mut self) -> u32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }

    fn below(&mut self, n: usize) -> usize {
        ((u64::from(self.word()) * n as u64) >> 32) as usize
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    /// Something was read or written where the two simulators have different things, or code was written.
    foreign: bool,
    fetches: u32,
    loads: u32,
    stores: u32,
    /// The accesses to the addresses of single bits, and whether one of them was smaller than a word.
    bits: u32,
    small: bool,
}

struct World {
    code: Vec<u8>,
    data: Vec<u8>,
    is_code: Vec<bool>,
    /// The bytes that this step changed, with their old values.
    old: Vec<(usize, u8)>,
    seen: Seen,
}

impl World {
    fn half(&self, addr: u32) -> u32 {
        let at = addr as usize;
        self.code
            .get(at..at + 2)
            .map_or(0, |b| u32::from(b[0]) | u32::from(b[1]) << 8)
    }

    fn has_code(&self, addr: u32) -> bool {
        self.is_code
            .get(addr as usize / 2)
            .copied()
            .unwrap_or(false)
    }

    fn put_half(&mut self, addr: u32, half: u32) {
        let at = addr as usize;
        self.code[at..at + 2].copy_from_slice(&(half as u16).to_le_bytes());
        self.is_code[at / 2] = true;
    }

    fn take_back(&mut self) {
        while let Some((at, byte)) = self.old.pop() {
            self.data[at] = byte;
        }
    }
}

impl Environment for World {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let lost = Err(BoundaryError::Target(Failure::AccessFault));
        if let Request::Load { width, addr } | Request::Store { width, addr, .. } = request {
            if addr >> 25 == 0x11 {
                // Only a trial comes here: see `is_between_bits`.
                self.seen.bits += 1;
                self.seen.small |= width.bytes() < 4;
                return Ok(match request {
                    Request::Load { .. } => Response::Load(0),
                    _ => Response::StoreDone,
                });
            }
        }
        match request {
            Request::FetchParcel { addr } if addr < u64::from(CODE) => {
                self.seen.fetches += 1;
                Ok(Response::FetchParcel(self.half(addr as u32) as u16))
            }
            Request::FetchParcel { .. } => {
                self.seen.foreign = true;
                Err(BoundaryError::Target(Failure::AccessFault))
            }
            Request::Load { width, addr } => {
                self.seen.loads += 1;
                let bytes = width.bytes() as usize;
                let place = match addr {
                    0..=0x3_FFFF => self.code.get(addr as usize..addr as usize + bytes),
                    0x2000_0000..=0x2000_FFFF => {
                        let at = addr as usize - RAM as usize;
                        self.data.get(at..at + bytes)
                    }
                    0x6000_0000..=0xDFFF_FFFF => return lost,
                    _ => None,
                };
                let Some(place) = place else {
                    self.seen.foreign = true;
                    return Ok(Response::Load(0));
                };
                // Code that is not there yet would be read as something else later.
                let grows = addr < u64::from(CODE)
                    && (0..bytes as u32).any(|i| !self.has_code(addr as u32 + i));
                let value = place.iter().rev().fold(0, |v, b| v << 8 | u64::from(*b));
                self.seen.foreign |= grows && addr >= 0x400;
                Ok(Response::Load(value))
            }
            Request::Store { width, addr, data } => {
                self.seen.stores += 1;
                if (0x6000_0000..=0xDFFF_FFFF).contains(&addr) {
                    return lost;
                }
                let bytes = match width {
                    AccessWidth::B => 1,
                    AccessWidth::H => 2,
                    _ => 4,
                };
                let at = (addr as usize).wrapping_sub(RAM as usize);
                if at >= DATA as usize {
                    self.seen.foreign = true;
                    return Ok(Response::StoreDone);
                }
                for i in 0..bytes {
                    self.old.push((at + i, self.data[at + i]));
                    self.data[at + i] = (data >> (8 * i)) as u8;
                }
                Ok(Response::StoreDone)
            }
            _ => unreachable!("an Armv7-M processor does not ask {request:?}"),
        }
    }
}

/// An encoding of this row: its fixed bits, what "should be", and the rest at random.
fn encode(row: &Pattern, random: &mut Random) -> u32 {
    let (mut op, mut left) = (0, if row.wide { 32 } else { 16 });
    for token in row.diagram.split_whitespace().filter(|t| *t != "/") {
        if let Some((_, width)) = token.split_once(':') {
            let width: u32 = width.parse().expect("a width");
            left -= width;
            op |= (random.word() & (u32::MAX >> (32 - width))) << left;
        } else {
            for bit in token.chars().filter(|c| matches!(c, '0' | '1')) {
                left -= 1;
                op |= u32::from(bit == '1') << left;
            }
        }
    }
    assert_eq!(left, 0, "{row:?}");
    op
}

/// `MOVW` or `MOVT`: 16 bits into a register.
fn half_word(register: u32, value: u32, top: bool) -> u32 {
    let op = if top { 0xF2C0_0000 } else { 0xF240_0000 };
    op | (value >> 12 & 15) << 16
        | (value >> 11 & 1) << 26
        | (value >> 8 & 7) << 12
        | register << 8
        | value & 0xFF
}

/// A word into a register.
fn constant(register: u32, value: u32) -> [u32; 2] {
    [
        half_word(register, value & 0xFFFF, false),
        half_word(register, value >> 16, true),
    ]
}

/// The registers of the processor that both simulators have, with the bits that a program here may set.
const REGISTERS: [(u32, u32); 24] = [
    (0xE000_E100, 0xFFFF_FFFF),
    (0xE000_E180, 0xFFFF_FFFF),
    (0xE000_E200, 0x8421_1248),
    (0xE000_E280, 0xFFFF_FFFF),
    (0xE000_E400, 0xFFFF_FFFF),
    (0xE000_E404, 0xFFFF_FFFF),
    (0xE000_E408, 0xFFFF_FFFF),
    (0xE000_E41C, 0xFFFF_FFFF),
    (0xE000_ED04, 0x9E00_0000),
    (0xE000_ED04, 0x1800_0000),
    (0xE000_ED0C, 0x0000_0700),
    (0xE000_ED14, 0x0000_0318),
    (0xE000_ED18, 0x00FF_FFFF),
    (0xE000_ED1C, 0xFF00_0000),
    (0xE000_ED20, 0xFFFF_00FF),
    (0xE000_ED24, 0x0007_0000),
    (0xE000_ED24, 0x0007_0000),
    (0xE000_ED28, 0xFFFF_FFFF),
    (0xE000_ED2C, 0xFFFF_FFFF),
    (0xE000_ED94, 0x0000_0007),
    (0xE000_EF00, 0x0000_001F),
    (0xE000_E400, 0xFFFF_FFFF),
    (0xE000_E404, 0xFFFF_FFFF),
    (0xE000_ED0C, 0x0000_0700),
];

/// The registers of the floating-point unit: CPACR, FPCCR, FPCAR, FPDSCR, MVFR0 and MVFR1.
const FLOAT_REGISTERS: [(u32, u32); 6] = [
    (0xE000_ED88, 0x00F0_0000),
    (0xE000_EF34, 0xC000_0000),
    (0xE000_EF38, 0xFFFF_FFFF),
    (0xE000_EF3C, 0xFFFF_FFFF),
    (0xE000_EF40, 0xFFFF_FFFF),
    (0xE000_EF44, 0xFFFF_FFFF),
];

/// Whether an instruction is one for the floating-point unit.
fn is_float(op: u32) -> bool {
    op >> 26 == 0b11_1011 && op >> 9 & 7 == 0b101
}

/// A number of single precision, more often a special one than chance would give: a zero, a small one without a leading 1, one at the edge of
/// the largest, an infinity, a NaN of each kind, one near 1, one at the edge of the whole numbers, two halves with such exponents, or any.
fn number(random: &mut Random) -> u32 {
    let any = random.word();
    let sign = any & 0x8000_0000;
    match random.below(11) {
        0 => sign,
        1 => sign | any & 0x007F_FFFF >> random.below(20),
        2 => sign | 0x0080_0000 | any & 0x0100_0007,
        3 => sign | 0x7F7F_FFFF,
        4 => sign | 0x7F80_0000,
        5 => any | 0x7F80_0000,
        6 => sign | 0x3F80_0000 | any & 0x0040_0003,
        7 => sign | (0x3EFF_FFF8 + (random.below(34) as u32) * 0x0080_0000 + any % 0x10),
        8 => any & 0x007F_00FF, // small whole numbers
        9 => any & 0x83FF_83FF | [0, 0x7C00_7C00, 0x0400_7800, 0x7C00_0400][random.below(4)],
        _ => any,
    }
}

struct Grower {
    random: Random,
    world: World,
    cpu: Processor,
    system: bool,
    /// The instructions for the floating-point unit, if the processor has one.
    floats: Vec<&'static Pattern>,
    /// What LR held when each exception began that has not ended.
    returns: Vec<u32>,
    /// Whether the registers that wait belong to a program without privilege.
    waits_for_user: bool,
    /// SHCSR.USGFAULTENA, and what it was when registers began to wait.
    has_usage: bool,
    names_usage: bool,
    /// The region that the registers of the protection unit show, and which regions leave out parts of a page.
    region: usize,
    leaves_out: [bool; 8],
    /// Whether the protection unit is on.
    is_guarded: bool,
    /// Whether the next instruction is the first one for the unit in a new context.
    begins: bool,
    /// Instructions that come next, whatever they do.
    planned: VecDeque<u32>,
    /// CCR.STKALIGN.
    aligns: bool,
    /// Where the last load-exclusive read, if nothing was written since.
    exclusive: Option<(u32, u32)>,
    /// A breakpoint has made a HardFault, and HFSR still says so.
    broke: bool,
    /// The marks for a valid address that CFSR lost because the other one came. QEMU has them still.
    lost: u32,
}

impl Grower {
    fn plan(&mut self) {
        let random = &mut self.random;
        let register = |random: &mut Random| random.below(13) as u32;
        let handler = self.cpu.handler();
        let (a, b) = (register(random), register(random));
        if handler && random.one_in(12) {
            // The end of an exception, as the processor can have begun it; now and then a wrong one.
            let values = [0xFFFF_FFF1, 0xFFFF_FFF9, 0xFFFF_FFFD];
            let main = match self.returns.last() {
                Some(&value) if !self.floats.is_empty() => value,
                _ => 0xFFFF_FFF1 | if random.one_in(2) { 8 } else { 0 },
            };
            let value = if random.one_in(10) {
                values[random.below(3)]
            } else {
                main
            };
            if !random.one_in(3) {
                // The program goes on behind the instruction that failed.
                self.planned.extend([0x9806, 0x3002, 0xF020_0001, 0x9006]);
            }
            self.planned.extend(constant(14, value));
            self.planned.push_back(0x4770);
        } else if !self.floats.is_empty() && random.one_in(4) {
            // A number for one of the registers S0 to S31, or how to work: rounding, NaNs, small numbers, halves.
            if random.one_in(4) {
                self.planned
                    .extend(constant(a, random.word() & 0xF7C0_009F));
                self.planned.push_back(0xEEE1_0A10 | a << 12);
            } else if random.one_in(5) {
                // A list, upwards or downwards from an address where there is room.
                let (first, up) = (random.below(32) as u32, random.one_in(2));
                let count = 1 + random.below(32 - first as usize) as u32;
                let form = if up {
                    0xEC80_0A00 | (random.word() & 1) << 21
                } else {
                    0xED20_0A00
                };
                let double = random.word() & 1;
                let register = if double == 1 {
                    first >> 1 << 12
                } else {
                    first >> 1 << 12 | (first & 1) << 22
                };
                self.planned
                    .extend(constant(a, RAM + 0x300 + 4 * (random.word() % 0x40)));
                self.planned.push_back(
                    form | (random.word() & 1) << 20 | a << 16 | register | double << 8 | count,
                );
            } else {
                let single = random.below(32) as u32;
                self.planned.extend(constant(a, number(random)));
                self.planned
                    .push_back(0xEE00_0A10 | (single >> 1) << 16 | (single & 1) << 7 | a << 12);
            }
        } else if self.system && random.one_in(8) {
            let (mut addr, mut bits) = REGISTERS[random.below(REGISTERS.len())];
            if !self.floats.is_empty() && random.one_in(3) {
                (addr, bits) = FLOAT_REGISTERS[random.below(FLOAT_REGISTERS.len())];
            }
            let mut value = random.word() & bits;
            if addr & 0xFFF == 0xD88 {
                // For nobody, for programs with privilege, for all.
                value = [0, 0x0050_0000, 0x00F0_0000, 0x00F0_0000][random.below(4)];
            }
            if addr & 0xFFF == 0xD0C {
                value |= 0x05FA_0000;
            }
            if addr & 0xFFF == 0xD94 && value & 1 == 0 {
                value = 0;
            }
            if a != b && random.one_in(3) {
                self.plan_region(a, b);
            } else if a != b {
                self.planned.extend(constant(a, addr));
                if addr & 0xFFF == 0xD24 {
                    // The lower half says which exceptions are active: it stays.
                    self.planned.push_back(0xF8D0_0000 | a << 16 | b << 12);
                    self.planned.push_back(half_word(b, value >> 16, true));
                } else {
                    self.planned.extend(constant(b, value));
                }
                self.planned.push_back(0xF8C0_0000 | a << 16 | b << 12);
                self.planned.push_back(0xF8D0_0000 | a << 16 | b << 12);
                // No other instruction shall find the address there.
                self.planned.push_back(half_word(a, 0, true));
            }
        } else if self.system && random.one_in(8) {
            // MSR and MRS of one register: the flags, the process stack, PRIMASK, BASEPRI by its two names, FAULTMASK, CONTROL.
            let numbers = [0, 9, 16, 16, 17, 17, 18, 18, 19, 19, 19, 20];
            let number = numbers[random.below(numbers.len())];
            let value = match number {
                0 => random.word() & 0xF80F_0000,
                9 => RAM + 0x4000 + 4 * (random.word() % 0x400),
                20 => {
                    let bits = if random.one_in(6) { 3 } else { 2 };
                    random.word()
                        & if self.floats.is_empty() {
                            bits
                        } else {
                            bits | 4
                        }
                }
                _ => random.word() & 0xFF,
            };
            let mask = if number == 0 {
                1 + random.below(3) as u32
            } else {
                2
            };
            self.planned.extend(constant(a, value));
            self.planned
                .push_back(0xF380_8000 | a << 16 | mask << 10 | number);
            self.planned.push_back(0xF3EF_8000 | b << 8 | number);
        } else if random.one_in(8) {
            // All flags from a register, because nothing else clears Q; and a number at the edge of a half or a byte, where a sum stops.
            let edges = [
                0x7FFF_FFFF,
                0x8000_0000,
                0x8000_7FFF,
                0x7FFF_8000,
                0x807F_FF01,
                0x8000_8000,
            ];
            self.planned
                .extend(constant(a, random.word() & 0xF80F_0000));
            self.planned.push_back(0xF380_8C00 | a << 16);
            self.planned.extend(constant(b, edges[random.below(6)]));
        } else if random.one_in(6) {
            // An address in the first kilobyte of data, now and then one where nothing is.
            let mut value = RAM + 0x200 + random.word() % 0x200;
            if random.one_in(2) {
                value &= !3;
            }
            if self.system && random.one_in(30) {
                value += 0x4000_0000;
            }
            if random.one_in(12) {
                value = 0x2200_0000 + 4 * (random.word() % 0x2000);
            }
            self.planned.extend(constant(a, value));
        }
        let sp = self.cpu.r(13);
        if !(RAM + 0x1000..RAM + 0xF000).contains(&sp) {
            self.planned.clear();
            self.planned
                .extend(constant(a, RAM + 0x4000 + 0x4000 * u32::from(!handler)));
            self.planned.push_back(0x4685 | a << 3);
        }
    }

    /// A region of the protection unit, whose base fits its size. It is off while its base changes.
    fn plan_region(&mut self, a: u32, b: u32) {
        let random = &mut self.random;
        // 32 bytes to 4 GiB; parts only from 256 bytes on.
        let size = 4 + random.below(28) as u32;
        let mut attributes = random.word() & 0x1707_FF01 | size << 1;
        if size < 7 || size < 14 && random.one_in(2) {
            attributes &= !0xFF00;
        }
        let place =
            [0, RAM, 0x4000_0000, random.word()][random.below(4)] + random.word() % 0x1_0000;
        let base = (u64::from(place) >> (size + 1) << (size + 1)) as u32;
        let (region, pair) = (random.below(8) as u32, 8 * random.below(4) as u32);
        let has_number = random.one_in(2);
        let store = |offset: u32| 0xF8C0_0000 | a << 16 | b << 12 | offset;
        let load = |offset: u32| 0xF8D0_0000 | a << 16 | b << 12 | offset;
        self.planned.extend(constant(a, 0xE000_ED90));
        self.planned.extend(constant(b, region));
        self.planned.push_back(store(0x08));
        self.planned.extend(constant(b, 0));
        self.planned.push_back(store(0x10));
        let base = if has_number {
            base | 0x10 | region
        } else {
            base
        };
        self.planned.extend(constant(b, base));
        self.planned.push_back(store(0x0C + pair));
        self.planned.push_back(load(0x0C));
        self.planned.extend(constant(b, attributes));
        self.planned.push_back(store(0x10 + pair));
        self.planned.push_back(load(0x10));
        self.planned.push_back(load(0x08));
        self.planned.push_back(half_word(a, 0, true));
    }

    /// The bits of the next instruction to try, and whether they were planned.
    fn next(&mut self, is_narrow: bool) -> (u32, bool) {
        if self.planned.is_empty() && !self.cpu.xpsr() & 0x0600_FC00 == 0x0600_FC00 {
            self.plan();
        }
        if let Some(&op) = self.planned.front() {
            return (op, true);
        }
        loop {
            let row = if self.floats.is_empty() || self.random.one_in(2) {
                &PATTERNS[self.random.below(PATTERNS.len())]
            } else {
                self.floats[self.random.below(self.floats.len())]
            };
            let is_unwanted = match row.name {
                "bkpt" | "udf-1" | "udf-2" | "svc" | "coprocessor-1" | "coprocessor-2"
                | "coprocessor-none-1" | "coprocessor-none-2" => {
                    !(self.system && self.random.one_in(6))
                }
                _ => false,
            };
            let is_too_long = is_narrow && row.wide;
            if !is_unwanted && !is_too_long {
                let op = encode(row, &mut self.random);
                if !self.is_unlike(op) {
                    return (op, false);
                }
            }
        }
    }

    /// Whether an instruction is another one for QEMU, as the processor stands.
    fn is_unlike(&self, op: u32) -> bool {
        // A hint about a halfword is undefined there. The manual calls it "Unallocated memory hint, treat as NOP" (table A5-19).
        let is_hint = op & 0xFF70_F000 == 0xF830_F000;
        // It does not wait.
        let is_wait =
            matches!(op, 0xBF20 | 0xBF30) || matches!(op & 0xFFF0_D7FF, 0xF3A0_8002 | 0xF3A0_8003);
        // IT inside a block has no meaning. If the condition does not hold, it is nothing here, and a new block there.
        let is_block = op >> 8 == 0xBF && op & 0xF != 0 && self.cpu.xpsr() & 0x0600_FC00 != 0;
        // These two are instructions for a coprocessor there. The manual's table has none here (table A5-30).
        let is_gap = op & 0xEFE0_0000 == 0xEC00_0000;
        // Without the unit here, every such instruction is a fault here and none there.
        let is_missing = self.floats.is_empty() && is_float(op);
        is_hint || is_wait || is_block || is_gap || is_missing
    }

    /// Whether the next step reads or writes between two addresses of single bits, which has no meaning by the processor's manual. The step is
    /// tried on a processor that does not know such addresses.
    fn is_between_bits(&mut self, op: u32) -> bool {
        let mut trial = self.cpu.clone();
        trial.options.bit_band = false;
        self.world.seen = Seen::default();
        self.world.old.clear();
        let step = trial.step(&mut self.world).expect("the contract");
        self.world.take_back();
        // QEMU does not split the two words of LDRD and STRD, nor those of a double register, and its single bits then answer with a fault.
        let is_pair = op & 0xFE40_0000 == 0xE840_0000 || is_float(op) && op & 0x100 != 0;
        // Whether the program begins to use the floating-point unit here: before an exception too, if the instruction then failed.
        let used =
            trial.uses_float() || step != Step::Instruction && trial.r(14) >> 4 == 0x0FFF_FFFE;
        self.begins = is_float(op) && !self.cpu.uses_float() && used;
        self.world.seen.bits > 1 && (self.world.seen.small || is_pair)
    }

    /// The registers from which a load or a store can make its address; 0 if there is none.
    fn addresses(cpu: &Processor, op: u32) -> [u32; 2] {
        let of = |shift: u32, bits: u32| cpu.r(op >> shift & bits);
        match (op >> 12, op >> 25) {
            (5, _) => [of(3, 7), of(6, 7)],
            (6..=8, _) => [of(3, 7), 0],
            (0xC, _) => [of(8, 7), 0],
            // LDM and the like, the coprocessor's and the floating-point unit's, and the single ones.
            (_, 0b111_0100 | 0b111_0110) => [of(16, 15), 0],
            (_, 0b111_1100) => [of(16, 15), of(0, 15)],
            _ => [0, 0],
        }
    }

    /// The address from which `LDR` with 32 bits reads a word.
    fn loads_from(cpu: &Processor, op: u32) -> u32 {
        let base = cpu.r(op >> 16 & 15);
        let small = op & 0xFF;
        match op {
            _ if op >> 16 & 15 == 15 => op, // relative to a multiple of 4
            _ if op & 0x0080_0000 != 0 => base.wrapping_add(op & 0xFFF),
            _ if op & 0x0800 == 0 => base.wrapping_add(cpu.r(op & 15) << (op >> 4 & 3)),
            _ if op & 0x0400 == 0 => base, // the number is added afterwards
            _ if op & 0x0200 == 0 => base.wrapping_sub(small),
            _ => base.wrapping_add(small),
        }
    }

    /// A byte of the code, or of the data as it was before the step that was just made.
    fn byte_before(&self, address: u32) -> u8 {
        // A stack pointer of 0 shows the table of vectors.
        if let Some(&byte) = self.world.code.get(address as usize) {
            return byte;
        }
        let place = address.wrapping_sub(RAM) as usize;
        let old = self
            .world
            .old
            .iter()
            .find(|(at, _)| *at == place)
            .map(|(_, byte)| *byte);
        old.or(self.world.data.get(place).copied()).unwrap_or(0)
    }

    /// The first instruction for the unit in a new context takes the ways to work from FPDSCR. The manual changes only these bits of FPSCR
    /// (`ExecuteFPCheck`), and QEMU makes all others 0.
    fn begin_context(&mut self) {
        if self.begins {
            self.cpu.set_fpscr(self.cpu.fpscr() & 0x07C0_0000);
        }
    }

    /// If registers waited, the step has first written them, FPSCR as the last of 17 words. That is the one from before `begin_context`.
    fn repair_saved_status(&mut self, before: &Processor) {
        if self.begins && before.waits_to_save() && self.world.old.len() >= 68 {
            for (i, byte) in before.fpscr().to_le_bytes().into_iter().enumerate() {
                let (at, _) = self.world.old[64 + i];
                self.world.data[at] = byte;
            }
        }
    }

    /// Whether the step that was just made is one that can be compared; `before` is the processor before it.
    fn fits(&mut self, before: &Processor, op: u32, step: Step, planned: bool) -> bool {
        let seen = self.world.seen;
        let cpu = &self.cpu;
        if seen.foreign || cpu.unpredictable() != before.unpredictable() || cpu.locked_up() {
            return false;
        }
        let (pc, sp) = (cpu.pc(), cpu.r(13));
        if !(0x400..CODE - 0x40).contains(&pc) || !(RAM + 0x800..RAM + DATA).contains(&sp) {
            return false;
        }
        // If the protection unit forbids only the second half of an instruction, QEMU does not notice it.
        if op >> 16 != 0 && seen.fetches == 1 && matches!(step, Step::Exception(_)) {
            return false;
        }
        let (of, from) = (before.r(op >> 12 & 15), before.r(op >> 16 & 15));
        // A plan that an exception interrupts leaves the address of one of the processor's registers behind. Only what was planned for it may
        // reach it: QEMU keeps reserved bits that read 0 here, and has other values that say what the processor can do.
        let is_planned =
            matches!(op & 0xFFF0_0FFF, 0xF8C0_0000 | 0xF8D0_0000) || from == 0xE000_ED90;
        if !is_planned
            && Self::addresses(before, op)
                .into_iter()
                .any(|addr| addr >> 12 == 0xE_000E)
        {
            return false;
        }
        // BX in an exception's program, if it was fetched:
        let target = before.r(op >> 3 & 15);
        let is_return =
            seen.fetches > 0 && before.handler() && op & 0xFF87 == 0x4700 && target >> 28 == 0xF;
        // QEMU undoes the alignment of the stack that a frame speaks of even if CCR.STKALIGN is 0.
        if !self.aligns && is_return {
            let sp = before.stacks()[(target >> 2 & 1) as usize];
            if self.byte_before(sp.wrapping_add(0x1D)) & 2 != 0 {
                return false;
            }
        }
        // A return that is refused begins the UsageFault, and what is more urgent begins then (`ExceptionReturn`, §B1.5.8). QEMU begins with the
        // most urgent one at once, by the whole priority: also with one of the same group.
        if let (true, Step::Exception(begun)) = (is_return, step) {
            let is_before = |n: u8| (cpu.priority_of(n), n) < (cpu.priority_of(begun), begun);
            if cpu.next_exception().is_some() || cpu.pending().iter().any(is_before) {
                return false;
            }
        }
        // A frame on the process stack can speak of an exception's program, although the return goes to a thread. For the fault that follows,
        // QEMU puts a frame on the main stack. By the manual the processor uses the process stack by then (`ExceptionReturn`, §B1.5.8).
        if matches!(step, Step::Exception(_)) && before.handler() && cpu.r(14) & 0xF == 0xD {
            let status = before.stacks()[1].wrapping_add(0x1C);
            if self.byte_before(status) != 0 || self.byte_before(status + 1) & 1 != 0 {
                return false;
            }
        }
        // A frame whose exception does not fit the mode goes back to the stack, with the rights of the mode to which the return went (`PushStack`
        // and `FindPriv`, §B1.5.8 and §B2.3.3). QEMU goes by the exception. The two differ if CONTROL takes the privilege away.
        if matches!(step, Step::Exception(_))
            && before.handler()
            && seen.loads >= 8
            && before.special(20) & 1 != 0
        {
            let to_thread = cpu.r(14) & 8 != 0;
            let status = before.stacks()[(cpu.r(14) >> 2 & 1) as usize].wrapping_add(0x1C);
            let of_thread = self.byte_before(status) == 0 && self.byte_before(status + 1) & 1 == 0;
            if to_thread != of_thread {
                return false;
            }
        }
        if op & 0xFFF0_0FFF == 0xF8C0_0000 && from == 0xE000_ED14 && before.privileged() {
            self.aligns = of & 0x200 != 0;
        }
        // QEMU sets FAULTMASK there too: "This means HardFault and NMI handlers cannot set FAULTMASK to 1" (§B1.4.3).
        let sets_faultmask = op & 0xFFF0_FFFF == 0xF380_8813 && from & 1 != 0
            || op & 0xFFF9 == 0xB671 && op >> 16 == 0;
        if matches!(before.xpsr() & 0x1FF, 2 | 3) && sets_faultmask {
            return false;
        }
        // QEMU's processor has the bit for floating-point registers too.
        if self.floats.is_empty() && op & 0xFFF0_FFFF == 0xF380_8814 && from & 4 != 0 {
            return false;
        }
        // If the frame of an exception cannot be written and that fault is as urgent as the exception, QEMU begins with the lower number, which
        // is the fault's. By the manual the exception begins, for the fault is not more urgent (`DerivedLateArrival`, §B1.5.11).
        if let Step::Exception(number) = step {
            let is_before =
                |fault| (cpu.priority_of(fault), fault) < (cpu.priority_of(number), number);
            if [4, 5, 6]
                .into_iter()
                .any(|fault| cpu.pending().has(fault) && is_before(fault))
            {
                return false;
            }
        }
        // A frame can give the processor any exception number. At the return from one that its machine does not have, QEMU stops itself.
        if cpu.xpsr() & 0x1FF >= 16 + 32 {
            return false;
        }
        if matches!(step, Step::Exception(_)) && !planned {
            // Few faults, or nothing else would happen.
            let is_fault = cpu.handler() && before.pending() == cpu.pending();
            if is_fault && !(self.system && self.random.one_in(20)) {
                return false;
            }
        }
        // `LDR` to the program counter from an address that is not a multiple of 4 is UNPREDICTABLE (§A7.7.43 to §A7.7.45).
        if op & 0xFF70_F000 == 0xF850_F000 && Self::loads_from(before, op) & 3 != 0 {
            return false;
        }
        // Without the Thumb bit no instruction runs, and that is an INVSTATE. QEMU first looks whether the address is a multiple of 4, and
        // whether anything may be fetched there. For the address of a return the manual leaves the order of these two faults open (§B1.5.8).
        if cpu.xpsr() >> 24 & 1 == 0 && (pc & 2 != 0 || self.is_guarded) {
            return false;
        }
        // HFSR says DEBUGEVT after a breakpoint that became a HardFault (§B1.5.14). QEMU says FORCED.
        if op & 0xFFFF_FF00 == 0xBE00 && matches!(step, Step::Exception(3)) {
            self.broke = true;
        } else if op & 0xFFF0_0FFF == 0xF8C0_0000 && from == 0xE000_ED2C && before.privileged() {
            self.broke &= of >> 30 != 3;
        } else if op & 0xFFF0_0FFF == 0xF8D0_0000 && from == 0xE000_ED2C && self.broke {
            return false;
        }
        // This processor has one register for the address of a fault, and either MMARVALID or BFARVALID (Cortex-M4 manual, §4.1). QEMU has two.
        if op & 0xFFF0_0FFF == 0xF8D0_0000 && from == 0xE000_ED28 && self.lost != 0 {
            return false;
        }
        let is_cleared =
            op & 0xFFF0_0FFF == 0xF8C0_0000 && from == 0xE000_ED28 && before.privileged();
        let cleared = if is_cleared { of } else { 0 };
        self.lost = (self.lost | before.faults() & 0x8080) & !cleared & !cpu.faults();
        // A return with a frame that has floating-point registers, to a program that may not use the unit. QEMU finds that before it reads the
        // frame, the manual's pseudocode in the middle of it (`PopStack`, §B1.5.8), and it leaves the order open.
        if is_return && target & 0x10 == 0 && !before.waits_to_save() {
            let has_privilege = target & 8 == 0 || before.special(20) & 1 == 0;
            if !matches!((before.float_access(), has_privilege), (3, _) | (1, true)) {
                return false;
            }
        }
        // If the second half of that frame cannot be read, that ends the return (`PopStack`). QEMU goes on, and begins the fault from there.
        if is_return
            && target & 0x10 == 0
            && !before.waits_to_save()
            && matches!(step, Step::Exception(_))
            && (8..26).contains(&seen.loads)
        {
            return false;
        }
        // QEMU also asks whether the program whose registers wait may use the unit. The manual asks only for the addresses (`PreserveFPState`).
        if before.waits_to_save()
            && self.waits_for_user
            && is_float(op)
            && before.float_access() == 1
        {
            return false;
        }
        // QEMU says in FPCCR also whether a UsageFault could have begun, in bit 10. This processor has no such bit (`UpdateFPCCR`, §B1.5.6).
        if op & 0xFFF0_0FFF == 0xF8C0_0000 && from == 0xE000_ED24 && before.privileged() {
            self.has_usage = of >> 18 & 1 != 0;
        }
        if op & 0xFFF0_0FFF == 0xF8D0_0000 && from == 0xE000_EF34 && self.names_usage {
            return false;
        }
        // Where a region leaves out a part of a page and the processor has been there, QEMU takes the rest of the page to be like it
        // (`get_phys_addr_pmsav7`): what the region forbids is then allowed.
        let number = if let Step::Exception(number) = step {
            number
        } else {
            0
        };
        let is_refused = number != 0 && cpu.faults() & 0xFF & !before.faults() != 0;
        if self.leaves_out.contains(&true) && (is_refused || matches!(number, 3 | 4)) {
            return false;
        }
        if op & 0xFFF0_0FFF == 0xF8C0_0000 && from == 0xE000_ED94 && before.privileged() {
            self.is_guarded = of & 1 != 0;
        }
        if op & 0xFFF0_0000 == 0xF8C0_0000 && from == 0xE000_ED90 && before.privileged() {
            // A region that the unit does not have is UNPREDICTABLE (§B3.5.7). Code that runs again with other values can name one.
            let named = match op & 0xFFF {
                0x08 => of & 0xFF,
                0x0C | 0x14 | 0x1C | 0x24 if of & 0x10 != 0 => of & 0xF,
                _ => 0,
            };
            if named >= 8 {
                return false;
            }
            match op & 0xFFF {
                0x08 => self.region = of as usize % 8,
                0x0C | 0x14 | 0x1C | 0x24 if of & 0x10 != 0 => self.region = of as usize % 8,
                0x10 | 0x18 | 0x20 | 0x28 => {
                    let (is_on, size, left_out) = (of & 1 != 0, of >> 1 & 0x1F, of >> 8 & 0xFF);
                    self.leaves_out[self.region] =
                        is_on && (7..14).contains(&size) && !matches!(left_out, 0 | 0xFF);
                }
                _ => {}
            }
        }
        if cpu.waits_to_save() && !before.waits_to_save() {
            self.waits_for_user = !before.privileged();
            self.names_usage = self.has_usage;
        }
        if is_return {
            self.returns.pop();
        }
        if let Step::Exception(_) = step {
            self.returns.push(cpu.r(14));
            if cpu.r(14) >> 4 & 1 == 0 {
                // QEMU does not align the frame of a program that has used the unit if CCR.STKALIGN is 0. The manual does (`PushStack`).
                if !self.aligns && before.r(13) & 4 != 0 {
                    return false;
                }
                // What S0 to S15 and FPSCR hold after they were saved is UNKNOWN: here what they held, in QEMU 0 if they were to be saved at
                // once and the program may use the unit. Nothing is saved if one exception follows another; but a frame that was read and
                // does not fit goes back.
                let frame = if before.waits_to_save() { 9 } else { 26 };
                let follows = is_return && seen.loads < frame;
                let may = matches!(
                    (cpu.float_access(), before.privileged()),
                    (3, _) | (1, true)
                );
                if !cpu.waits_to_save() && !follows && may {
                    (0..16).for_each(|n| self.cpu.set_s(n, 0));
                    self.cpu.set_fpscr(0);
                }
            }
        }
        // QEMU remembers the address and the value of a load-exclusive.
        let is_store = op & 0xFFF0_0000 == 0xE840_0000 || op & 0xFFF0_00C0 == 0xE8C0_0040;
        let is_load = op & 0xFFF0_0000 == 0xE850_0000 || op & 0xFFF0_00C0 == 0xE8D0_0040;
        if is_store || is_load {
            let size = if op & 0x0080_0000 == 0 {
                4
            } else {
                1 << (op >> 4 & 3)
            };
            let offset = if op & 0x0080_0000 == 0 {
                4 * (op & 0xFF)
            } else {
                0
            };
            let place = Some((before.r(op >> 16 & 15).wrapping_add(offset), size));
            if is_store && place != self.exclusive {
                return false;
            }
            // In the block of an IT it can be left out.
            self.exclusive = if is_load && step == Step::Instruction && seen.loads > 0 {
                place
            } else {
                None
            };
        } else if seen.stores > 0 || step != Step::Instruction {
            self.exclusive = None;
        }
        true
    }

    /// One step: with the code that is there, or with new code. `None` if the program must end here.
    fn step(&mut self) -> Option<Step> {
        let pc = self.cpu.pc();
        let before = self.cpu.clone();
        let runs = self.cpu.next_exception().is_none();
        if !runs || self.world.has_code(pc) {
            let op = self.world.half(pc) << 16 | self.world.half(pc + 2);
            let op = if op >> 27 > 0x1C { op } else { op >> 16 };
            if runs {
                if self.is_unlike(op) || self.is_between_bits(op) {
                    return None;
                }
                self.begin_context();
            }
            // Behind an instruction of 32 bits that begins in the middle of another one, nothing may come later.
            if runs && op >> 16 != 0 {
                self.world.is_code[pc as usize / 2 + 1] = true;
            }
            self.world.seen = Seen::default();
            let step = self.cpu.step(&mut self.world).expect("the contract");
            self.repair_saved_status(&before);
            return self.fits(&before, op, step, true).then_some(step);
        }
        for _ in 0..4000 {
            let (op, planned) = self.next(self.world.has_code(pc + 2));
            let wide = op >> 16 != 0;
            if wide && self.world.has_code(pc + 2) {
                self.planned.clear();
                continue;
            }
            let first = if wide { op >> 16 } else { op };
            self.world.put_half(pc, first);
            if wide {
                self.world.put_half(pc + 2, op & 0xFFFF);
            }
            let is_between = self.is_between_bits(op);
            self.begin_context();
            self.world.seen = Seen::default();
            let step = self.cpu.step(&mut self.world).expect("the contract");
            self.repair_saved_status(&before);
            if !is_between && self.fits(&before, op, step, planned) {
                if planned {
                    self.planned.pop_front();
                }
                return Some(step);
            }
            self.world.take_back();
            self.cpu = before.clone();
            self.world.is_code[pc as usize / 2] = false;
            if wide {
                self.world.is_code[pc as usize / 2 + 1] = false;
            }
            self.planned.clear();
        }
        None
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args[1].parse().expect("a seed");
    let steps: u64 = args[2].parse().expect("the number of steps");
    let mut world = World {
        code: vec![0; CODE as usize],
        data: vec![0; DATA as usize],
        is_code: vec![false; CODE as usize / 2],
        old: Vec::new(),
        seen: Seen::default(),
    };
    let mut table = vec![RAM + 0x8000, 0x401];
    table.extend((2..48).map(|n| HANDLERS + 0x400 * n + 1));
    for (i, word) in (0..).zip(table) {
        world.put_half(4 * i, word & 0xFFFF);
        world.put_half(4 * i + 2, word >> 16);
    }
    // QEMU's mps2-an386 has 32 interrupts.
    let options = Options {
        interrupts: 32,
        ..if args[3].starts_with("float") {
            Options::CORTEX_M4F
        } else {
            Options::CORTEX_M4
        }
    };
    let mut planned = VecDeque::from([0xF380_8C00]);
    let mut floats = Vec::new();
    if options.float {
        // CPACR: everyone may use the unit.
        planned.extend(constant(0, 0xE000_ED88));
        planned.extend(constant(1, 0x00F0_0000));
        planned.extend([0xF8C0_1000, half_word(0, 0, true)]);
        let mut any = Random(1);
        floats.extend(
            PATTERNS
                .iter()
                .filter(|row| row.wide && is_float(encode(row, &mut any))),
        );
    }
    let mut cpu = Processor::new(options);
    cpu.reset(&mut world).expect("the contract");
    let random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut grower = Grower {
        random,
        world,
        cpu,
        system: args[3].ends_with("system"),
        floats,
        returns: Vec::new(),
        waits_for_user: false,
        has_usage: false,
        names_usage: false,
        region: 0,
        leaves_out: [false; 8],
        is_guarded: false,
        begins: false,
        // The flags after a reset are UNKNOWN by the manual, so a program begins with `MSR APSR_nzcvqg, r0`.
        planned,
        aligns: true,
        exclusive: None,
        broke: false,
        lost: 0,
    };
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for _ in 0..steps {
        let cpu = &grower.cpu;
        let registers: Vec<String> = (0..15).map(|n| format!("{:08x}", cpu.r(n))).collect();
        let line = format!(
            "{} {:08x} {:08x}",
            registers.join(" "),
            cpu.pc(),
            cpu.xpsr()
        );
        let singles: String = (0..32).map(|n| format!(" {:08x}", cpu.s(n))).collect();
        let float = if options.float {
            format!(" {:08x}{singles}", cpu.fpscr())
        } else {
            String::new()
        };
        let begins = cpu.next_exception().is_some();
        let pc = cpu.pc();
        if grower.step().is_none() {
            break;
        }
        // From a state with one of these marks no instruction runs: an exception begins, or there was none that could be fetched.
        let (first, second) = (grower.world.half(pc), grower.world.half(pc + 2));
        let halves = if first >> 11 > 0x1C { 2 } else { 1 };
        let mark = match grower.world.seen.fetches {
            _ if begins => "~ ",
            fetched if fetched < halves => "? ",
            _ => "",
        };
        writeln!(out, "{mark}{line} {first:04x}{second:04x}{float}").expect("output");
    }
    std::fs::write(&args[4], &grower.world.code).expect("the image");
}
