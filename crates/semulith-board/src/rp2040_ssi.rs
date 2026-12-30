//! The interface of the RP2040 to its flash memory (data sheet, §4.10), unit `rp2040-ssi-lab-v0`: a configuration of
//! the Synopsys `DW_apb_ssi`, version 4.01a.
//!
//! A program reaches the flash memory in two ways. It can write frames into a queue and take the answers out of
//! another one, as with any serial interface: the boot ROM does so. Or it reads an address, and the block makes the
//! whole transfer of it: [`Ssi::fetch`] is that way, through which programs run from the flash memory.
//!
//! What hangs on the lines is a [`Wires`]. A frame of up to 32 bits passes in pieces of up to 8, the highest bits
//! first. [`Ssi::advance`] lets cycles of `clk_sys` pass.
//!
//! The data sheet leaves these points open. A board that composes the block answers each in its `board.sexp`; until
//! one does, the model does this:
//!
//! - `ALIAS-READ`, `ACCESS-OTHER`, `RESERVED`: as [`crate::rp2040_bus`] says. [`Ssi::off_map`] counts.
//! - `RESERVED-BITS`: they read 0 and ignore writes.
//! - `LOCKED`: while the block is on, a write to a register that describes the transfers is ignored, and counted.
//! - `BAUD-ODD`: the lowest bit of the divider is kept, and counts as 0.
//! - `START`: a transfer begins with the next edge of a clock that runs from when the block was turned on, and its
//!   first bit takes the clock after that.
//! - `STOP-EARLY`: when the block is turned off a transfer ends at once, and its last frame is lost.
//! - `SELECT-LATER`: a transfer goes on if the memory is deselected meanwhile.
//! - `TOGGLE`: the select pin goes up and down again between two frames, and no time passes.
//! - `IDLE-LEVEL`: the line is low while nothing is sent.
//! - `SHORT-FRAME`: a frame of fewer than 4 bits is one of so many.
//! - `OFF-WRITE`: a word that is written while the block is off is lost, and counted.
//! - `OFF-READ`: a read of the data while it is off is one of an empty queue.
//! - `LEVEL-HIGH`: a level that the queues cannot reach is compared all the same.
//! - `STATUS-RESET`: the flags of the empty queues are set after a reset too.
//! - `EMPTY-OFF`: the transmit queue interrupts only while the block is on.
//! - `CLEAR-VALUE`: a register that clears an interrupt reads 1 if there was one.
//! - `CLEAR-ALL`: `ICR` clears the four that stay, and not the two that follow the queues.
//! - `FULL-DUPLEX`: with two or four lines the first transfer mode is the second, and the third is the fourth.
//! - `ADDRESS-WORDS`: the first word of an address has its highest bits, and only the lowest bits of all count.
//! - `LANES-RESERVED`: the fourth code for the lines of instruction and address is the third.
//! - `OTHER-FORMATS`: with another protocol than SPI, or eight lines, nothing begins, and it is counted.
//! - `DOUBLE-RATE`, `SAMPLE-DELAY`, `MICROWIRE`: these bits hold what is written, and do nothing.
//! - `LOOPBACK`: the receiver hears what is sent.
//! - `FETCH-TIME`: a fetch takes one clock more than its bits, and first waits for a transfer that is under way.
//! - `FETCH-OFF`: there is no answer while the block is off or its clock does not run.
//! - `FETCH-COMMAND`: an instruction of 4 or 16 bits has the lowest bits of the command, or zeros above it.
//! - `FETCH-FRAME`: the bytes of a shorter frame stand at the upper end of the word, and the others are 0.
//! - `DMA-LEVEL`: a burst is asked for from `DMARDLR` words on, and not from one more.
use crate::rp2040_bus::{Block, Change};
use crate::spi::{Frame, Wires};
use std::collections::VecDeque;

