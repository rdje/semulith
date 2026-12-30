//! Memories that each break one of the contract's 44 obligations, for its negative checks.
use super::super::*;

/// Longer than any write takes.
const TO_ERASE_ALL: u64 = 100 * TO_ERASE_MIB;

/// A memory that breaks one obligation and is the model in everything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wrong {
    /// A command goes on when the select pin has risen and fallen again.
    GoesOnAfterTheRise,
    /// A command is taken while the select pin is high.
    HearsWithoutItsPin,
    /// Clock mode 3 is not taken.
    TakesOnlyModeZero,
    /// The clock modes 1 and 2 are taken.
    TakesEveryMode,
    /// The first byte of an address is its lowest.
    LowestAddressByteFirst,
    /// A read gives the same byte again and again.
    StaysAtItsByte,
    /// Behind the last byte everything reads FFh.
    OnesBehindTheEnd,
    /// `0Bh` has no pause.
    FastWithoutAPause,
    /// `3Bh` gives its data over one line.
    DualOverOneLine,
    /// `6Bh` gives its data over two lines.
    QuadOverTwoLines,
    /// `BBh` has a pause after its mode bits.
    DualAddressPausesLonger,
    /// `EBh` has a pause of 2 clocks after its mode bits.
    QuadAddressPausesShorter,
    /// A read needs its command, whatever the mode bits of the one before.
    AlwaysNeedsItsCommand,
    /// The mode bits `F0h` let the next read begin without its command.
    GoesOnForEver,
    /// So do `A5h`.
    TakesOtherModeBits,
    /// While it waits for an address it takes nothing but frames over its own lines.
    TakesOnlyItsOwnFrames,
    /// A read that is cut off before its mode bits is the last one without a command.
    EndsWithACutRead,
    /// The second status register is empty.
    HasNoQuadBit,
    /// The commands over four lines are not taken.
    QuadIsNotEnabled,
    /// A pause that is too long is taken for the right one.
    CutsALongPause,
    /// The status is given once.
    StatusOnce,
    /// The last 64 KiB cannot be written.
    ProtectsItsLastBlock,
    /// `06h` does nothing.
    EnableDoesNothing,
    /// `04h` does nothing.
    DisableDoesNothing,
    /// A write needs no `06h`.
    WritesWithoutTheEnable,
    /// Writing stays enabled after a write.
    StaysEnabled,
    /// `02h` programs its first byte only.
    ProgramsOneByte,
    /// Programming goes on in the next page.
    LeavesItsPage,
    /// Programming turns zeros into ones.
    ProgramsOnes,
    /// `02h` without data disables writing.
    NothingUsesTheEnable,
    /// A block that is erased begins at the address.
    ErasesFromTheAddressOn,
    /// `60h` is not known.
    KnowsOneCodeForAll,
    /// A part of a byte counts as a whole one.
    TakesPartsOfAByte,
    /// Bytes that follow a command without data do not matter.
    IgnoresWhatFollows,
    /// Commands are taken while a write is in progress.
    AnswersWhileItWrites,
    /// A write takes no time.
    WritesAtOnce,
    /// A reset leaves writing enabled.
    ResetKeepsTheEnable,
    /// `99h` alone resets the memory.
    ResetNeedsNoPair,
    /// A reset takes no time.
    IsReadyAfterTheReset,
    /// A reset ends a write that is in progress.
    ResetEndsAWrite,
    /// A reset erases the memory.
    ResetErases,
    /// `9Fh` is answered with the name of another memory.
    SaysItIsAnotherMemory,
    /// The memory has 2 MiB.
    HasTwoMegabytes,
    /// A new memory has zeros.
    IsNewWithZeros,
}

/// The memory under examination: the model, or the model with one thing wrong.
pub struct Port {
    pub flash: Flash,
    wrong: Option<Wrong>,
    /// The name of another memory, as far as it has not been said.
    name: Vec<u8>,
}

/// What the memory has before the select pin moves. The bytes only for whom they matter.
struct Before {
    command: Option<Shape>,
    heard: u32,
    address: u32,
    page: Vec<u8>,
    writes: bool,
    left: u64,
    bytes: Vec<u8>,
}

impl Port {
    pub fn new(content: &[(usize, &[u8])], wrong: Option<Wrong>) -> Self {
        Self::on(Flash::new(), content, wrong)
    }

    pub fn on(mut flash: Flash, content: &[(usize, &[u8])], wrong: Option<Wrong>) -> Self {
        if wrong == Some(Wrong::IsNewWithZeros) {
            flash.bytes.fill(0);
        }
        for (at, bytes) in content {
            assert!(flash.put(*at, bytes));
        }
        let name = Vec::new();
        Self { flash, wrong, name }
    }

