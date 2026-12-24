//! The network chip under examination: the model, or the model with one thing wrong.
use super::super::*;
use super::Wrong;
use crate::contract::held;

/// A chip that breaks one obligation and is the model in everything else.
pub struct Chip {
    pub model: Lan9118,
    wrong: Option<Wrong>,
    /// What a wrong chip remembers and the model does not.
    memory: u32,
}

impl Chip {
    /// The chip after a cold reset, with `frames` on their way to it.
    pub fn new(frames: &[Vec<u8>], wrong: Option<Wrong>) -> Self {
        Self {
            model: Lan9118::new(frames),
            wrong,
            memory: 0,
        }
    }

    /// The chip once a driver has read it, so that its writes work.
    pub fn awake(frames: &[Vec<u8>], wrong: Option<Wrong>) -> Result<Self, String> {
        let mut chip = Self::new(frames, wrong);
        chip.read(BYTE_TEST)?;
        Ok(chip)
    }

    /// The chip a driver has started: it takes every frame, and sends.
    pub fn started(frames: &[Vec<u8>], wrong: Option<Wrong>) -> Result<Self, String> {
        let mut chip = Self::awake(frames, wrong)?;
        chip.write(HW_CFG, MBO | 5 << 16)?;
        chip.set_mac(1, EVERYTHING | TXEN | RXEN)?;
        chip.write(TX_CFG, TX_ON)?;
        Ok(chip)
    }