/// Offset of the first register of controls: the size of a frame, its lines, and what a transfer does.
pub const CTRLR0: u64 = 0x00;
/// Of the number of frames to receive, less one.
pub const CTRLR1: u64 = 0x04;
/// Of the switch of the block.
pub const SSIENR: u64 = 0x08;
/// Of the controls of a protocol that the model does not have.
pub const MWCR: u64 = 0x0C;
/// Of the choice of the memory.
pub const SER: u64 = 0x10;
/// Of the cycles in a clock of the line.
pub const BAUDR: u64 = 0x14;
/// Of the level at which the transmit queue interrupts.
pub const TXFTLR: u64 = 0x18;
/// Of that of the receive queue.
pub const RXFTLR: u64 = 0x1C;
/// Of the number of words in the transmit queue.
pub const TXFLR: u64 = 0x20;
/// Of that in the receive queue.
pub const RXFLR: u64 = 0x24;
/// Of the flags.
pub const SR: u64 = 0x28;
/// Of the causes that interrupt.
pub const IMR: u64 = 0x2C;
/// Of the causes that there are and that interrupt.
pub const ISR: u64 = 0x30;
/// Of the causes that there are.
pub const RISR: u64 = 0x34;
/// Whose read clears the overflow of the transmit queue.
pub const TXOICR: u64 = 0x38;
/// That of the receive queue.
pub const RXOICR: u64 = 0x3C;
/// The read of an empty queue.
pub const RXUICR: u64 = 0x40;
/// The contention with another master.
pub const MSTICR: u64 = 0x44;
/// All that stay.
pub const ICR: u64 = 0x48;
/// Of the requests to the DMA controller.
pub const DMACR: u64 = 0x4C;
/// Of the level at which it is asked to write.
pub const DMATDLR: u64 = 0x50;
/// Of that at which it is asked to read.
pub const DMARDLR: u64 = 0x54;
/// Of a number that says what the block is.
pub const IDR: u64 = 0x58;
/// Of its version.
pub const SSI_VERSION_ID: u64 = 0x5C;
/// Of the first of 36 places of the data.
pub const DR0: u64 = 0x60;
const DR35: u64 = 0xEC;
/// Of a delay of the receiver, which has no effect here.
pub const RX_SAMPLE_DLY: u64 = 0xF0;
/// Of the shape of a transfer over two or four lines, and of a fetch.
pub const SPI_CTRLR0: u64 = 0xF4;
/// Of the edge on which data is driven, which has no effect here.
pub const TXD_DRIVE_EDGE: u64 = 0xF8;

// The fields of CTRLR0.
const CONTROLS: u32 = 0x017F_FFFF;
const SSTE: u32 = 1 << 24;
const SPI_FRF: u32 = 21;
const DFS_32: u32 = 16;
const SRL: u32 = 1 << 11;
const TMOD: u32 = 8;
const MODE: u32 = 6;
const SCPH: u32 = 1 << 6;
const FRF: u32 = 4;

// The fields of SPI_CTRLR0.
const SHAPE: u32 = 0xFF07_FB3F;
const XIP_CMD: u32 = 24;
const WAIT_CYCLES: u32 = 11;
const INST_L: u32 = 8;
const ADDR_L: u32 = 2;
const TRANS_TYPE: u32 = 0;
/// The bits of an instruction, by `INST_L`.
const INSTRUCTIONS: [u32; 4] = [0, 4, 8, 16];

// The flags.
const RFF: u32 = 1 << 4;
const RFNE: u32 = 1 << 3;
const TFE: u32 = 1 << 2;
const TFNF: u32 = 1 << 1;
const BUSY: u32 = 1;

// The causes of an interrupt.
const RXF: u32 = 1 << 4;
const RXO: u32 = 1 << 3;
const RXU: u32 = 1 << 2;
const TXO: u32 = 1 << 1;
const TXE: u32 = 1;
const CAUSES: u32 = 0x3F;

const TDMAE: u32 = 1 << 1;
const RDMAE: u32 = 1;

/// Room in each queue.
const DEPTH: usize = 16;

/// What the block asks the DMA controller for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Requests {
    /// To read one word.
    pub receive: bool,
    /// To read four.
    pub receive_burst: bool,
    /// To write one word.
    pub transmit: bool,
    /// To write four.
    pub transmit_burst: bool,
}

/// What a program did that had no effect. No register says so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Writes to the controls while the block was on.
    pub locked: u64,
    /// Words that found no room, or the block off.
    pub lost: u64,
    /// Transfers in a format that the model does not have.
    pub formats: u64,
}

