//! The LAN9118 Ethernet controller (datasheet DS00002266B), unit `lan9118-lab-v0`.
//!
//! A guest reaches 256 bytes of registers, through which it also reaches the MAC's indexed
//! registers and, through those, the PHY's. Behind them are four FIFOs. The board's decisions,
//! in `profiles/netboard-lab-v0/board.sexp`, fix what the datasheet leaves to a composition:
//!
//! - `D-BOARD-NIC-WIRE`: each direction of the wire moves when the guest asks about it. A read
//!   of `RX_FIFO_INF`, or of a receive status location that is empty, answers from the state it
//!   finds; then at most one recorded frame arrives. A read of `TX_FIFO_INF`, or of a transmit
//!   status location that is empty, does the same for one packet leaving. `INT_STS` asks about
//!   both. A frame waits for the receiver to be on, but not for room: with none it is dropped.
//!   In loopback the wire is cut off: a packet that leaves comes back at once, and a read that
//!   asks about either direction moves it. The chip's own PAUSE frames leave at the access that
//!   crosses a level. One that arrives holds back one question's packet.
//! - `D-BOARD-NIC-SILENCES`: where the datasheet says nothing. An operation that clears its own
//!   busy bit is complete when the write returns. A FIFO level interrupt stays set while its
//!   condition holds. A packet whose commands contradict it is not sent.
//! - `D-BOARD-NIC-LINK-SCENE`: the link is up for as long as the PHY is. While a guest holds the
//!   PHY powered down its clocks stand still, so packets wait on both sides, and a soft reset
//!   times out.
//! - `D-BOARD-NIC-STRAPS`, `-TIME-FROZEN` and `-PIN-TIEOFFS`, for the straps, the counters and
//!   the pins.
//! - `D-BOARD-NIC-SLEEP`: asleep in D1 the chip looks at one recorded frame for each read of
//!   `PMT_CTRL`, and stores none. Asleep in D2 it looks at none, and has found the carrier.
//!
//! [`Notes`] counts what a guest did wrong and cannot observe.
mod frame;
pub mod narrow;
mod phy;
mod receive;
mod transmit;
mod wake;

use phy::{Phy, Written};
use receive::{Fifos, Filter};
use semulith_core::env::{AccessWidth, Failure};
use std::collections::VecDeque;
use transmit::Queue;

/// First offset of the receive data port, aliased over eight words.
pub const RX_DATA: u64 = 0x00;
/// First offset of the transmit data port, aliased over eight words.
pub const TX_DATA: u64 = 0x20;
/// The receive status port: a read takes the oldest word.
pub const RX_STATUS: u64 = 0x40;
/// The oldest receive status word, left in place.
pub const RX_STATUS_PEEK: u64 = 0x44;
/// The transmit status port: a read takes the oldest word.
pub const TX_STATUS: u64 = 0x48;
/// The oldest transmit status word, left in place.
pub const TX_STATUS_PEEK: u64 = 0x4C;
/// Chip identity and revision.
pub const ID_REV: u64 = 0x50;
/// Interrupt line configuration.
pub const IRQ_CFG: u64 = 0x54;
/// Interrupt status; writing a one clears a bit.
pub const INT_STS: u64 = 0x58;
/// Interrupt enables, one for each status bit.
pub const INT_EN: u64 = 0x5C;
/// The constant that shows the byte order.
pub const BYTE_TEST: u64 = 0x64;
/// The FIFO levels that raise an interrupt.
pub const FIFO_INT: u64 = 0x68;
/// Receive configuration.
pub const RX_CFG: u64 = 0x6C;
/// Transmit configuration.
pub const TX_CFG: u64 = 0x70;
/// Hardware configuration: FIFO sizes and the soft reset.
pub const HW_CFG: u64 = 0x74;
/// Receive data path control: the fast-forward.
pub const RX_DP_CTL: u64 = 0x78;
/// Space used in the receive FIFOs.
pub const RX_FIFO_INF: u64 = 0x7C;
/// Space used in the transmit status FIFO, and free in the transmit data FIFO.
pub const TX_FIFO_INF: u64 = 0x80;
/// Power management control.
pub const PMT_CTRL: u64 = 0x84;
/// General purpose pin configuration.
pub const GPIO_CFG: u64 = 0x88;
/// General purpose timer configuration.
pub const GPT_CFG: u64 = 0x8C;
/// General purpose timer count.
pub const GPT_CNT: u64 = 0x90;
/// Word order of a 16-bit bus, without effect on this board's 32-bit one.
pub const WORD_SWAP: u64 = 0x98;
/// The free-running 25 MHz counter.
pub const FREE_RUN: u64 = 0x9C;
/// Received frames dropped since the last read.
pub const RX_DROP: u64 = 0xA0;
/// Command to the MAC's indexed registers.
pub const MAC_CSR_CMD: u64 = 0xA4;
/// Data to or from the MAC's indexed registers.
pub const MAC_CSR_DATA: u64 = 0xA8;
/// Automatic flow control configuration.
pub const AFC_CFG: u64 = 0xAC;
/// EEPROM command.
pub const E2P_CMD: u64 = 0xB0;
/// EEPROM data.
pub const E2P_DATA: u64 = 0xB4;

/// Bit 31 of `MAC_CSR_CMD` and `E2P_CMD`: start the operation.
const BUSY: u32 = 1 << 31;
/// `MAC_CSR_CMD` bit 30: the operation is a read.
const MAC_READ: u32 = 1 << 30;

