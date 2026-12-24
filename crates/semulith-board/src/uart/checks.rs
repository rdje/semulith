//! The serial port's contract checks, realized (`P5-BOARD.17` slice a).
//!
//! [`crate::contract`] says what a check is. The wrong devices here are serial ports that each break
//! one of the contract's 19 obligations.
//!
//! Six obligations record what the manual does not say. Their examinations hold the model to the
//! board's own decision (`D-BOARD-UART-SILENCES`), which is not a fact about the part.
use super::*;
use crate::contract::{declared, held, realized, run, ContractCheck, Evidence};
use crate::netboard::map;

/// A serial port that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// `ie` and `div` are at each other's offset.
    Swapped,
    /// The divisor has 16 bits.
    NarrowDivisor,
    /// A character written to a full FIFO replaces the last one.
    OverwritesWhenFull,
    /// `txdata` reads back the character queued last.
    ShowsTheQueued,
    /// Reading `rxdata` leaves the character in the FIFO.
    KeepsTheRead,
    /// A write to `rxdata` is received.
    TakesWrites,
    /// Characters leave while `txen` is clear.
    SendsWhileOff,
    /// Characters arrive while `rxen` is clear.
    ReceivesWhileOff,
    /// `ie` keeps the transmit enable alone.
    HalfAnEnable,
    /// `rxwm` never rises.
    NoReceiveWatermark,
    /// At its threshold, `txwm` keeps the value it had.
    RemembersTheWatermark,
    /// `div` ignores writes.
    FixedDivisor,
    /// `full` reads 1 with seven characters queued.
    FullAtSeven,
    /// A character loses its eighth bit.
    SevenBits,
    /// `txctrl` keeps the bits no table defines.
    KeepsUndefinedBits,
    /// `full` reads 1 until the first write.
    FullAtReset,
    /// The receive FIFO holds a character at reset.
    HoldsOneAtReset,
    /// An offset with no register reads all ones.
    OnesOffTheMap,
    /// An access of another width is answered.
    AnswersAnyWidth,
}