/// What goes over the lines in one stretch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stretch {
    lanes: u32,
    bits: u32,
    /// What is sent, in the lowest bits. `None`: the lines are let go.
    sent: Option<u64>,
    /// The answer goes to the receive queue.
    is_heard: bool,
}

impl Stretch {
    const fn clocks(self) -> u32 {
        self.bits.div_ceil(self.lanes)
    }
}

/// How far a transfer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// The instruction comes next.
    Instruction,
    Address,
    Pause,
    /// Frames from the transmit queue.
    Sends,
    /// So many frames are still to be received.
    Receives(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Transfer {
    stage: Stage,
    now: Stretch,
    /// Clocks of it that are still to come.
    clocks: u32,
}

/// The interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ssi {
    controls: u32,
    count: u32,
    is_on: bool,
    microwire: u32,
    selects: u32,
    divider: u32,
    transmit_level: u32,
    receive_level: u32,
    enabled: u32,
    /// The causes that stay until they are cleared.
    raised: u32,
    dma: u32,
    dma_transmit: u32,
    dma_receive: u32,
    delay: u32,
    shape: u32,
    edge: u32,
    given: VecDeque<u32>,
    taken: VecDeque<u32>,
    transfer: Option<Transfer>,
    /// Cycles since the last clock of the line.
    phase: u64,
    /// The memory was told that it is selected.
    is_selected: bool,
    notes: Notes,
    off_map: u64,
}

impl Default for Ssi {
    fn default() -> Self {
        Self::new()
    }
}