    fn place(&self, offset: u64) -> u64 {
        match (self.wrong, offset) {
            (Some(Wrong::Swapped), FIFO_INT) => RX_CFG,
            (Some(Wrong::Swapped), RX_CFG) => FIFO_INT,
            (Some(Wrong::PeekTakes), RX_STATUS_PEEK) => RX_STATUS,
            (Some(Wrong::PeekTakes), TX_STATUS_PEEK) => TX_STATUS,
            _ => offset,
        }
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let offset = self.place(offset);
        let (offset, width) = match self.wrong {
            Some(Wrong::AnswersAnyWidth) => (offset & !3, AccessWidth::W),
            _ => (offset, width),
        };
        if self.wrong == Some(Wrong::OnlyTheFirstAlias) && (4..TX_DATA).contains(&offset) {
            return Ok(0);
        }
        let empty = self.model.rx.used() == 0;
        let kept = self.disguise();
        let word = self.model.load(offset, width);
        if let Some(kept) = kept {
            self.model.registers = Registers {
                int_sts: self.model.registers.int_sts,
                rx_drop: self.model.registers.rx_drop,
                ..kept
            };
        }
        let word = word?.to_le_bytes();
        let value = u32::from_le_bytes([word[0], word[1], word[2], word[3]]);
        let r = &mut self.model.registers;
        let value = match (self.wrong, offset) {
            (Some(Wrong::ReadsBackTheLastWrite), TX_DATA..RX_STATUS) => self.memory,
            (Some(Wrong::StatusBesideTheAllocation), TX_FIFO_INF) => value + 512,
            (Some(Wrong::NextRevision), ID_REV) => value + 1,
            (Some(Wrong::LineNeedsItsEnable), IRQ_CFG) if value & (1 << 8) == 0 => {
                value & !(1 << 12)
            }
            (Some(Wrong::MasksTheStatus), INT_STS) => value & r.int_en,
            (Some(Wrong::UsedInWords), RX_FIFO_INF) => {
                (value & 0xFFFF_0000) | ((value & 0xFFFF) / 4)
            }
            (Some(Wrong::CountsReads), FREE_RUN) => {
                self.memory += 1;
                self.memory
            }
            (Some(Wrong::SwapsHalves), RX_DATA..TX_DATA) if r.word_swap == u32::MAX => {
                value.rotate_left(16)
            }
            (Some(Wrong::KeepsItsCount), RX_DROP) => {
                r.rx_drop = value;
                value
            }
            (Some(Wrong::StaysBusy), MAC_CSR_CMD) | (Some(Wrong::TimesOut), E2P_CMD) => {
                value | self.memory
            }
            (Some(Wrong::LoadsAnAddress), E2P_CMD) => value | 1 << 8,
            (Some(Wrong::LosesTheTag), TX_STATUS) => value & 0xFFFF,
            (Some(Wrong::StoresEveryCommand), TX_FIFO_INF) => value - self.memory,
            (Some(Wrong::LengthWithoutCheck), RX_STATUS | RX_STATUS_PEEK) if value != 0 => {
                value - (4 << 16)
            }
            (Some(Wrong::OnesWhenEmpty), RX_DATA..TX_DATA) if empty => u32::MAX,
            (Some(Wrong::StrappedTo16Bits), HW_CFG) => value & !(1 << 2),
            (Some(Wrong::TimerCountsReads), GPT_CNT) => {
                self.memory += 1;
                value.wrapping_sub(self.memory - 1) & 0xFFFF
            }
            (Some(Wrong::PinsReadWhatWasWritten), GPIO_CFG) => value | self.memory,
            (Some(Wrong::AlwaysReady), PMT_CTRL) => value | READY,
            _ => value,
        };
        self.after();
        Ok(u64::from(value))
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let offset = self.place(offset);
        let width = match self.wrong {
            Some(Wrong::AnswersAnyWidth) => AccessWidth::W,
            _ => width,
        };
        let mut word = data as u32;
        let before = self.model.registers.clone();
        let unsendable = self.model.notes.unsendable;
        let cycle = (offset == MAC_CSR_CMD && word & (BUSY | MAC_READ | 0xFF) == BUSY | 6)
            .then_some(before.mac_csr_data)
            .filter(|cycle| cycle & 1 != 0);
        match (self.wrong, offset) {
            (Some(Wrong::WritesAtOnce), _) => self.model.listening = true,
            (Some(Wrong::ReadsBackTheLastWrite), TX_DATA..RX_STATUS) => self.memory = word,
            (Some(Wrong::WritesTheStatus), INT_STS) => {
                self.model.registers.int_sts = word;
                return Ok(());
            }
            (Some(Wrong::EndsOnAWord), RX_CFG) => word &= !(3 << 30),
            (Some(Wrong::NoLedPins), GPIO_CFG) => word &= !(7 << 28),
            (Some(Wrong::StaysBusy), MAC_CSR_CMD) => self.memory = word & BUSY,
            (Some(Wrong::TimesOut), E2P_CMD) if word & BUSY != 0 => self.memory = 1 << 9,
            (Some(Wrong::LoopsToTheWire), MAC_CSR_CMD) if word == BUSY | 1 => {
                self.model.registers.mac_csr_data &= !LOOPBK;
            }
            (Some(Wrong::SleepsOn), BYTE_TEST) => return Ok(()),
            (Some(Wrong::LoadsItsFilterOnce), MAC_CSR_CMD) if word == BUSY | 11 => {
                self.memory += 1;
                if self.memory > 8 {
                    word = 0;
                }
            }
            (Some(Wrong::NeverSaysGoOn), AFC_CFG) => word &= !(0xFF << 8),
            (Some(Wrong::IgnoresAPause), MAC_CSR_CMD) if word == BUSY | 8 => {
                self.model.registers.mac_csr_data &= !FCEN;
            }
            (Some(Wrong::MiiNeverWrites), _) if cycle.is_some() => {
                self.model.registers.mac_csr_data &= !0b10;
            }
            (Some(Wrong::PhySwapped), _) => {
                if let Some(cycle) = cycle {
                    let index = match (cycle >> 6) & 31 {
                        17 => 18,
                        18 => 17,
                        other => other,
                    };
                    self.model.registers.mac_csr_data = cycle & !(31 << 6) | index << 6;
                }
            }
            (Some(Wrong::StoresEveryCommand), TX_DATA..RX_STATUS)
                if self.model.tx.expects_a_buffer() && word & (1 << 13) == 0 =>
            {
                self.memory += 4;
            }
            (Some(Wrong::PinsReadWhatWasWritten), GPIO_CFG) => self.memory = word & 0b111,
            _ => {}
        }
        self.model.store(offset, width, u64::from(word))?;
        let r = &mut self.model.registers;
        match (self.wrong, offset) {
            (Some(Wrong::StaysOn), TX_CFG) if word & STOP_TX != 0 => r.tx_cfg |= TX_ON,
            (Some(Wrong::KeepsTheEnables), HW_CFG) if word & SRST != 0 => r.int_en = before.int_en,
            (Some(Wrong::SkipsTheStatusToo), RX_DP_CTL) => {
                self.model.rx.pop_status();
            }
            (Some(Wrong::KeepsTheLoad), GPT_CFG) if word & TIMER_EN == 0 => {
                r.gpt_cfg = word & 0xFFFF;
            }
            (Some(Wrong::ForgetsTheKeptBits), HW_CFG) if word & SRST != 0 => r.irq_cfg = 0,
            (Some(Wrong::KeepsReservedBits), FIFO_INT) => r.fifo_int = word,
            (Some(Wrong::LevelIsAnEdge), INT_STS) => r.int_sts &= !word,
            (Some(Wrong::SendsItAnyway), _) if self.model.notes.unsendable > unsendable => {
                self.model.sent.push(vec![0; 64]);
            }
            _ => {}
        }
        if let Some(cycle) = cycle {
            let r = &mut self.model.registers;
            match (self.wrong, (cycle >> 6) & 31, cycle & 0b10 != 0) {
                (Some(Wrong::AnotherMaker), 2, false) => r.mii_data += 1,
                (Some(Wrong::LinkOutlivesPower), 1, false) => r.mii_data |= 1 << 2,
                (Some(Wrong::LinkFlickers), 1, false) if self.memory == 0 => {
                    r.mii_data &= !(1 << 2);
                    self.memory = 1;
                }
                (Some(Wrong::ForgetsItsMode), 0, true) if before.mii_data >> 15 == 1 => {
                    self.model.phy.write(18, 0x00E1);
                }
                _ => {}
            }
        }
        self.after();
        Ok(())
    }