/// Every check the contract declares, in its order.
pub static CHECKS: &[ContractCheck<Wrong>] = &[
    ContractCheck {
        id: "CHK-UART-MAP-POS",
        obligation: "OB-UART-MAP",
        evidence: Evidence::Keeps(map),
    },
    ContractCheck {
        id: "CHK-UART-MAP-NEG",
        obligation: "OB-UART-MAP",
        evidence: Evidence::Refuses(map, Wrong::Swapped),
    },
    ContractCheck {
        id: "CHK-UART-INSTANCE-POS",
        obligation: "OB-UART-INSTANCE",
        evidence: Evidence::Keeps(instance),
    },
    ContractCheck {
        id: "CHK-UART-INSTANCE-NEG",
        obligation: "OB-UART-INSTANCE",
        evidence: Evidence::Refuses(instance, Wrong::NarrowDivisor),
    },
    ContractCheck {
        id: "CHK-UART-TXDATA-WRITE-POS",
        obligation: "OB-UART-TXDATA-WRITE",
        evidence: Evidence::Keeps(txdata_write),
    },
    ContractCheck {
        id: "CHK-UART-TXDATA-WRITE-NEG",
        obligation: "OB-UART-TXDATA-WRITE",
        evidence: Evidence::Refuses(txdata_write, Wrong::OverwritesWhenFull),
    },
    ContractCheck {
        id: "CHK-UART-TXDATA-READ-POS",
        obligation: "OB-UART-TXDATA-READ",
        evidence: Evidence::Keeps(txdata_read),
    },
    ContractCheck {
        id: "CHK-UART-TXDATA-READ-NEG",
        obligation: "OB-UART-TXDATA-READ",
        evidence: Evidence::Refuses(txdata_read, Wrong::ShowsTheQueued),
    },
    ContractCheck {
        id: "CHK-UART-RXDATA-READ-POS",
        obligation: "OB-UART-RXDATA-READ",
        evidence: Evidence::Keeps(rxdata_read),
    },
    ContractCheck {
        id: "CHK-UART-RXDATA-READ-NEG",
        obligation: "OB-UART-RXDATA-READ",
        evidence: Evidence::Refuses(rxdata_read, Wrong::KeepsTheRead),
    },
    ContractCheck {
        id: "CHK-UART-RXDATA-WRITE-POS",
        obligation: "OB-UART-RXDATA-WRITE",
        evidence: Evidence::Keeps(rxdata_write),
    },
    ContractCheck {
        id: "CHK-UART-RXDATA-WRITE-NEG",
        obligation: "OB-UART-RXDATA-WRITE",
        evidence: Evidence::Refuses(rxdata_write, Wrong::TakesWrites),
    },
    ContractCheck {
        id: "CHK-UART-TXCTRL-POS",
        obligation: "OB-UART-TXCTRL",
        evidence: Evidence::Keeps(txctrl),
    },
    ContractCheck {
        id: "CHK-UART-TXCTRL-NEG",
        obligation: "OB-UART-TXCTRL",
        evidence: Evidence::Refuses(txctrl, Wrong::SendsWhileOff),
    },
    ContractCheck {
        id: "CHK-UART-RXCTRL-POS",
        obligation: "OB-UART-RXCTRL",
        evidence: Evidence::Keeps(rxctrl),
    },
    ContractCheck {
        id: "CHK-UART-RXCTRL-NEG",
        obligation: "OB-UART-RXCTRL",
        evidence: Evidence::Refuses(rxctrl, Wrong::ReceivesWhileOff),
    },
    ContractCheck {
        id: "CHK-UART-IE-POS",
        obligation: "OB-UART-IE",
        evidence: Evidence::Keeps(ie),
    },
    ContractCheck {
        id: "CHK-UART-IE-NEG",
        obligation: "OB-UART-IE",
        evidence: Evidence::Refuses(ie, Wrong::HalfAnEnable),
    },
    ContractCheck {
        id: "CHK-UART-IP-POS",
        obligation: "OB-UART-IP",
        evidence: Evidence::Keeps(ip),
    },
    ContractCheck {
        id: "CHK-UART-IP-NEG",
        obligation: "OB-UART-IP",
        evidence: Evidence::Refuses(ip, Wrong::NoReceiveWatermark),
    },
    ContractCheck {
        id: "CHK-UART-WM-MODE-POS",
        obligation: "OB-UART-WM-MODE",
        evidence: Evidence::Keeps(wm_mode),
    },
    ContractCheck {
        id: "CHK-UART-WM-MODE-NEG",
        obligation: "OB-UART-WM-MODE",
        evidence: Evidence::Refuses(wm_mode, Wrong::RemembersTheWatermark),
    },
    ContractCheck {
        id: "CHK-UART-DIV-POS",
        obligation: "OB-UART-DIV",
        evidence: Evidence::Keeps(div),
    },
    ContractCheck {
        id: "CHK-UART-DIV-NEG",
        obligation: "OB-UART-DIV",
        evidence: Evidence::Refuses(div, Wrong::FixedDivisor),
    },
    ContractCheck {
        id: "CHK-UART-FIFO-DEPTH-POS",
        obligation: "OB-UART-FIFO-DEPTH",
        evidence: Evidence::Keeps(fifo_depth),
    },
    ContractCheck {
        id: "CHK-UART-FIFO-DEPTH-NEG",
        obligation: "OB-UART-FIFO-DEPTH",
        evidence: Evidence::Refuses(fifo_depth, Wrong::FullAtSeven),
    },
    ContractCheck {
        id: "CHK-UART-FORMAT-POS",
        obligation: "OB-UART-FORMAT",
        evidence: Evidence::Keeps(format),
    },
    ContractCheck {
        id: "CHK-UART-FORMAT-NEG",
        obligation: "OB-UART-FORMAT",
        evidence: Evidence::Refuses(format, Wrong::SevenBits),
    },
    ContractCheck {
        id: "CHK-UART-RESERVED-POS",
        obligation: "OB-UART-RESERVED",
        evidence: Evidence::Keeps(reserved),
    },
    ContractCheck {
        id: "CHK-UART-RESERVED-NEG",
        obligation: "OB-UART-RESERVED",
        evidence: Evidence::Refuses(reserved, Wrong::KeepsUndefinedBits),
    },
    ContractCheck {
        id: "CHK-UART-RESET-X-POS",
        obligation: "OB-UART-RESET-X",
        evidence: Evidence::Keeps(reset_x),
    },
    ContractCheck {
        id: "CHK-UART-RESET-X-NEG",
        obligation: "OB-UART-RESET-X",
        evidence: Evidence::Refuses(reset_x, Wrong::FullAtReset),
    },
    ContractCheck {
        id: "CHK-UART-FIFO-RESET-POS",
        obligation: "OB-UART-FIFO-RESET",
        evidence: Evidence::Keeps(fifo_reset),
    },
    ContractCheck {
        id: "CHK-UART-FIFO-RESET-NEG",
        obligation: "OB-UART-FIFO-RESET",
        evidence: Evidence::Refuses(fifo_reset, Wrong::HoldsOneAtReset),
    },
    ContractCheck {
        id: "CHK-UART-OFFMAP-POS",
        obligation: "OB-UART-OFFMAP",
        evidence: Evidence::Keeps(offmap),
    },
    ContractCheck {
        id: "CHK-UART-OFFMAP-NEG",
        obligation: "OB-UART-OFFMAP",
        evidence: Evidence::Refuses(offmap, Wrong::OnesOffTheMap),
    },
    ContractCheck {
        id: "CHK-UART-WIDTH-POS",
        obligation: "OB-UART-WIDTH",
        evidence: Evidence::Keeps(width),
    },
    ContractCheck {
        id: "CHK-UART-WIDTH-NEG",
        obligation: "OB-UART-WIDTH",
        evidence: Evidence::Refuses(width, Wrong::AnswersAnyWidth),
    },
];