impl Ssi {
    /// The block after a reset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            controls: 0,
            count: 0,
            is_on: false,
            microwire: 0,
            selects: 0,
            divider: 0,
            transmit_level: 0,
            receive_level: 0,
            enabled: 0,
            raised: 0,
            dma: 0,
            dma_transmit: 0,
            dma_receive: 4,
            delay: 0,
            shape: 3 << XIP_CMD,
            edge: 0,
            given: VecDeque::new(),
            taken: VecDeque::new(),
            transfer: None,
            phase: 0,
            is_selected: false,
            notes: Notes::default(),
            off_map: 0,
        }
    }

    /// A reset of the block. The memory hears of it with the next cycle.
    pub fn reset(&mut self) {
        *self = Self {
            is_selected: self.is_selected,
            notes: self.notes,
            off_map: self.off_map,
            ..Self::new()
        };
    }

    /// Let `cycles` cycles of `clk_sys` pass.
    pub fn advance(&mut self, cycles: u64, wires: &mut dyn Wires) {
        self.let_go(wires);
        let clock = self.clock();
        if clock == 0 {
            return;
        }
        self.phase += cycles;
        while self.phase >= clock {
            if self.transfer.is_none() && !self.may_begin() {
                self.phase %= clock;
                return;
            }
            self.phase -= clock;
            self.tick(wires);
        }
    }

    /// Read a word of the memory at `address`, as a bus access to the window of the flash memory does (§4.10.10.6). With it
    /// comes how many cycles the bus waits. `None` if the block gives no answer.
    pub fn fetch(&mut self, address: u32, wires: &mut dyn Wires) -> Option<(u32, u64)> {
        self.let_go(wires);
        let clock = self.clock();
        if clock == 0 || !self.has_format() {
            return None;
        }
        let mut cycles = 0;
        while self.transfer.is_some() {
            let step = clock - self.phase;
            self.advance(step, wires);
            cycles += step;
        }
        let command = u64::from(self.shape >> XIP_CMD);
        let (instruction, length) = (self.instruction(), self.address());
        let address = u64::from(address & 0xFF_FFFF);
        let address = if instruction == 0 {
            address << 8 | command
        } else {
            address
        };
        let [first, second] = self.lanes();
        self.select(self.selects != 0, wires);
        let mut clocks = 1;
        for (lanes, bits, sent) in [
            (first, instruction, Some(command)),
            (second, length, Some(address)),
            (self.width(), self.pause() * self.width(), None),
        ] {
            let part = Stretch {
                lanes,
                bits,
                sent,
                is_heard: false,
            };
            self.exchange(part, wires);
            clocks += part.clocks();
        }
        let data = Stretch {
            lanes: self.width(),
            bits: self.size(),
            sent: None,
            is_heard: true,
        };
        let word = self.exchange(data, wires);
        clocks += data.clocks();
        self.select(false, wires);
        Some((word.swap_bytes(), cycles + u64::from(clocks) * clock))
    }

    /// Whether the block requests its interrupt.
    #[must_use]
    pub fn is_requested(&self) -> bool {
        self.causes() & self.enabled != 0
    }

    /// What it asks the DMA controller for.
    #[must_use]
    pub fn requests(&self) -> Requests {
        let receives = self.is_on && self.dma & RDMAE != 0;
        let transmits = self.is_on && self.dma & TDMAE != 0;
        Requests {
            receive: receives && !self.taken.is_empty(),
            receive_burst: receives && self.taken.len() >= self.dma_receive as usize,
            transmit: transmits && self.given.len() < DEPTH,
            transmit_burst: transmits && self.given.len() <= self.dma_transmit as usize,
        }
    }

    /// What had no effect. A guest cannot see it.
    #[must_use]
    pub const fn notes(&self) -> Notes {
        self.notes
    }

    /// How many accesses have reached no register. A guest cannot see it.
    #[must_use]
    pub const fn off_map(&self) -> u64 {
        self.off_map
    }

    /// Cycles in a clock of the line. 0: it does not run.
    fn clock(&self) -> u64 {
        if self.is_on {
            u64::from(self.divider & !1)
        } else {
            0
        }
    }

    /// The bits of a frame.
    const fn size(&self) -> u32 {
        (self.controls >> DFS_32 & 0x1F) + 1
    }

    /// The lines on which data goes.
    const fn width(&self) -> u32 {
        1 << (self.controls >> SPI_FRF & 3)
    }

    /// Those of the instruction and of the address.
    const fn lanes(&self) -> [u32; 2] {
        match self.shape >> TRANS_TYPE & 3 {
            0 => [1, 1],
            1 => [1, self.width()],
            _ => [self.width(), self.width()],
        }
    }

    /// The bits of an instruction.
    const fn instruction(&self) -> u32 {
        INSTRUCTIONS[(self.shape >> INST_L & 3) as usize]
    }

    /// Those of an address.
    const fn address(&self) -> u32 {
        4 * (self.shape >> ADDR_L & 0xF)
    }

    /// The clocks between address and data.
    const fn pause(&self) -> u32 {
        self.shape >> WAIT_CYCLES & 0x1F
    }

    const fn has_format(&self) -> bool {
        self.controls >> FRF & 3 == 0 && self.width() <= 4
    }

    /// Whether what a transfer needs is there. With more than one line these are the instruction and the address.
    fn may_begin(&self) -> bool {
        let header = u32::from(self.instruction() > 0) + self.address().div_ceil(self.size());
        let needs = if self.width() == 1 { 1 } else { header.max(1) };
        self.selects != 0 && self.given.len() >= needs as usize
    }

    fn select(&mut self, is_selected: bool, wires: &mut dyn Wires) {
        self.is_selected = is_selected;
        wires.select(u32::from(!is_selected));
    }

    /// Deselect the memory if a transfer has been cut off.
    fn let_go(&mut self, wires: &mut dyn Wires) {
        if self.transfer.is_none() && self.is_selected {
            self.select(false, wires);
        }
    }

    /// A clock of the line.
    fn tick(&mut self, wires: &mut dyn Wires) {
        let next = if let Some(mut transfer) = self.transfer {
            transfer.clocks -= 1;
            if transfer.clocks > 0 {
                self.transfer = Some(transfer);
                return;
            }
            let word = self.exchange(transfer.now, wires);
            if transfer.now.is_heard {
                self.arrive(word);
            }
            let next = self.next(transfer.stage);
            let is_alone = self.controls & (SSTE | SCPH) == SSTE && self.width() == 1;
            if is_alone {
                // it goes low again below if another frame follows
                self.select(false, wires);
            }
            next
        } else {
            let first = self.first();
            self.next(first)
        };
        if next.is_some() != self.is_selected {
            self.select(next.is_some(), wires);
        }
        self.transfer = next.map(|(stage, now)| Transfer {
            stage,
            now,
            clocks: now.clocks(),
        });
    }

    /// With what a transfer begins.
    fn first(&mut self) -> Stage {
        if !self.has_format() {
            self.notes.formats += 1;
            self.given.clear();
            Stage::Sends
        } else if self.width() > 1 {
            if self.instruction() + self.address() == 0 && self.receives() {
                self.given.pop_front();
            }
            Stage::Instruction
        } else if self.controls >> TMOD & 3 == 2 {
            self.given.pop_front();
            Stage::Receives(self.count + 1)
        } else {
            Stage::Sends
        }
    }

    /// Whether a transfer ends with frames to receive.
    const fn receives(&self) -> bool {
        self.controls >> TMOD & 2 != 0
    }

    /// What goes over the lines next, and what comes after it. `None`: the transfer is over.
    fn next(&mut self, stage: Stage) -> Option<(Stage, Stretch)> {
        let [first, second] = self.lanes();
        match stage {
            Stage::Instruction if self.instruction() > 0 => {
                let sent = self.given.pop_front().map(u64::from);
                let bits = self.instruction();
                Some((
                    Stage::Address,
                    Stretch {
                        lanes: first,
                        bits,
                        sent,
                        is_heard: false,
                    },
                ))
            }
            Stage::Instruction => self.next(Stage::Address),
            Stage::Address if self.address() > 0 => {
                let (bits, size) = (self.address(), self.size());
                let words = bits.div_ceil(size);
                let address = (0..words).fold(0, |high, _| {
                    let word = self.given.pop_front().unwrap_or(0);
                    high << size | u64::from(word) & ((1 << size) - 1)
                });
                Some((
                    Stage::Pause,
                    Stretch {
                        lanes: second,
                        bits,
                        sent: Some(address),
                        is_heard: false,
                    },
                ))
            }
            Stage::Address => self.next(Stage::Pause),
            Stage::Pause if self.receives() => {
                let then = Stage::Receives(self.count + 1);
                let (lanes, bits) = (self.width(), self.pause() * self.width());
                if bits == 0 {
                    return self.next(then);
                }
                Some((
                    then,
                    Stretch {
                        lanes,
                        bits,
                        sent: None,
                        is_heard: false,
                    },
                ))
            }
            Stage::Pause => self.next(Stage::Sends),
            Stage::Sends => {
                let Some(word) = self.given.pop_front() else {
                    let then = Stage::Receives(self.count + 1);
                    let is_answered =
                        self.width() == 1 && self.controls >> TMOD & 3 == 3 && self.has_format();
                    return if is_answered { self.next(then) } else { None };
                };
                let is_heard = self.width() == 1 && self.controls >> TMOD & 3 == 0;
                let (lanes, bits) = (self.width(), self.size());
                Some((
                    stage,
                    Stretch {
                        lanes,
                        bits,
                        sent: Some(word.into()),
                        is_heard,
                    },
                ))
            }
            Stage::Receives(0) => None,
            Stage::Receives(frames) => {
                let (lanes, bits) = (self.width(), self.size());
                let sent = (lanes == 1).then_some(0);
                Some((
                    Stage::Receives(frames - 1),
                    Stretch {
                        lanes,
                        bits,
                        sent,
                        is_heard: true,
                    },
                ))
            }
        }
    }

    /// Send and hear a stretch, in pieces of up to 8 bits.
    fn exchange(&self, stretch: Stretch, wires: &mut dyn Wires) -> u32 {
        let mode = self.controls >> MODE & 3;
        let (mut left, mut heard) = (stretch.bits, 0_u32);
        while left > 0 {
            let bits = left.min(8);
            left -= bits;
            let sent = stretch
                .sent
                .map(|sent| ((sent >> left) << (8 - bits)) as u8);
            let mut answer = wires.transfer(Frame {
                mode,
                lanes: stretch.lanes,
                bits,
                sent,
            });
            if self.controls & SRL != 0 {
                answer = sent.unwrap_or(0xFF);
            }
            heard = heard << bits | u32::from(answer) >> (8 - bits);
        }
        heard
    }

    /// A frame has come in.
    fn arrive(&mut self, word: u32) {
        if self.taken.len() < DEPTH {
            self.taken.push_back(word);
        } else {
            self.raised |= RXO;
        }
    }

    fn turn(&mut self, is_on: bool) {
        self.is_on = is_on;
        if !is_on {
            self.given.clear();
            self.taken.clear();
            self.transfer = None;
            self.phase = 0;
        }
    }

    fn give(&mut self, word: u32) {
        if !self.is_on {
            self.notes.lost += 1;
        } else if self.given.len() < DEPTH {
            self.given.push_back(word);
        } else {
            self.notes.lost += 1;
            self.raised |= TXO;
        }
    }

    fn take(&mut self) -> u32 {
        self.taken.pop_front().unwrap_or_else(|| {
            self.raised |= RXU;
            0
        })
    }

    fn flags(&self) -> u32 {
        let flag = |is_set: bool, bit: u32| if is_set { bit } else { 0 };
        flag(self.taken.len() == DEPTH, RFF)
            | flag(!self.taken.is_empty(), RFNE)
            | flag(self.given.is_empty(), TFE)
            | flag(self.given.len() < DEPTH, TFNF)
            | flag(self.transfer.is_some(), BUSY)
    }

    /// The causes that there are.
    fn causes(&self) -> u32 {
        let is_full = self.taken.len() > self.receive_level as usize;
        let is_empty = self.is_on && self.given.len() <= self.transmit_level as usize;
        self.raised | if is_full { RXF } else { 0 } | if is_empty { TXE } else { 0 }
    }

    /// Clear causes that stay, and say whether there was one.
    fn clear(&mut self, causes: u32) -> u32 {
        let was = self.raised & causes;
        self.raised &= !causes;
        u32::from(was != 0)
    }
}