    /// The registers a wrong filter works with in place of the chip's own, for one access; the
    /// chip's own are returned.
    fn disguise(&mut self) -> Option<Registers> {
        let kept = self.model.registers.clone();
        let r = &mut self.model.registers;
        match self.wrong? {
            Wrong::MatchesTheLowHalf => {
                let next = self.model.arriving.front()?;
                r.addrh = u32::from(u16::from_le_bytes([next[4], next[5]]));
            }
            Wrong::LowHashAlone => r.hashh = r.hashl,
            Wrong::TagsMeanNothing => (r.vlan1, r.vlan2) = (0, 0),
            _ => return None,
        }
        Some(kept)
    }

    /// The wrong interrupt bits, after each access.
    fn after(&mut self) {
        let level = self.model.registers.fifo_int & 0xFF;
        let used = self.model.rx.statuses();
        let status = &mut self.model.registers.int_sts;
        match self.wrong {
            Some(Wrong::LevelReached) if level != 0 && used == level => {
                *status |= interrupt::RSFL;
            }
            Some(Wrong::NoCompletion) => *status &= !interrupt::TX_IOC,
            Some(Wrong::HidesTxErrors) => *status &= !interrupt::TXE,
            Some(Wrong::HidesRxErrors) => *status &= !interrupt::RXE,
            _ => {}
        }
    }