/// The port under examination: the model, or the model with one thing wrong.
struct Port {
    uart: Uart,
    wrong: Option<Wrong>,
    /// What a wrong device remembers and the model does not.
    memory: u32,
}

impl Port {
    fn new(input: &[u8], wrong: Option<Wrong>) -> Self {
        let mut uart = Uart::new(input);
        if wrong == Some(Wrong::HoldsOneAtReset) {
            uart.rx.push_back(b'?');
        }
        let memory = u32::from(wrong == Some(Wrong::FullAtReset));
        Self {
            uart,
            wrong,
            memory,
        }
    }

    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    fn place(&self, offset: u64) -> u64 {
        match offset {
            IE if self.is(Wrong::Swapped) => DIV,
            DIV if self.is(Wrong::Swapped) => IE,
            other => other,
        }
    }

    fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        if self.is(Wrong::AnswersAnyWidth) && width != AccessWidth::W {
            return self.uart.load(offset & !3, AccessWidth::W);
        }
        let offset = self.place(offset);
        let queued = self.uart.tx.len();
        let last = self.uart.tx.back().copied().map_or(0, u64::from);
        let first = self.uart.rx.front().copied();
        let polled = matches!(offset, TXDATA | RXDATA | IP) && width == AccessWidth::W;
        let mut value = self.uart.load(offset, width)?;
        match (self.wrong, offset) {
            (Some(Wrong::ShowsTheQueued), TXDATA) => value |= last,
            (Some(Wrong::KeepsTheRead), RXDATA) => {
                if let Some(first) = first {
                    self.uart.rx.push_front(first);
                }
            }
            (Some(Wrong::FullAtSeven), TXDATA) if queued == 7 => value |= u64::from(FULL),
            (Some(Wrong::FullAtReset), TXDATA) if self.memory != 0 => value |= u64::from(FULL),
            (Some(Wrong::NoReceiveWatermark), IP) => value &= u64::from(TXWM),
            (Some(Wrong::RemembersTheWatermark), IP) => {
                let threshold = ((self.uart.txctrl >> 16) & 7) as usize;
                if queued == threshold {
                    value = (value & u64::from(RXWM)) | u64::from(self.memory);
                }
                self.memory = u32::from(value & u64::from(TXWM) != 0);
            }
            (Some(Wrong::KeepsUndefinedBits), TXCTRL) => value |= u64::from(self.memory),
            (Some(Wrong::OnesOffTheMap), _) if offset > DIV => value = u64::from(u32::MAX),
            _ => {}
        }
        if polled && self.is(Wrong::SendsWhileOff) && self.uart.txctrl & ENABLE == 0 {
            self.uart.sent.extend(self.uart.tx.pop_front());
        }
        if polled && self.is(Wrong::ReceivesWhileOff) && self.uart.rxctrl & ENABLE == 0 {
            self.uart.rx.extend(self.uart.arriving.pop_front());
        }
        Ok(value)
    }

    fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        if self.is(Wrong::AnswersAnyWidth) && width != AccessWidth::W {
            return self.uart.store(offset & !3, AccessWidth::W, data);
        }
        let offset = self.place(offset);
        let mut data = data;
        match (self.wrong, offset) {
            (Some(Wrong::NarrowDivisor), DIV) => data &= 0xFFFF,
            (Some(Wrong::FixedDivisor), DIV) => return Ok(()),
            (Some(Wrong::HalfAnEnable), IE) => data &= u64::from(TXWM),
            (Some(Wrong::SevenBits), TXDATA) => data &= 0x7F,
            (Some(Wrong::TakesWrites), RXDATA) => self.uart.rx.push_back(data.to_le_bytes()[0]),
            (Some(Wrong::KeepsUndefinedBits), TXCTRL) => {
                self.memory = u32::try_from(data).unwrap_or(0) & !TXCTRL_FIELDS;
            }
            (Some(Wrong::OverwritesWhenFull), TXDATA) if self.uart.tx.len() == FIFO_DEPTH => {
                self.uart.tx.pop_back();
            }
            (Some(Wrong::FullAtReset), _) => self.memory = 0,
            _ => {}
        }
        self.uart.store(offset, width, data)
    }

    fn read(&mut self, offset: u64) -> Result<u32, String> {
        let value = self.load(offset, AccessWidth::W);
        value
            .ok()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| format!("a 32-bit load at {offset:#04x} is not answered: {value:?}"))
    }

    fn write(&mut self, offset: u64, word: u32) -> Result<(), String> {
        self.store(offset, AccessWidth::W, u64::from(word))
            .map_err(|failure| format!("a 32-bit store at {offset:#04x} is refused: {failure:?}"))
    }

    /// Hold a register to one value, all 32 bits.
    fn reads(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let value = self.read(offset)?;
        held(value == wanted, || {
            format!("{why}: {offset:#04x} reads {value:#010x}, not {wanted:#010x}")
        })
    }

    fn queue(&mut self, text: &[u8]) -> Result<(), String> {
        text.iter()
            .try_for_each(|character| self.write(TXDATA, u32::from(*character)))
    }

    fn sends(&mut self, wanted: &[u8], why: &str) -> Result<(), String> {
        let sent = self.uart.finish();
        held(sent == wanted, || {
            format!("{why}: sent {sent:?}, not {wanted:?}")
        })
    }
}