    fn is(&self, wrong: Wrong) -> bool {
        self.wrong == Some(wrong)
    }

    pub fn passes(&mut self, hz: u64) {
        let was_busy = self.flash.left != 0 && !self.flash.is_resetting;
        self.flash.passes(hz);
        if self.is(Wrong::StaysEnabled) && was_busy && self.flash.left == 0 {
            self.flash.writes = true;
        }
    }

    pub fn select(&mut self, is_high: bool) {
        let rises = self.flash.is_selected && is_high;
        let before = Before {
            command: self.flash.command,
            heard: self.flash.heard,
            address: self.flash.address,
            page: self.flash.page.clone(),
            writes: self.flash.writes,
            left: self.flash.left,
            bytes: match self.wrong {
                Some(Wrong::LeavesItsPage | Wrong::ErasesFromTheAddressOn) => {
                    self.flash.bytes.clone()
                }
                _ => Vec::new(),
            },
        };
        let code = before.command.map(|shape| shape.command);
        let is_write = matches!(
            code,
            Some(PROGRAM | ERASE_4K | ERASE_32K | ERASE_64K | ERASE_ALL | ERASE_ALL_TOO)
        );
        let at = before.address as usize % SIZE;
        if rises {
            match self.wrong {
                Some(Wrong::ProtectsItsLastBlock) if is_write && at >= SIZE - 0x1_0000 => {
                    self.flash.writes = false;
                }
                Some(Wrong::WritesWithoutTheEnable) if is_write => self.flash.writes = true,
                Some(Wrong::ProgramsOneByte) => self.flash.page.truncate(1),
                Some(Wrong::ResetNeedsNoPair) => self.flash.resets = true,
                _ => {}
            }
        }
        self.flash.select(is_high.into());
        match self.wrong {
            Some(Wrong::AlwaysNeedsItsCommand) if !is_high => {
                self.flash.command = None;
                self.flash.is_open = false;
            }
            Some(Wrong::EndsWithACutRead) if rises && before.heard < 32 => {
                self.flash.goes_on = None
            }
            _ => {}
        }
        if !rises {
            if self.is(Wrong::GoesOnAfterTheRise) && before.command.is_some() {
                self.flash.command = before.command;
                self.flash.heard = before.heard;
            }
            return;
        }
        let has_begun = self.flash.left != 0 && before.left == 0 && !self.flash.is_resetting;
        match self.wrong {
            Some(Wrong::GoesOnAfterTheRise) => {
                self.flash.command = before.command;
                self.flash.heard = before.heard;
            }
            Some(Wrong::EnableDoesNothing) if code == Some(ENABLE) => self.flash.writes = false,
            Some(Wrong::DisableDoesNothing) if code == Some(DISABLE) => {
                self.flash.writes = before.writes;
            }
            Some(Wrong::NothingUsesTheEnable)
                if code == Some(PROGRAM) && before.page.is_empty() =>
            {
                self.flash.writes = false;
            }
            Some(Wrong::LeavesItsPage) if code == Some(PROGRAM) && has_begun => {
                self.flash.bytes = before.bytes;
                for (index, byte) in before.page.iter().enumerate() {
                    self.flash.bytes[at + index] &= byte;
                }
            }
            Some(Wrong::ProgramsOnes) if code == Some(PROGRAM) && has_begun => {
                self.flash.bytes[at..at + before.page.len()].copy_from_slice(&before.page);
            }
            Some(Wrong::ErasesFromTheAddressOn) if has_begun => {
                let size = match code {
                    Some(ERASE_4K) => 0x1000,
                    Some(ERASE_32K) => 0x8000,
                    _ => 0x1_0000,
                };
                self.flash.bytes = before.bytes;
                self.flash.bytes[at..at + size].fill(0xFF);
            }
            Some(Wrong::WritesAtOnce) if has_begun => self.flash.waits(TO_ERASE_ALL),
            Some(Wrong::IsReadyAfterTheReset) if self.flash.is_resetting => {
                self.flash.waits(TO_RESET);
            }
            Some(Wrong::ResetKeepsTheEnable) if self.flash.is_resetting => {
                self.flash.waits(TO_RESET);
                self.flash.writes = before.writes;
            }
            Some(Wrong::ResetErases) if self.flash.is_resetting => self.flash.bytes.fill(0xFF),
            _ => {}
        }
    }