    pub fn read(&mut self, offset: u64) -> Result<u32, String> {
        let value = self.load(offset, AccessWidth::W);
        value
            .ok()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| format!("a 32-bit load at {offset:#04x} is not answered: {value:?}"))
    }

    pub fn write(&mut self, offset: u64, word: u32) -> Result<(), String> {
        self.store(offset, AccessWidth::W, u64::from(word))
            .map_err(|refusal| format!("a 32-bit store at {offset:#04x} is refused: {refusal:?}"))
    }

    /// Hold a register to one value, all 32 bits.
    pub fn reads(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        self.shows(offset, u32::MAX, wanted, why)
    }

    /// Hold the bits of `mask` in a register to those of `wanted`.
    pub fn shows(&mut self, offset: u64, mask: u32, wanted: u32, why: &str) -> Result<(), String> {
        let value = self.read(offset)? & mask;
        held(value == wanted, || {
            format!(
                "{why}: {offset:#04x} reads {value:#010x} under {mask:#010x}, not {wanted:#010x}"
            )
        })
    }

    pub fn mac(&mut self, index: u32) -> Result<u32, String> {
        self.write(MAC_CSR_CMD, BUSY | MAC_READ | index)?;
        self.shows(MAC_CSR_CMD, BUSY, 0, "a MAC read is over")?;
        self.read(MAC_CSR_DATA)
    }

    pub fn set_mac(&mut self, index: u32, word: u32) -> Result<(), String> {
        self.write(MAC_CSR_DATA, word)?;
        self.write(MAC_CSR_CMD, BUSY | index)?;
        self.shows(MAC_CSR_CMD, BUSY, 0, "a MAC write is over")
    }

    /// Hold a MAC register to one value.
    pub fn mac_reads(&mut self, index: u32, wanted: u32, why: &str) -> Result<(), String> {
        let value = self.mac(index)?;
        held(value == wanted, || {
            format!("{why}: MAC register {index} reads {value:#010x}, not {wanted:#010x}")
        })
    }

    pub fn phy(&mut self, index: u32) -> Result<u16, String> {
        self.set_mac(6, 1 << 11 | index << 6 | 1)?;
        let value = self.mac(7)?;
        u16::try_from(value).map_err(|_| format!("MII_DATA has 16 bits, not {value:#010x}"))
    }

    pub fn set_phy(&mut self, index: u32, value: u16) -> Result<(), String> {
        self.set_mac(7, u32::from(value))?;
        self.set_mac(6, 1 << 11 | index << 6 | 0b11)
    }

    /// Hold the bits of `mask` in a PHY register to those of `wanted`.
    pub fn phy_reads(
        &mut self,
        index: u32,
        mask: u16,
        wanted: u16,
        why: &str,
    ) -> Result<(), String> {
        let value = self.phy(index)? & mask;
        held(value == wanted, || {
            format!("{why}: PHY register {index} reads {value:#06x} under {mask:#06x}, not {wanted:#06x}")
        })
    }

    /// Queue a packet in one buffer, through the transmit port's first location.
    pub fn queue(&mut self, tag: u32, packet: &[u8]) -> Result<(), String> {
        let length = packet.len() as u32;
        self.write(TX_DATA, 0b11 << 12 | length)?;
        self.write(TX_DATA, tag << 16 | length)?;
        packet.chunks(4).try_for_each(|chunk| {
            let mut word = [0; 4];
            word[..chunk.len()].copy_from_slice(chunk);
            self.write(TX_DATA, u32::from_le_bytes(word))
        })
    }

    /// Hold the wire to the frames the chip has sent once time passes.
    pub fn sends(&mut self, wanted: &[Vec<u8>], why: &str) -> Result<(), String> {
        let sent = self.model.finish();
        held(sent == wanted, || {
            let lengths = |frames: &[Vec<u8>]| frames.iter().map(Vec::len).collect::<Vec<_>>();
            format!(
                "{why}: sent {:?} bytes, not {:?}",
                lengths(sent),
                lengths(wanted)
            )
        })
    }
}

/// `MAC_CR` with every frame accepted, in full duplex.
pub const EVERYTHING: u32 = 1 << 20 | 1 << 18;

/// The words a frame is read as, from its first byte.
pub fn words(frame: &[u8]) -> Vec<u32> {
    let word = |chunk: &[u8]| {
        let mut bytes = [0; 4];
        bytes[..chunk.len()].copy_from_slice(chunk);
        u32::from_le_bytes(bytes)
    };
    frame.chunks(4).map(word).collect()
}