/// `txcnt` or `rxcnt` in its field.
const fn threshold(count: u32) -> u32 {
    count << 16
}

fn map(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.reads(DIV, DIV_INIT, "div at 0x18")?;
    let written = [
        (TXCTRL, threshold(5) | 3),
        (RXCTRL, threshold(3) | 1),
        (IE, RXWM),
        (DIV, 0x0001_2345),
    ];
    for (offset, word) in written {
        port.write(offset, word)?;
    }
    for (offset, word) in written {
        port.reads(offset, word, "a read-write register keeps what is written")?;
    }
    port.reads(TXDATA, 0, "txdata at 0x00: room")?;
    port.reads(RXDATA, EMPTY, "rxdata at 0x04: empty")?;
    port.reads(IP, TXWM, "ip at 0x14: no character waits, below txcnt = 5")
}

fn instance(wrong: Option<Wrong>) -> Result<(), String> {
    let base = map::UART0.base;
    held(base == 0x1001_0000, || {
        format!("instance 0 is at 0x10010000, not {base:#x}")
    })?;
    let mut port = Port::new(&[], wrong);
    port.reads(DIV, 289, "div_init")?;
    port.write(DIV, 0x000F_FFFF)?;
    port.reads(DIV, 0x000F_FFFF, "div_width is 20")?;
    fifo_depth(wrong)
}

fn txdata_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.queue(b"abcdefgh")?;
    port.reads(TXDATA, FULL, "eight characters fill the FIFO")?;
    port.queue(b"X")?;
    port.write(TXCTRL, ENABLE)?;
    port.sends(b"abcdefgh", "a write to a full FIFO is ignored")?;
    let lost = port.uart.notes().lost_characters;
    held(lost == 1, || {
        format!("one write was ignored, {lost} are noted")
    })
}