/// The interrupt sources, at their bits of `INT_STS` and `INT_EN`.
mod interrupt {
    /// The software interrupt.
    pub const SW: u32 = 1 << 31;
    /// The transmitter stopped on request.
    pub const TXSTOP: u32 = 1 << 25;
    /// The receiver was switched off.
    pub const RXSTOP: u32 = 1 << 24;
    /// `RX_DROP` passed half its range.
    pub const RXDFH: u32 = 1 << 23;
    /// A buffer that asked for it is loaded.
    pub const TX_IOC: u32 = 1 << 21;
    /// `RX_DMA_CNT` words were read.
    pub const RXD: u32 = 1 << 20;
    /// A wake-up event, for as long as its cause and its enable are both set.
    pub const PME: u32 = 1 << 17;
    /// The PHY interrupts, for as long as it does.
    pub const PHY: u32 = 1 << 18;
    /// A transmit status word was lost.
    pub const TXSO: u32 = 1 << 16;
    /// A frame longer than 2048 bytes arrived.
    pub const RWT: u32 = 1 << 15;
    /// A receiver error.
    pub const RXE: u32 = 1 << 14;
    /// A transmitter error.
    pub const TXE: u32 = 1 << 13;
    /// A write to a full transmit data FIFO.
    pub const TDFO: u32 = 1 << 10;
    /// Free transmit data space is above its level.
    pub const TDFA: u32 = 1 << 9;
    /// The transmit status FIFO is full.
    pub const TSFF: u32 = 1 << 8;
    /// The transmit status FIFO is above its level.
    pub const TSFL: u32 = 1 << 7;
    /// A received frame was dropped.
    pub const RXDF: u32 = 1 << 6;
    /// The receive status FIFO is full.
    pub const RSFF: u32 = 1 << 4;
    /// The receive status FIFO is above its level.
    pub const RSFL: u32 = 1 << 3;
    /// Every source §5.3.3 defines.
    pub const ALL: u32 = 0x83BF_E7DF;
}

/// `TX_CFG` bit 15: empty the status FIFO.
const TXS_DUMP: u32 = 1 << 15;
/// `TX_CFG` bit 14: empty the data FIFO.
const TXD_DUMP: u32 = 1 << 14;
/// `TX_CFG` bit 2: go on when the status FIFO is full.
const TXSAO: u32 = 1 << 2;
/// `TX_CFG` bit 1: the transmitter is on.
const TX_ON: u32 = 1 << 1;
/// `TX_CFG` bit 0: stop the transmitter.
const STOP_TX: u32 = 1;
/// `RX_CFG` bit 15: empty both receive FIFOs.
const RX_DUMP: u32 = 1 << 15;
/// `RX_CFG` bits 27 to 16: words to read before `RXD_INT`.
const RX_DMA_CNT: u32 = 0x0FFF_0000;
/// `PMT_CTRL` bits 13 and 12: the power state. Zero is D0, awake.
const PM_MODE: u32 = 3 << 12;
/// D1: only wake-up detection works.
const D1: u32 = 1 << 12;
/// D2: only the PHY's energy detection works.
const D2: u32 = 2 << 12;
/// `PMT_CTRL` bit 10: reset the PHY.
const PHY_RST: u32 = 1 << 10;
/// `PMT_CTRL` bit 9: a frame that wakes the chip interrupts.
const WOL_EN: u32 = 1 << 9;
/// `PMT_CTRL` bit 8: a carrier that wakes the chip interrupts.
const ED_EN: u32 = 1 << 8;
/// `PMT_CTRL` bit 5: a wake-up frame or a Magic Packet was detected.
const WOKEN_BY_FRAME: u32 = 1 << 5;
/// `PMT_CTRL` bit 4: energy was detected.
const WOKEN_BY_ENERGY: u32 = 1 << 4;
/// `PMT_CTRL` bit 0: the chip is awake.
const READY: u32 = 1;
/// `WUCSR` bit 9: any frame for this station alone is a wake-up frame.
const GUE: u32 = 1 << 9;
/// `WUCSR` bit 6: a wake-up frame arrived.
const WUFR: u32 = 1 << 6;
/// `WUCSR` bit 5: a Magic Packet arrived.
const MPR: u32 = 1 << 5;
/// `WUCSR` bit 2: look for wake-up frames, and receive nothing.
const WUEN: u32 = 1 << 2;
/// `WUCSR` bit 1: look for a Magic Packet, and receive nothing.
const MPEN: u32 = 1 << 1;
/// `HW_CFG` bit 20: must be one for normal operation.
const MBO: u32 = 1 << 20;
/// `HW_CFG` bit 2: the bus is strapped to 32 bits. [`narrow`] is the chip strapped to 16.
const BUS_32: u32 = 1 << 2;
/// `HW_CFG` bit 1: the last soft reset timed out.
const SRST_TO: u32 = 1 << 1;
/// `HW_CFG` bit 0: soft reset.
const SRST: u32 = 1;
/// `GPT_CFG` bit 29: the timer is enabled.
const TIMER_EN: u32 = 1 << 29;
/// `AFC_CFG` bits 3 to 0: the frames flow control answers. In half duplex, every multicast one,
/// every broadcast one, and one for this station.
const FCMULT: u32 = 1 << 3;
const FCBRD: u32 = 1 << 2;
const FCADD: u32 = 1 << 1;
/// Any frame; and in full duplex, the bit that turns PAUSE frames on.
const FCANY: u32 = 1;
/// `FLOW` bit 2: pass on a PAUSE frame that arrives.
const FCPASS: u32 = 1 << 2;
/// `FLOW` bit 1: obey PAUSE frames, or in half duplex, apply back pressure.
const FCEN: u32 = 1 << 1;
/// `MAC_CR` bit 23: do not receive what this chip sends.
const RCVOWN: u32 = 1 << 23;
/// `MAC_CR` bit 21: internal loopback.
const LOOPBK: u32 = 1 << 21;
/// `MAC_CR` bit 20: full duplex.
const FDPX: u32 = 1 << 20;
/// `MAC_CR` bit 3: the MAC transmits.
const TXEN: u32 = 1 << 3;
/// `MAC_CR` bit 2: the MAC receives.
const RXEN: u32 = 1 << 2;

/// Transmit status bits 15 and 8: an error, and it is that every attempt met a collision.
const EXCESSIVE_COLLISIONS: u32 = (1 << 15) | (1 << 8);
/// The transmit status of a packet sent without a link: No Carrier, and the error bit it sets.
const NO_CARRIER: u32 = 1 << 15 | 1 << 10;