    pub fn transfer(&mut self, mut frame: Frame) -> u8 {
        let is_first = self.flash.command.is_none() && self.flash.heard == 0;
        let code = self.flash.command.map(|shape| shape.command);
        let has_address = self.flash.heard >= 24;
        let is_high = !self.flash.is_selected;
        match self.wrong {
            Some(Wrong::HearsWithoutItsPin) => self.flash.is_selected = true,
            Some(Wrong::TakesOnlyModeZero) if frame.mode == 3 => frame.mode = 1,
            Some(Wrong::TakesEveryMode) => frame.mode = 0,
            Some(Wrong::TakesPartsOfAByte) => frame.bits = 8,
            Some(Wrong::QuadIsNotEnabled)
                if is_first && matches!(frame.sent, Some(0x6B | 0xEB)) =>
            {
                frame.sent = Some(0xFF);
            }
            Some(Wrong::KnowsOneCodeForAll) if is_first && frame.sent == Some(ERASE_ALL_TOO) => {
                frame.sent = Some(0xFF);
            }
            Some(Wrong::ResetEndsAWrite) if is_first && frame.sent == Some(ENABLE_RESET) => {
                self.flash.waits(TO_ERASE_ALL);
            }
            Some(Wrong::CutsALongPause) if has_address && self.flash.pause > 0 => {
                self.flash.pause = self.flash.pause.max(frame.bits.div_ceil(frame.lanes));
            }
            Some(Wrong::GoesOnForEver) if has_address && frame.sent == Some(0xF0) => {
                frame.sent = Some(0xA0)
            }
            Some(Wrong::TakesOtherModeBits) if has_address && frame.sent == Some(0xA5) => {
                frame.sent = Some(0xA0);
            }
            Some(Wrong::TakesOnlyItsOwnFrames) if self.flash.is_open => {
                let lanes = self.flash.command.map_or(0, |shape| shape.address);
                if !has_address && frame.lanes != lanes {
                    return 0xFF;
                }
            }
            Some(Wrong::IgnoresWhatFollows) => {
                let shape = self.flash.command;
                if shape.is_some_and(|shape| shape.data == 0 && (shape.address == 0 || has_address))
                {
                    return 0xFF;
                }
            }
            Some(Wrong::SaysItIsAnotherMemory) => {
                if is_first {
                    self.name = if frame.sent == Some(0x9F) {
                        vec![0x18, 0x40, 0xEF]
                    } else {
                        Vec::new()
                    };
                } else if let Some(byte) = self.name.pop() {
                    return byte;
                }
            }
            _ => {}
        }
        let (left, address) = (self.flash.left, self.flash.address);
        // The time that is left does not change here, whatever the memory makes of the frame.
        if self.is(Wrong::AnswersWhileItWrites) && is_first && frame.sent != Some(READ_STATUS) {
            self.flash.left = 0;
        }
        let answer = self.flash.transfer(frame);
        self.flash.left = left;
        if self.is(Wrong::HearsWithoutItsPin) && is_high {
            self.flash.is_selected = false;
        }
        if is_first {
            self.reshape();
            return answer;
        }
        let is_read =
            code.is_some_and(|code| matches!(code, 0x03 | 0x0B | 0x3B | 0x6B | 0xBB | 0xEB));
        match self.wrong {
            Some(Wrong::LowestAddressByteFirst) if !has_address && self.flash.heard == 24 => {
                let [_, high, middle, low] = self.flash.address.to_be_bytes();
                self.flash.address = u32::from_be_bytes([0, low, middle, high]);
            }
            Some(Wrong::HasTwoMegabytes) if self.flash.heard >= 24 => self.flash.address %= 2 << 20,
            Some(Wrong::StaysAtItsByte) if is_read && has_address => self.flash.address = address,
            Some(Wrong::OnesBehindTheEnd) if is_read && has_address && address as usize >= SIZE => {
                return 0xFF;
            }
            Some(Wrong::HasNoQuadBit) if code == Some(READ_STATUS_2) => return 0,
            Some(Wrong::StatusOnce) if code == Some(READ_STATUS) => {
                self.flash.command = None;
                self.flash.heard = u32::MAX;
            }
            _ => {}
        }
        answer
    }

    /// The form of the command whose code has just come, for a memory that has another one.
    fn reshape(&mut self) {
        let Some(shape) = &mut self.flash.command else {
            return;
        };
        match (self.wrong, shape.command) {
            (Some(Wrong::FastWithoutAPause), 0x0B) => shape.pause = 0,
            (Some(Wrong::DualOverOneLine), 0x3B) => shape.data = 1,
            (Some(Wrong::QuadOverTwoLines), 0x6B) => shape.data = 2,
            (Some(Wrong::DualAddressPausesLonger), 0xBB) => shape.pause = 8,
            (Some(Wrong::QuadAddressPausesShorter), 0xEB) => shape.pause = 4,
            _ => return,
        }
        self.flash.pause = shape.pause;
    }
}