fn txdata_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.queue(b"A")?;
    port.reads(TXDATA, 0, "room, and a zero data field")?;
    port.queue(b"BCDEFGH")?;
    port.reads(TXDATA, FULL, "no room, and a zero data field")
}

fn rxdata_read(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(b"xy", wrong);
    port.write(RXCTRL, ENABLE)?;
    port.reads(RXDATA, EMPTY, "nothing has arrived")?;
    port.reads(RXDATA, u32::from(b'x'), "the first character")?;
    port.reads(RXDATA, u32::from(b'y'), "a read takes its character")?;
    port.reads(RXDATA, EMPTY, "both are taken")
}

fn rxdata_write(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.write(RXDATA, u32::from(b'Z'))?;
    port.reads(RXDATA, EMPTY, "a write to rxdata is ignored")
}

fn txctrl(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.reads(TXCTRL, 0, "txctrl at reset")?;
    port.write(TXCTRL, threshold(7) | 2)?;
    port.reads(TXCTRL, threshold(7) | 2, "nstop and txcnt")?;
    port.queue(b"A")?;
    for _ in 0..3 {
        port.reads(TXDATA, 0, "polling with txen clear")?;
    }
    port.sends(b"", "nothing leaves while txen is clear")?;
    port.write(TXCTRL, ENABLE)?;
    port.reads(TXDATA, 0, "polling with txen set")?;
    let sent = port.uart.sent();
    held(sent == b"A", || format!("txen set sends A, not {sent:?}"))
}

fn rxctrl(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(b"q", wrong);
    port.reads(RXCTRL, 0, "rxctrl at reset")?;
    for _ in 0..3 {
        port.reads(RXDATA, EMPTY, "nothing arrives while rxen is clear")?;
    }
    port.write(RXCTRL, threshold(5) | ENABLE)?;
    port.reads(RXCTRL, threshold(5) | ENABLE, "rxen and rxcnt")?;
    port.reads(RXDATA, EMPTY, "the first poll finds none")?;
    port.reads(RXDATA, u32::from(b'q'), "rxen set receives")
}

fn ie(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.reads(IE, 0, "ie at reset")?;
    for word in [TXWM, RXWM, TXWM | RXWM, 0] {
        port.write(IE, word)?;
        port.reads(IE, word, "each enable is its own bit")?;
    }
    Ok(())
}

fn ip(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(b"ab", wrong);
    port.write(TXCTRL, threshold(2))?;
    port.reads(IP, TXWM, "no character waits, below 2")?;
    port.queue(b"1")?;
    port.write(IP, 0)?;
    port.reads(IP, TXWM, "one waits, below 2, and ip ignores a write")?;
    port.queue(b"23")?;
    port.reads(IP, 0, "three wait, above 2")?;
    port.write(RXCTRL, threshold(1) | ENABLE)?;
    port.reads(IP, 0, "none received, not above 1")?;
    port.read(IP)?;
    port.reads(IP, RXWM, "two received, above 1")
}

fn wm_mode(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.write(TXCTRL, threshold(2))?;
    port.queue(b"1")?;
    port.reads(IP, TXWM, "one waits, below 2")?;
    port.queue(b"2")?;
    port.reads(IP, 0, "at the threshold from below: the level, no memory")?;
    port.queue(b"3")?;
    port.write(TXCTRL, threshold(2) | ENABLE)?;
    port.reads(IP, 0, "three wait, then one leaves")?;
    port.write(TXCTRL, threshold(2))?;
    port.reads(IP, 0, "at the threshold from above: the same level")
}

fn div(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.reads(DIV, DIV_INIT, "div at reset")?;
    port.write(DIV, 0x000A_BCDE)?;
    port.reads(DIV, 0x000A_BCDE, "div is read-write")
}