/// Words in the transmit status FIFO, whatever the allocation (§5.3.9.1).
const TX_STATUS_WORDS: usize = 128;

/// What a guest did that it cannot observe going wrong. A probe reads these to say why a run
/// went badly; no guest access returns them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    /// Accesses to a reserved location, or to a MAC or PHY index that names no register.
    pub off_map: u64,
    /// Writes that set a bit, or a field to a value, that the datasheet reserves.
    pub undefined_bits: u64,
    /// Writes before the first read after a reset, which do nothing (`REQ-D-NIC-FIRST-READ`).
    pub deaf_writes: u64,
    /// Packets that were not sent because their commands contradict them or break §3.12.3.1.
    pub unsendable: u64,
    /// Operations the datasheet forbids in the state they were asked for.
    pub broken_rules: u64,
}

/// The registers a soft reset restores, but for the few bits it keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Registers {
    irq_cfg: u32,
    int_sts: u32,
    int_en: u32,
    fifo_int: u32,
    rx_cfg: u32,
    tx_cfg: u32,
    must_be_one: bool,
    reset_timed_out: bool,
    tx_fifo_size: u32,
    pmt_ctrl: u32,
    gpio_cfg: u32,
    gpt_cfg: u32,
    gpt_cnt: u32,
    word_swap: u32,
    rx_drop: u32,
    mac_csr_cmd: u32,
    mac_csr_data: u32,
    afc_cfg: u32,
    e2p_cmd: u32,
    e2p_data: u32,
    mac_cr: u32,
    addrh: u32,
    addrl: u32,
    hashh: u32,
    hashl: u32,
    mii_acc: u32,
    mii_data: u32,
    flow: u32,
    /// The receive data has reached `AFC_HI`, and a PAUSE frame has said so.
    level_reached: bool,
    /// The other station was told to pause, and not yet to go on.
    partner_paused: bool,
    /// A PAUSE frame arrived, and no packet has been held back for it yet.
    paused: bool,
    vlan1: u32,
    vlan2: u32,
    wucsr: u32,
    wake_filters: wake::Filters,
}

impl Registers {
    /// The values after a power-on reset (Tables 5-1 and 5-6).
    fn new() -> Self {
        Self {
            irq_cfg: 0,
            int_sts: 0,
            int_en: 0,
            fifo_int: 0x4800_0000,
            rx_cfg: 0,
            tx_cfg: 0,
            must_be_one: false,
            reset_timed_out: false,
            tx_fifo_size: 5,
            pmt_ctrl: 0,
            gpio_cfg: 0,
            gpt_cfg: 0xFFFF,
            gpt_cnt: 0xFFFF,
            word_swap: 0,
            rx_drop: 0,
            mac_csr_cmd: 0,
            mac_csr_data: 0,
            afc_cfg: 0,
            e2p_cmd: 0,
            e2p_data: 0,
            mac_cr: 0x0004_0000,
            addrh: 0xFFFF,
            addrl: 0xFFFF_FFFF,
            hashh: 0,
            hashl: 0,
            mii_acc: 0,
            mii_data: 0,
            flow: 0,
            level_reached: false,
            partner_paused: false,
            paused: false,
            vlan1: 0,
            vlan2: 0,
            wucsr: 0,
            wake_filters: wake::Filters::default(),
        }
    }

    /// Whether the chip is in D0, its normal state.
    fn is_awake(&self) -> bool {
        self.pmt_ctrl & PM_MODE == 0
    }

    /// Whether the MAC looks for the frames that wake the chip, and so receives none (§3.5).
    fn watches(&self) -> bool {
        !self.is_awake() || self.wucsr & (WUEN | MPEN) != 0
    }

    /// The filter that decides which frames are for this station.
    fn filter(&self, control_frame: bool) -> Filter {
        Filter {
            control: self.mac_cr,
            address: self.station(),
            hash: (u64::from(self.hashh) << 32) | u64::from(self.hashl),
            control_frame,
            tags: [self.vlan1 as u16, self.vlan2 as u16],
        }
    }

    /// The values after a soft reset: as after power-on, but for the bits marked NASR.
    fn after_soft_reset(&self) -> Self {
        Self {
            irq_cfg: self.irq_cfg & 0x11,
            pmt_ctrl: self.pmt_ctrl & 0x44,
            word_swap: self.word_swap,
            ..Self::new()
        }
    }

    /// Bytes of the transmit data FIFO (Table 5-3).
    fn tx_data_size(&self) -> u32 {
        self.tx_fifo_size * 1024 - 512
    }

    /// Bytes of the receive data FIFO and words of the receive status FIFO (Table 5-3).
    fn rx_sizes(&self) -> (u32, u32) {
        let both = 16384 - self.tx_fifo_size * 1024;
        (both - both / 16, both / 16 / 4)
    }

    /// The station's address, in the order its bytes are sent and received (Table 5-7).
    fn station(&self) -> [u8; 6] {
        let [a, b, c, d] = self.addrl.to_le_bytes();
        let [e, f, ..] = self.addrh.to_le_bytes();
        [a, b, c, d, e, f]
    }

    /// `AFC_HI` and `AFC_LO`, in bytes of receive data.
    fn flow_levels(&self) -> (u32, u32) {
        let level = |shift: u32| ((self.afc_cfg >> shift) & 0xFF) * 64;
        (level(16), level(8))
    }

    /// Whether the MAC is in half duplex with back pressure on, and answers a frame to
    /// `destination` with it.
    fn jams(&self, destination: &[u8]) -> bool {
        let class = match destination {
            [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF] => FCBRD,
            [first, ..] if first & 1 != 0 => FCMULT,
            _ if destination == self.station() => FCADD,
            _ => 0,
        };
        let sends = self.tx_cfg & TX_ON != 0 && self.mac_cr & TXEN != 0;
        let on = self.flow & FCEN != 0 && self.mac_cr & FDPX == 0 && sends;
        on && self.afc_cfg & (class | FCANY) != 0
    }
}