impl Block for Ssi {
    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            CTRLR0 => self.controls,
            CTRLR1 => self.count,
            SSIENR => self.is_on.into(),
            MWCR => self.microwire,
            SER => self.selects,
            BAUDR => self.divider,
            TXFTLR => self.transmit_level,
            RXFTLR => self.receive_level,
            TXFLR => self.given.len() as u32,
            RXFLR => self.taken.len() as u32,
            SR => self.flags(),
            IMR => self.enabled,
            ISR => self.causes() & self.enabled,
            RISR => self.causes(),
            TXOICR => self.clear(TXO),
            RXOICR => self.clear(RXO),
            RXUICR => self.clear(RXU),
            MSTICR => 0,
            ICR => self.clear(TXO | RXO | RXU),
            DMACR => self.dma,
            DMATDLR => self.dma_transmit,
            DMARDLR => self.dma_receive,
            IDR => 0x5153_5049,
            SSI_VERSION_ID => 0x3430_312A,
            DR0..=DR35 => self.take(),
            RX_SAMPLE_DLY => self.delay,
            SPI_CTRLR0 => self.shape,
            TXD_DRIVE_EDGE => self.edge,
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, change: Change, data: u32) -> Option<()> {
        let (register, mask) = match offset {
            CTRLR0 => (&mut self.controls, CONTROLS),
            CTRLR1 => (&mut self.count, 0xFFFF),
            MWCR => (&mut self.microwire, 7),
            BAUDR => (&mut self.divider, 0xFFFF),
            RX_SAMPLE_DLY => (&mut self.delay, 0xFF),
            SPI_CTRLR0 => (&mut self.shape, SHAPE),
            TXD_DRIVE_EDGE => (&mut self.edge, 0xFF),
            SER => (&mut self.selects, 1),
            TXFTLR => (&mut self.transmit_level, 0xFF),
            RXFTLR => (&mut self.receive_level, 0xFF),
            IMR => (&mut self.enabled, CAUSES),
            DMACR => (&mut self.dma, TDMAE | RDMAE),
            DMATDLR => (&mut self.dma_transmit, 0xFF),
            DMARDLR => (&mut self.dma_receive, 0xFF),
            SSIENR => {
                self.turn(change.of(self.is_on.into(), data) & 1 != 0);
                return Some(());
            }
            DR0..=DR35 => {
                self.give(data);
                return Some(());
            }
            _ => return None,
        };
        let describes = [
            CTRLR0,
            CTRLR1,
            MWCR,
            BAUDR,
            RX_SAMPLE_DLY,
            SPI_CTRLR0,
            TXD_DRIVE_EDGE,
        ];
        if self.is_on && describes.contains(&offset) {
            self.notes.locked += 1;
        } else {
            *register = change.of(*register, data) & mask;
        }
        Some(())
    }

    fn strays(&mut self) -> &mut u64 {
        &mut self.off_map
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