fn fifo_depth(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(b"0123456789", wrong);
    port.queue(b"abcdefg")?;
    port.reads(TXDATA, 0, "seven of eight")?;
    port.queue(b"h")?;
    port.reads(TXDATA, FULL, "eight of eight")?;
    port.write(RXCTRL, ENABLE)?;
    for _ in 0..12 {
        port.read(IP)?;
    }
    port.write(RXCTRL, 0)?;
    for character in b"01234567" {
        port.reads(RXDATA, u32::from(*character), "eight are held")?;
    }
    port.reads(RXDATA, EMPTY, "and no ninth")
}

fn format(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[0xA5], wrong);
    for stop_bits in [0, 2] {
        port.write(TXCTRL, stop_bits | ENABLE)?;
        port.reads(TXCTRL, stop_bits | ENABLE, "one or two stop bits")?;
        port.queue(&[0xA5])?;
        port.reads(TXDATA, 0, "sent")?;
    }
    port.sends(&[0xA5, 0xA5], "eight data bits in both formats")?;
    port.write(RXCTRL, ENABLE)?;
    port.reads(RXDATA, EMPTY, "arriving")?;
    port.reads(RXDATA, 0xA5, "eight data bits received")
}

fn reserved(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    let fields = [
        (TXCTRL, TXCTRL_FIELDS),
        (RXCTRL, RXCTRL_FIELDS),
        (IE, IE_FIELDS),
        (DIV, DIV_FIELDS),
    ];
    for (offset, fields) in fields {
        port.write(offset, u32::MAX)?;
        port.reads(offset, fields, "undefined bits read zero")?;
    }
    let noted = port.uart.notes().undefined_bits;
    held(noted == 4, || {
        format!("four such writes, {noted} are noted")
    })
}

fn reset_x(wrong: Option<Wrong>) -> Result<(), String> {
    for (offset, value) in [(TXCTRL, 0), (RXCTRL, 0), (IE, 0), (DIV, DIV_INIT)] {
        Port::new(&[], wrong).reads(offset, value, "a stated reset value")?;
    }
    for (offset, value) in [(TXDATA, 0), (RXDATA, EMPTY), (IP, 0)] {
        Port::new(&[], wrong).reads(offset, value, "the board's choice at reset")?;
    }
    Ok(())
}

fn fifo_reset(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    port.reads(RXDATA, EMPTY, "the receive FIFO is empty at reset")?;
    port.write(TXCTRL, ENABLE)?;
    port.sends(b"", "the transmit FIFO is empty at reset")
}

fn offmap(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(&[], wrong);
    let before = port.uart.clone();
    let places = (DIV + 4..0x1000).step_by(4);
    for offset in places.clone() {
        port.write(offset, u32::MAX)?;
        port.reads(offset, 0, "no register is there")?;
    }
    let noted = port.uart.notes().off_map;
    held(noted == 2 * places.count() as u64, || {
        format!("{noted} accesses off the map are noted")
    })?;
    port.uart.notes = Notes::default();
    held(port.uart == before, || {
        "an access off the map changed the port".to_owned()
    })
}

fn width(wrong: Option<Wrong>) -> Result<(), String> {
    let mut port = Port::new(b"a", wrong);
    port.write(RXCTRL, ENABLE)?;
    let before = port.uart.clone();
    let refused = |port: &mut Port, offset, width, failure| {
        let answers = (
            port.load(offset, width),
            port.store(offset, width, u64::MAX),
        );
        held(answers == (Err(failure), Err(failure)), || {
            format!("{width:?} at {offset:#04x} is answered: {answers:?}")
        })
    };
    for register in (TXDATA..=DIV).step_by(4) {
        for other in [AccessWidth::B, AccessWidth::H, AccessWidth::D] {
            refused(&mut port, register, other, Failure::AccessFault)?;
        }
        for within in 1..4 {
            refused(
                &mut port,
                register + within,
                AccessWidth::W,
                Failure::Misaligned,
            )?;
        }
    }
    held(port.uart == before, || {
        "a refused access changed the port".to_owned()
    })
}

#[test]
fn every_declared_check_holds() {
    run(CHECKS);
}

/// The registry is the contract's list: every declared check, under its own obligation, and no other.
#[test]
fn the_registry_is_what_the_contract_declares() {
    let contract =
        include_str!("../../../../profiles/sifive-uart-lab-v0/contract-obligations.sexp");
    assert_eq!(declared(contract), realized(CHECKS));
    assert_eq!(CHECKS.len(), 38);
}