/// One LAN9118 with both ends of its wire: the recorded frames that will arrive, and the
/// frames it has sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lan9118 {
    registers: Registers,
    phy: Phy,
    tx: Queue,
    tx_status: VecDeque<u32>,
    /// A status word was lost, and none has been read since: `TXSUSED` reads zero (§3.12.4).
    tx_status_overrun: bool,
    rx: Fifos,
    /// The host has read something since the last reset, so writes work.
    listening: bool,
    arriving: VecDeque<Vec<u8>>,
    sent: Vec<Vec<u8>>,
    notes: Notes,
}

impl Lan9118 {
    /// The chip after a cold reset, with `frames` recorded as what the wire will bring. Each
    /// is whole, from its destination address to its check sequence.
    #[must_use]
    pub fn new(frames: &[Vec<u8>]) -> Self {
        Self {
            registers: Registers::new(),
            phy: Phy::new(),
            tx: Queue::new(),
            tx_status: VecDeque::new(),
            tx_status_overrun: false,
            rx: Fifos::default(),
            listening: false,
            arriving: frames.iter().cloned().collect(),
            sent: Vec::new(),
            notes: Notes::default(),
        }
    }

    /// A guest load of `width` at `offset`, in raw bits.
    ///
    /// # Errors
    /// [`Failure::AccessFault`] for a width other than 32 bits, the bus this chip is on, and
    /// [`Failure::Misaligned`] for an offset that is not a multiple of four. A refused load
    /// changes nothing.
    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        check(offset, width, AccessWidth::W)?;
        let value = self.shown(offset).unwrap_or(0);
        self.read(offset);
        Ok(u64::from(value))
    }

    /// What a read of `offset` shows, before it does anything; `None` where there is no register.
    fn shown(&self, offset: u64) -> Option<u32> {
        let r = &self.registers;
        if !r.is_awake() && !matches!(offset, PMT_CTRL | HW_CFG) {
            return Some(0);
        }
        Some(match offset {
            RX_DATA..TX_DATA => self.rx.peek_word(r.rx_cfg).unwrap_or(0),
            RX_STATUS | RX_STATUS_PEEK => self.rx.peek_status().unwrap_or(0),
            TX_STATUS | TX_STATUS_PEEK => self.tx_status.front().copied().unwrap_or(0),
            ID_REV => 0x0118_0001,
            IRQ_CFG => r.irq_cfg | (u32::from(r.int_sts & r.int_en != 0) << 12),
            INT_STS => r.int_sts,
            INT_EN => r.int_en,
            BYTE_TEST => 0x8765_4321,
            FIFO_INT => r.fifo_int,
            RX_CFG => r.rx_cfg,
            TX_CFG => r.tx_cfg,
            HW_CFG => {
                let timed_out = u32::from(r.reset_timed_out) * SRST_TO;
                (u32::from(r.must_be_one) * MBO) | (r.tx_fifo_size << 16) | BUS_32 | timed_out
            }
            RX_FIFO_INF => (self.rx.statuses() << 16) | self.rx.used(),
            TX_FIFO_INF => (self.tx_status_used() << 16) | self.tx_free(),
            PMT_CTRL => r.pmt_ctrl | (u32::from(r.is_awake()) * READY),
            GPIO_CFG => r.gpio_cfg,
            GPT_CFG => r.gpt_cfg,
            GPT_CNT => r.gpt_cnt,
            WORD_SWAP => r.word_swap,
            RX_DROP => r.rx_drop,
            MAC_CSR_CMD => r.mac_csr_cmd,
            MAC_CSR_DATA => r.mac_csr_data,
            AFC_CFG => r.afc_cfg,
            E2P_CMD => r.e2p_cmd,
            E2P_DATA => r.e2p_data,
            // The transmit port is write-only; the fast-forward is over; the counter is frozen.
            TX_DATA..RX_STATUS | RX_DP_CTL | FREE_RUN => 0,
            _ => return None,
        })
    }

    /// What a read of `offset` does: it takes what it showed, and moves the wire.
    fn read(&mut self, offset: u64) {
        if !self.registers.is_awake() && !matches!(offset, PMT_CTRL | HW_CFG) {
            self.notes.broken_rules += 1;
            return;
        }
        self.listening = true;
        // What this read asks about, before it takes anything (D-BOARD-NIC-WIRE).
        let asks_sent = match offset {
            INT_STS | TX_FIFO_INF => true,
            TX_STATUS | TX_STATUS_PEEK => self.tx_status.is_empty(),
            _ => false,
        };
        let asks_received = match offset {
            INT_STS | RX_FIFO_INF => true,
            RX_STATUS | RX_STATUS_PEEK => self.rx.statuses() == 0,
            PMT_CTRL => !self.registers.is_awake(),
            _ => false,
        };
        match offset {
            RX_DATA..TX_DATA => self.take_data(),
            RX_STATUS => {
                if self.rx.pop_status().is_none() {
                    self.registers.int_sts |= interrupt::RXE;
                }
            }
            TX_STATUS => {
                self.tx_status_overrun = false;
                self.tx_status.pop_front();
            }
            RX_DROP => self.registers.rx_drop = 0,
            _ => self.notes.off_map += u64::from(self.shown(offset).is_none()),
        }
        if self.is_looped() {
            // What leaves is what arrives, so one question moves one packet.
            if asks_sent || asks_received {
                self.transmit();
            }
        } else {
            if asks_sent {
                self.transmit();
            }
            if asks_received {
                self.receive();
            }
        }
        self.control_flow();
        self.raise_levels();
    }

    /// A guest store of the low `width` bits of `data` at `offset`.
    ///
    /// # Errors
    /// As [`Lan9118::load`]. A refused store changes nothing.
    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        check(offset, width, AccessWidth::W)?;
        if !self.registers.is_awake() {
            // The one write a sleeping chip takes, whatever its data, wakes it (Note 3-5).
            if offset == BYTE_TEST {
                self.registers.pmt_ctrl &= !PM_MODE;
                self.listening = false;
            } else {
                self.notes.broken_rules += 1;
            }
            return Ok(());
        }
        if !self.listening {
            self.notes.deaf_writes += 1;
            return Ok(());
        }
        let bytes = data.to_le_bytes();
        let word = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        match offset {
            TX_DATA..RX_STATUS => self.write_data(word),
            IRQ_CFG => self.registers.irq_cfg = self.fields(word, 0xFF00_0111, 0x7000),
            INT_STS => self.registers.int_sts &= !self.fields(word, interrupt::ALL, 0),
            INT_EN => {
                let was_set = self.registers.int_en & interrupt::SW;
                self.registers.int_en = self.fields(word, interrupt::ALL, 0);
                // Setting the enable is what raises it; one that stays set raises nothing.
                self.registers.int_sts |= word & interrupt::SW & !was_set;
            }
            FIFO_INT => self.registers.fifo_int = self.fields(word, 0xFFFF_00FF, 0),
            RX_CFG => self.configure_receive(word),
            TX_CFG => self.configure_transmit(word),
            HW_CFG => self.configure_hardware(word),
            RX_DP_CTL => {
                if self.fields(word, 1 << 31, 0) != 0 {
                    self.notes.broken_rules += u64::from(!self.rx.may_skip());
                    self.rx.skip_frame();
                }
            }
            PMT_CTRL => self.configure_power(word),
            // The pins read their tie-off, zero, whatever is written (D-BOARD-NIC-PIN-TIEOFFS).
            GPIO_CFG => self.registers.gpio_cfg = self.fields(word, 0x7777_0718, 0b111),
            GPT_CFG => self.configure_timer(word),
            WORD_SWAP => self.registers.word_swap = word,
            MAC_CSR_CMD => {
                if word & BUSY != 0 {
                    self.mac_operation(word);
                }
                self.registers.mac_csr_cmd = self.fields(word, MAC_READ | 0xFF, BUSY);
            }
            MAC_CSR_DATA => self.registers.mac_csr_data = word,
            AFC_CFG => {
                self.registers.afc_cfg = self.fields(word, 0x00FF_FFFF, 0);
                // Software starts flow control by writing here (§5.4.8), so the level counts anew.
                self.registers.level_reached = false;
                let r = &self.registers;
                let (high, low) = r.flow_levels();
                let no_time = word & FCANY != 0 && r.mac_cr & FDPX != 0 && r.flow >> 16 == 0;
                self.notes.broken_rules += u64::from(word & 0xF != 0 && (low >= high || no_time));
            }
            E2P_CMD => {
                // No EEPROM answers, and the strap holds its data line high: a read finds ones,
                // and no command times out (§5.3.23, the note to bit 9).
                if word & BUSY != 0 && (word >> 28) & 7 == 0 {
                    self.registers.e2p_data = 0xFF;
                }
                self.registers.e2p_cmd = self.fields(word, 0x7000_00FF, BUSY | 0x300);
            }
            E2P_DATA => self.registers.e2p_data = self.fields(word, 0xFF, 0),
            // Read-only. Awake, the chip takes no notice of a write to BYTE_TEST.
            RX_DATA..TX_DATA
            | RX_STATUS..=ID_REV
            | BYTE_TEST
            | RX_FIFO_INF
            | TX_FIFO_INF
            | GPT_CNT
            | FREE_RUN
            | RX_DROP => {}
            _ => self.notes.off_map += 1,
        }
        self.control_flow();
        self.raise_levels();
        Ok(())
    }

    /// The frames that have left on the wire so far, in order, each with its check sequence.
    #[must_use]
    pub fn sent(&self) -> &[Vec<u8>] {
        &self.sent
    }

    /// The run is over: time passes with no guest access, so packets leave for as long as the
    /// transmitter may send. Returns all the frames sent.
    pub fn finish(&mut self) -> &[Vec<u8>] {
        self.registers.paused = false;
        while self.transmit() {}
        self.raise_levels();
        &self.sent
    }

    /// Recorded frames that have not arrived.
    #[must_use]
    pub fn unread_frames(&self) -> usize {
        self.arriving.len()
    }

    /// What the guest did that no register reports.
    #[must_use]
    pub fn notes(&self) -> Notes {
        self.notes
    }

    /// Bytes free in the transmit data FIFO.
    fn tx_free(&self) -> u32 {
        self.registers.tx_data_size().saturating_sub(self.tx.used())
    }

    /// `TXSUSED`: words in the transmit status FIFO, or zero after an overrun.
    fn tx_status_used(&self) -> u32 {
        if self.tx_status_overrun {
            0
        } else {
            self.tx_status.len() as u32
        }
    }

    /// The fields of a written `word` that take its value. A bit set outside them and the
    /// `other` bits the datasheet defines is noted.
    fn fields(&mut self, word: u32, fields: u32, other: u32) -> u32 {
        self.notes.undefined_bits += u64::from(word & !(fields | other) != 0);
        word & fields
    }

    /// One read of the receive data port.
    fn take_data(&mut self) {
        let r = &mut self.registers;
        if !self.rx.take_word(r.rx_cfg) {
            r.int_sts |= interrupt::RXE;
            return;
        }
        if r.rx_cfg & RX_DMA_CNT != 0 {
            r.rx_cfg -= 1 << 16;
            if r.rx_cfg & RX_DMA_CNT == 0 {
                r.int_sts |= interrupt::RXD;
            }
        }
    }

    /// One write to the transmit data port.
    fn write_data(&mut self, word: u32) {
        let loaded = self.tx.write(word, self.tx_free());
        let status = &mut self.registers.int_sts;
        if loaded.overrun {
            *status |= interrupt::TXE | interrupt::TDFO;
        }
        if loaded.contradiction {
            *status |= interrupt::TXE;
        }
        if loaded.completion {
            *status |= interrupt::TX_IOC;
        }
        self.notes.unsendable += u64::from(loaded.unsendable);
        self.notes.undefined_bits += u64::from(loaded.reserved);
    }

    /// A write to `RX_CFG`.
    fn configure_receive(&mut self, word: u32) {
        let running = self.registers.mac_cr & RXEN != 0;
        let moved = (word ^ self.registers.rx_cfg) & 0x300 != 0;
        let dump = word & RX_DUMP != 0;
        let busy = running || (self.rx.used() != 0 && !dump);
        self.notes.broken_rules += u64::from((dump && running) || (moved && busy));
        self.notes.undefined_bits += u64::from(word >> 30 == 3);
        self.registers.rx_cfg = self.fields(word, 0xCFFF_1F00, RX_DUMP);
        if dump {
            self.rx = Fifos::default();
        }
    }

    /// A write to `TX_CFG`. The board has no packet under way between two accesses, so a stop
    /// is complete at once.
    fn configure_transmit(&mut self, word: u32) {
        let kept = self.fields(word, TXSAO | TX_ON, TXS_DUMP | TXD_DUMP | STOP_TX);
        if word & TXS_DUMP != 0 {
            self.tx_status.clear();
            self.tx_status_overrun = false;
        }
        if word & TXD_DUMP != 0 {
            self.tx = Queue::new();
        }
        self.registers.tx_cfg = kept;
        if word & STOP_TX != 0 {
            self.registers.tx_cfg &= !TX_ON;
            self.registers.int_sts |= interrupt::TXSTOP;
        }
    }

    /// A write to `HW_CFG`: a soft reset, or the FIFO allocation. A reset needs the PHY's clocks:
    /// without them it changes nothing, and says that it timed out.
    fn configure_hardware(&mut self, word: u32) {
        if word & SRST != 0 {
            if !self.phy.is_on() {
                self.notes.broken_rules += 1;
                self.registers.reset_timed_out = true;
                return;
            }
            self.registers = self.registers.after_soft_reset();
            self.tx = Queue::new();
            self.tx_status.clear();
            self.tx_status_overrun = false;
            self.rx = Fifos::default();
            self.listening = false;
            return;
        }
        let running = self.registers.tx_cfg & TX_ON != 0 || self.registers.mac_cr & RXEN != 0;
        self.notes.broken_rules += u64::from(running);
        let kept = self.fields(word, 0x001F_0000, 0b110);
        self.registers.must_be_one = kept & MBO != 0;
        match (kept >> 16) & 0xF {
            size @ 2..=14 => self.registers.tx_fifo_size = size,
            _ => self.notes.undefined_bits += 1,
        }
    }

    /// A write to `GPT_CFG`. The count takes the pre-load and stays there, since the board's
    /// counters are frozen (`D-BOARD-NIC-TIME-FROZEN`).
    fn configure_timer(&mut self, word: u32) {
        let kept = self.fields(word, TIMER_EN | 0xFFFF, 0);
        let was_enabled = self.registers.gpt_cfg & TIMER_EN != 0;
        self.registers.gpt_cfg = kept;
        if kept & TIMER_EN != 0 {
            self.registers.gpt_cnt = kept & 0xFFFF;
        } else if was_enabled {
            self.registers.gpt_cfg = 0xFFFF;
            self.registers.gpt_cnt = 0xFFFF;
        }
    }

    /// A write to `PMT_CTRL`: the enables, the causes of a wake-up to clear, a reset of the PHY,
    /// and the state to go to. D2 finds the carrier of the declared scene at once (Note 3-9).
    fn configure_power(&mut self, word: u32) {
        let others = PM_MODE | PHY_RST | WOKEN_BY_FRAME | WOKEN_BY_ENERGY | READY;
        let kept = self.fields(word, 0x034E, others);
        if word & PHY_RST != 0 {
            self.phy = Phy::new();
        }
        let causes = self.registers.pmt_ctrl & !word & (WOKEN_BY_FRAME | WOKEN_BY_ENERGY);
        let entered = match word & PM_MODE {
            state @ (0 | D1) => state,
            D2 if self.phy.detects_energy() => D2 | WOKEN_BY_ENERGY,
            D2 => {
                self.notes.broken_rules += 1;
                D2
            }
            _ => {
                self.notes.undefined_bits += 1;
                0
            }
        };
        self.registers.pmt_ctrl = kept | causes | entered;
    }

    /// The operation a write of `command` to `MAC_CSR_CMD` starts.
    fn mac_operation(&mut self, command: u32) {
        let index = command & 0xFF;
        if command & MAC_READ == 0 {
            return self.write_mac(index, self.registers.mac_csr_data);
        }
        let r = &self.registers;
        self.registers.mac_csr_data = match index {
            1 => r.mac_cr,
            2 => r.addrh,
            3 => r.addrl,
            4 => r.hashh,
            5 => r.hashl,
            6 => r.mii_acc,
            7 => r.mii_data,
            8 => r.flow,
            9 => r.vlan1,
            10 => r.vlan2,
            // The wake-up filter is write-only.
            11 => 0,
            12 => r.wucsr,
            _ => {
                self.notes.off_map += 1;
                0
            }
        };
    }

    /// Write `word` to the MAC register `index` (Table 5-6).
    fn write_mac(&mut self, index: u32, word: u32) {
        match index {
            1 => {
                // Loopback is for full duplex, and both directions are off when it changes.
                let old = self.registers.mac_cr;
                let running = (old | word) & (TXEN | RXEN) != 0;
                let changed = (old ^ word) & LOOPBK != 0;
                let half = word & LOOPBK != 0 && word & FDPX == 0;
                self.notes.broken_rules += u64::from((changed && running) || half);
                if self.registers.mac_cr & !word & RXEN != 0 {
                    self.registers.int_sts |= interrupt::RXSTOP;
                }
                self.registers.mac_cr = self.fields(word, 0x80BF_BDEC, 0);
            }
            2 => self.registers.addrh = self.fields(word, 0xFFFF, 0),
            3 => self.registers.addrl = word,
            4 => self.registers.hashh = word,
            5 => self.registers.hashl = word,
            6 => {
                if word & 1 != 0 {
                    self.phy_operation(word);
                }
                self.registers.mii_acc = self.fields(word, 0xFFC2, 1);
            }
            7 => self.registers.mii_data = self.fields(word, 0xFFFF, 0),
            8 => {
                self.notes.broken_rules += u64::from(word & 1 != 0);
                self.registers.flow = self.fields(word, 0xFFFF_0000 | FCPASS | FCEN, 1);
            }
            9 => self.registers.vlan1 = self.fields(word, 0xFFFF, 0),
            10 => self.registers.vlan2 = self.fields(word, 0xFFFF, 0),
            11 => {
                let reserved = self.registers.wake_filters.load(word);
                self.notes.undefined_bits += u64::from(reserved != 0);
            }
            12 => {
                // Writing a one clears what has arrived (D-BOARD-NIC-SILENCES).
                let arrived = self.registers.wucsr & !word & (WUFR | MPR);
                self.registers.wucsr = self.fields(word, GUE | WUEN | MPEN, WUFR | MPR) | arrived;
            }
            _ => self.notes.off_map += 1,
        }
    }

    /// The operation a write of `command` to `MII_ACC` starts. One address has a PHY.
    fn phy_operation(&mut self, command: u32) {
        let index = (command >> 6) & 31;
        if (command >> 11) & 31 != self.phy.address() {
            self.notes.off_map += 1;
            if command & 0b10 == 0 {
                self.registers.mii_data = 0;
            }
        } else if command & 0b10 == 0 {
            let value = self.phy.read(index);
            self.notes.off_map += u64::from(value.is_none());
            self.registers.mii_data = u32::from(value.unwrap_or(0));
        } else {
            let written = self.phy.write(index, self.registers.mii_data as u16);
            self.notes.undefined_bits += u64::from(written == Written::Undefined);
        }
    }

    /// Whether the wire is cut off, and what the chip sends comes back to it: the loopback of the
    /// MAC, or that of the PHY.
    fn is_looped(&self) -> bool {
        self.registers.mac_cr & LOOPBK != 0 || self.phy.is_looped()
    }

    /// Whether the MAC has clocks to send and receive by. Its own loopback turns round before the
    /// PHY (§5.4.1), but the clocks are the PHY's all the same (§5.3.9).
    fn is_clocked(&self) -> bool {
        self.phy.is_on()
    }

    /// One packet leaves, if the MAC is clocked, the transmitter is on in both places, a packet is
    /// whole, and its status word has room or may be lost. In loopback the receiver gets it
    /// instead of the wire. In half duplex the PHY's collision test stops every attempt at it.
    /// Returns whether one left or was given up.
    fn transmit(&mut self) -> bool {
        if !self.is_clocked() || !self.registers.is_awake() {
            return false;
        }
        let cut_off = !self.is_looped() && !self.phy.is_linked();
        let r = &mut self.registers;
        let collided = r.mac_cr & (FDPX | LOOPBK) == 0 && self.phy.collides();
        let on = r.tx_cfg & TX_ON != 0 && r.mac_cr & TXEN != 0;
        let full = self.tx_status.len() == TX_STATUS_WORDS;
        // No time passes between two questions, so a pause of any length lasts for one.
        let held = std::mem::take(&mut r.paused);
        if held || !on || (full && r.tx_cfg & TXSAO == 0) {
            return false;
        }
        let Some(departure) = self.tx.depart() else {
            return false;
        };
        if let Some(packet) = departure {
            self.notes.broken_rules += u64::from(!r.must_be_one);
            let trouble = match (collided, cut_off) {
                (true, _) => EXCESSIVE_COLLISIONS,
                (_, true) => NO_CARRIER,
                _ => 0,
            };
            let status = (packet.tag << 16) | trouble;
            if full {
                r.int_sts |= interrupt::TXSO;
                self.tx_status_overrun = true;
            } else {
                // The scene has no deferral and no lost carrier: no other bit is set.
                self.tx_status.push_back(status);
            }
            if collided {
                return true;
            }
            self.leave(packet.frame);
        }
        true
    }

    /// `frame` goes out on the wire, or in loopback to this chip's own receiver. Without a link
    /// it goes nowhere.
    fn leave(&mut self, frame: Vec<u8>) {
        if !self.is_looped() {
            if self.phy.is_linked() {
                self.sent.push(frame);
            }
        } else if self.registers.mac_cr & RCVOWN == 0 {
            self.arrive(frame);
        }
    }

    /// Full-duplex flow control: one PAUSE frame when the receive data reaches `AFC_HI`, and one
    /// with a time of zero when it has then fallen below `AFC_LO` (§5.3.22). Neither leaves
    /// without a transmitter.
    fn control_flow(&mut self) {
        let running = self.is_clocked() && self.registers.is_awake();
        let r = &mut self.registers;
        let used = self.rx.used();
        let (high, low) = r.flow_levels();
        let sends = r.tx_cfg & TX_ON != 0 && r.mac_cr & TXEN != 0;
        let on = r.afc_cfg & FCANY != 0 && r.mac_cr & FDPX != 0 && sends;
        if !on || !running {
            (r.level_reached, r.partner_paused) = (false, false);
            return;
        }
        let reached = !std::mem::replace(&mut r.level_reached, used >= high) && used >= high;
        let released = (r.partner_paused || reached) && used < low;
        r.partner_paused = (r.partner_paused || reached) && !released;
        let (station, time) = (r.station(), (r.flow >> 16) as u16);
        if reached {
            self.leave(frame::pause(station, time));
        }
        if released {
            self.leave(frame::pause(station, 0));
        }
    }

    /// One recorded frame arrives, if there is a link and the receiver is on. Under back
    /// pressure it waits, as a station that saw the collision would send it again later.
    fn receive(&mut self) {
        let r = &self.registers;
        let destination = self.arriving.front().and_then(|frame| frame.get(..6));
        let above = self.rx.used() >= r.flow_levels().0;
        let jammed = above && !r.watches() && destination.is_some_and(|to| r.jams(to));
        // A PHY that is off has no link either.
        let off = !self.phy.is_linked() || r.pmt_ctrl & PM_MODE == D2;
        if !off && r.mac_cr & RXEN != 0 && !jammed {
            if let Some(frame) = self.arriving.pop_front() {
                self.arrive(frame);
            }
        }
    }

    /// The MAC looks at `frame` for a reason to wake the chip, and keeps nothing else of it.
    /// Asleep in D1 it looks for both kinds, whatever `WUCSR` enables (Note 3-2).
    fn examine(&mut self, frame: &[u8]) {
        let r = &mut self.registers;
        let Some(&to) = frame.first_chunk::<6>() else {
            return;
        };
        if frame.len() < frame::SHORTEST || !frame::is_intact(frame) {
            return;
        }
        // The modes of MAC_CR choose what is received, and have no part here: a wake-up frame is
        // for this station, for everyone (Note 3-3), or for a group that a filter or a Magic
        // Packet names (Table 3-4, §3.5.1).
        let group = to[0] & 1 != 0;
        let addressed = group || to == r.station();
        let known = (r.wucsr & GUE != 0 && !group) || r.wake_filters.pass(frame);
        let magic = addressed && wake::is_magic(frame, r.station());
        let looks_for = |enable: u32| !r.is_awake() || r.wucsr & enable != 0;
        let mut arrived = 0;
        if looks_for(WUEN) && addressed && known {
            arrived |= WUFR;
        }
        if looks_for(MPEN) && magic {
            arrived |= MPR;
        }
        r.wucsr |= arrived;
        r.pmt_ctrl |= u32::from(arrived != 0) * WOKEN_BY_FRAME;
    }

    /// `frame` reaches the receiver. It is lost when the receiver is off, and dropped without
    /// room for it.
    fn arrive(&mut self, frame: Vec<u8>) {
        let r = &mut self.registers;
        if r.mac_cr & RXEN == 0 {
            return;
        }
        if r.watches() {
            return self.examine(&frame);
        }
        // Pause frames are for full duplex, and mean nothing to a MAC without flow control.
        let listens = r.flow & FCEN != 0 && r.mac_cr & FDPX != 0;
        let pause = frame::pause_time(&frame).filter(|_| listens);
        if let Some(time) = pause {
            r.paused = time != 0;
        }
        let filter = r.filter(pause.is_some() && r.flow & FCPASS != 0);
        let Some((bytes, status)) = filter.receive(frame) else {
            return;
        };
        if status & receive::WATCHDOG != 0 {
            r.int_sts |= interrupt::RWT;
        }
        let (data_size, status_words) = r.rx_sizes();
        let no_status = self.rx.statuses() == status_words;
        if no_status {
            r.int_sts |= interrupt::RXE;
        }
        // The data FIFO counts as full four words before its end (§5.3.9.1).
        let needed = bytes.len().next_multiple_of(4) as u32;
        if no_status || self.rx.used() + needed > data_size - 16 {
            r.rx_drop = r.rx_drop.wrapping_add(1);
            r.int_sts |= interrupt::RXDF;
            if r.rx_drop == 1 << 31 {
                r.int_sts |= interrupt::RXDFH;
            }
        } else {
            self.rx.push(bytes, status);
        }
    }

    /// Set the interrupt status bits whose condition holds now.
    fn raise_levels(&mut self) {
        let free = self.tx_free();
        let (sent, received) = (self.tx_status_used(), self.rx.statuses());
        let phy = self.phy.interrupts();
        let r = &mut self.registers;
        let level = |shift: u32| (r.fifo_int >> shift) & 0xFF;
        let conditions = [
            (interrupt::TDFA, free > level(24) * 64),
            (interrupt::TSFL, sent > level(16)),
            (interrupt::TSFF, self.tx_status.len() == TX_STATUS_WORDS),
            (interrupt::RSFL, received > level(0)),
            (interrupt::RSFF, received == r.rx_sizes().1),
        ];
        for (source, holds) in conditions {
            r.int_sts |= u32::from(holds) * source;
        }
        // Read-only: it goes when the guest reads the PHY's sources, not when it writes a one.
        r.int_sts = (r.int_sts & !interrupt::PHY) | (u32::from(phy) * interrupt::PHY);
        // A cause of wake-up is set again for as long as its source is on (Figure 3-11).
        let on = |arrived: u32, enable: u32| r.wucsr & arrived != 0 && r.wucsr & enable != 0;
        if on(WUFR, WUEN) || on(MPR, MPEN) {
            r.pmt_ctrl |= WOKEN_BY_FRAME;
        }
        let by = |cause: u32, enable: u32| r.pmt_ctrl & cause != 0 && r.pmt_ctrl & enable != 0;
        let event = by(WOKEN_BY_FRAME, WOL_EN) || by(WOKEN_BY_ENERGY, ED_EN);
        r.int_sts |= u32::from(event) * interrupt::PME;
        // A pin interrupt needs its enable, a pin that is not an LED output, and the level its
        // polarity bit selects. Every pin is low (D-BOARD-NIC-PIN-TIEOFFS).
        let (leds, polarity) = (r.gpio_cfg >> 28, r.gpio_cfg >> 24);
        r.int_sts |= r.int_en & !leds & !polarity & 0b111;
    }
}

/// `frame` as another station's hardware would send it, from its destination address to the end
/// of its data: a short one is filled with zeros, and the check sequence is added.
#[must_use]
pub fn on_the_wire(frame: &[u8]) -> Vec<u8> {
    frame::sent(frame.to_vec(), true, true)
}

/// The accesses a bus of width `bus` defines: as wide as the bus, naturally aligned.
fn check(offset: u64, width: AccessWidth, bus: AccessWidth) -> Result<(), Failure> {
    if width != bus {
        return Err(Failure::AccessFault);
    }
    if !offset.is_multiple_of(width.bytes()) {
        return Err(Failure::Misaligned);
    }
    Ok(())
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::ethernet as test_frame;
