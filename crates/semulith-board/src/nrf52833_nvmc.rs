//! The flash of the nRF52833 and its controller, NVMC (product specification, §4.3), unit `nrf52833-nvmc-lab-v0`:
//! 128 pages of 4 KiB for programs, one more place for the settings of a user, and a cache for instructions.
//!
//! An erased word has 1 in every bit. A store writes zeros into it, and only an erase makes ones again. Both take time.
//! A processor that fetches its instructions from the flash stands still in the meantime.
//!
//! The memory itself is here, too. The processor's loads read [`Flash::code`] and [`Flash::user`], its stores go to
//! [`Flash::program`], and each fetch of an instruction tells the cache with [`Flash::fetch`].
//!
//! The product specification leaves these points open. A board that composes the block answers each in its
//! `board.sexp`; until one does, the model does this:
//!
//! - `ACCESS-OTHER`, `RESERVED`: as [`crate::nrf52_bus`] says. `RESERVED-BITS`: they read 0 and ignore writes.
//! - `ERASE-READ`: the registers that start an erase read 0.
//! - `TIMES`: every operation takes the greatest time that the table allows.
//! - `WRITE-DISABLED`: a store while writing is not enabled does nothing.
//! - `WRITE-OFTEN`: a third write to a word is like the first two.
//! - `WRITE-THIRD`: a store waits while one is written and another one kept.
//! - `NEXT-ERASE`: no word is kept for later during an erase.
//! - `WHEN`: a word and a page change at the end of their time, and read as before until then.
//! - `ERASE-DISABLED`, `ERASE-BUSY`: an erase that is not enabled, or during an operation, does nothing.
//! - `ERASE-INSIDE`: an address inside of a page stands for the page.
//! - `ERASE-OUTSIDE`: an address behind the last page erases nothing.
//! - `LOW-LATE`: an operation that has begun goes on when the supply falls.
//! - `PART-CONTENT`: a page keeps its content until it is erased completely.
//! - `PART-TOTAL`: every complete erase of a page sets its total to 0, and nothing else does.
//! - `PART-ZERO`: a part of 0 ms does nothing.
//! - `CONFIG-THREE`: the value 3 enables nothing.
//! - `CONFIG-BUSY`: an operation goes on when `CONFIG` changes.
//! - `CACHE-SHAPE`: the cache has 128 lines of 16 bytes, and the address alone says which line is used.
//! - `COUNT-WRITE`: a write of anything but 0 to a counter does nothing.
//! - `COUNT-OFF`: nothing is counted while the cache is disabled.
//! - `RESET-BUSY`: a reset ends an operation, and its word or page stays as it was.
use crate::nrf52_bus::{Block, Kind, Signals};
use semulith_core::env::AccessWidth;

/// Offset of the register that says whether an operation is over.
pub const READY: u64 = 0x400;
/// Of the one that says whether a further word can be written.
pub const READYNEXT: u64 = 0x408;
/// Of the register that enables writing or erasing.
pub const CONFIG: u64 = 0x504;
/// Of the register that erases a page. `ERASEPCR1` is another name for it.
pub const ERASEPAGE: u64 = 0x508;
/// Of the one that erases everything.
pub const ERASEALL: u64 = 0x50C;
/// Of an older one that erases a page.
pub const ERASEPCR0: u64 = 0x510;
/// Of the one that erases the user's settings.
pub const ERASEUICR: u64 = 0x514;
/// Of the register that erases a page for a part of the time.
pub const ERASEPAGEPARTIAL: u64 = 0x518;
/// Of the length of such a part, in milliseconds.
pub const ERASEPAGEPARTIALCFG: u64 = 0x51C;
/// Of the settings of the cache.
pub const ICACHECNF: u64 = 0x540;
/// Of the count of fetches that found their instruction in the cache.
pub const IHIT: u64 = 0x548;
/// Of the count of those that did not.
pub const IMISS: u64 = 0x54C;

/// Bytes of a page.
pub const PAGE: usize = 0x1000;
/// Pages for programs.
pub const PAGES: usize = 128;
/// Bytes of the user's settings (§4.5): the last register is at `0x304`.
pub const USER: usize = 0x308;

/// Values of [`CONFIG`].
const WRITES: u32 = 1;
const ERASES: u32 = 2;
/// The bits of [`ICACHECNF`].
const ENABLED: u32 = 1;
const COUNTS: u32 = 1 << 8;

/// Cycles of 16 MHz for a word: 42.5 microseconds (§4.3.11.1).
const WORD_TIME: u64 = 680;
/// For a page: 87.5 milliseconds.
const PAGE_TIME: u64 = 1_400_000;
/// For everything: 173 milliseconds.
const ALL_TIME: u64 = 2_768_000;
/// For each millisecond of a partial erase: 1.09 milliseconds.
const PART_TIME: u64 = 17_440;
/// Milliseconds of partial erases after which a page is erased. The table has 87.5, and the parts are whole ones.
const COMPLETE: u32 = 88;

/// Bytes of a line of the cache, and how many lines it has.
const LINE: u32 = 16;
const LINES: usize = 128;

/// One of the two places that can be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    /// The pages for programs, from address 0 on.
    Code,
    /// The user's settings, from `0x1000_1000` on.
    User,
}

/// What becomes of a store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stored {
    /// The word is being written, or it is the next one.
    Taken,
    /// Nothing happens.
    Ignored,
    /// The processor has to try it again.
    Waits,
    /// It ends in a hard fault.
    Faults,
}

/// A word on its way.
type Word = (Area, usize, u32);

/// An operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    Write(Word),
    Page(usize),
    /// A part of an erase, in milliseconds.
    Part(usize, u32),
    All,
    User,
}

/// The flash with its controller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flash {
    signals: Signals,
    code: Vec<u8>,
    user: Vec<u8>,
    /// The user's settings as they were at the last reset.
    settings: Vec<u8>,
    /// `CONFIG`, `ERASEPAGEPARTIALCFG` and `ICACHECNF`.
    config: u32,
    part: u32,
    cache: u32,
    /// `IHIT` and `IMISS`.
    hits: u32,
    misses: u32,
    /// What goes on, with the cycles that are left, and the word that is written after it.
    work: Option<(Work, u64)>,
    next: Option<Word>,
    /// Milliseconds of partial erases, for each page.
    totals: [u32; PAGES],
    /// Which line of the memory each line of the cache has.
    lines: [Option<u32>; LINES],
    /// The supply is too low, and the settings of the user are protected.
    is_low: bool,
    is_protected: bool,
}

impl Default for Flash {
    fn default() -> Self {
        Self::new()
    }
}

impl Flash {
    /// A flash that is erased, after a reset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            signals: Signals::new(),
            code: vec![0xFF; PAGE * PAGES],
            user: vec![0xFF; USER],
            settings: vec![0xFF; USER],
            config: 0,
            part: 10,
            cache: 0,
            hits: 0,
            misses: 0,
            work: None,
            next: None,
            totals: [0; PAGES],
            lines: [None; LINES],
            is_low: false,
            is_protected: false,
        }
    }

    /// The chip is reset. The memory stays, and the user's settings count from now on.
    pub fn reset(&mut self) {
        self.settings.clone_from(&self.user);
        (self.config, self.part, self.cache) = (0, 10, 0);
        (self.hits, self.misses) = (0, 0);
        (self.work, self.next) = (None, None);
        self.lines = [None; LINES];
    }

    /// The pages for programs.
    #[must_use]
    pub fn code(&self) -> &[u8] {
        &self.code
    }

    /// The same for a tool that puts a program there before the chip starts.
    pub fn code_mut(&mut self) -> &mut [u8] {
        &mut self.code
    }

    /// The user's settings as a load reads them.
    #[must_use]
    pub fn user(&self) -> &[u8] {
        &self.user
    }

    /// The same for a tool. They count after the next reset.
    pub fn user_mut(&mut self) -> &mut [u8] {
        &mut self.user
    }

    /// The user's settings that count: those of the last reset.
    #[must_use]
    pub fn settings(&self) -> &[u8] {
        &self.settings
    }

    /// Whether the supply is too low, by the early warning of [`crate::nrf52833_power`].
    pub fn supply_is_low(&mut self, is_low: bool) {
        self.is_low = is_low;
    }

    /// Whether the access port is protected.
    pub fn protect(&mut self, is_protected: bool) {
        self.is_protected = is_protected;
    }

    /// Whether a processor stands still that executes the instruction at `address`: it does so in the flash.
    #[must_use]
    pub fn halts(&self, address: u32) -> bool {
        self.work.is_some() && (address as usize) < self.code.len()
    }

    /// Whether an operation goes on.
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        self.work.is_some()
    }

    /// Whether the cache is on.
    #[must_use]
    pub const fn caches(&self) -> bool {
        self.cache & ENABLED != 0
    }

    /// Whether a further word can be written: nothing goes on, or a first word is written and no second one is kept.
    fn takes_a_word(&self) -> bool {
        match self.work {
            None => true,
            Some((Work::Write(_), _)) => self.next.is_none(),
            Some(_) => false,
        }
    }

    /// A store of the processor.
    pub fn program(&mut self, area: Area, offset: usize, width: AccessWidth, data: u32) -> Stored {
        if width != AccessWidth::W || !offset.is_multiple_of(4) {
            return Stored::Faults;
        }
        if self.config != WRITES || offset >= self.place(area).len() {
            return Stored::Ignored;
        }
        if self.is_low {
            return Stored::Faults;
        }
        if !self.takes_a_word() {
            return Stored::Waits;
        }
        let word = (area, offset, data);
        if self.work.is_none() {
            self.work = Some((Work::Write(word), WORD_TIME));
        } else {
            self.next = Some(word);
        }
        Stored::Taken
    }

    fn place(&mut self, area: Area) -> &mut [u8] {
        match area {
            Area::Code => &mut self.code,
            Area::User => &mut self.user,
        }
    }

    /// So many cycles of 16 MHz pass.
    pub fn advance(&mut self, mut cycles: u64) {
        while let Some((work, left)) = self.work {
            if cycles < left {
                self.work = Some((work, left - cycles));
                return;
            }
            cycles -= left;
            self.finish(work);
            let next = self.next.take();
            self.work = next.map(|word| (Work::Write(word), WORD_TIME));
        }
    }

    /// The end of an operation: now the memory changes.
    fn finish(&mut self, work: Work) {
        match work {
            Work::Write((area, offset, data)) => {
                let bytes = &mut self.place(area)[offset..offset + 4];
                for (byte, new) in bytes.iter_mut().zip(data.to_le_bytes()) {
                    *byte &= new;
                }
            }
            Work::Page(page) => self.erase(page),
            Work::Part(page, part) => {
                self.totals[page] += part;
                if self.totals[page] >= COMPLETE {
                    self.erase(page);
                }
            }
            Work::All => {
                (0..PAGES).for_each(|page| self.erase(page));
                self.user.fill(0xFF);
            }
            Work::User => self.user.fill(0xFF),
        }
    }

    fn erase(&mut self, page: usize) {
        self.code[page * PAGE..][..PAGE].fill(0xFF);
        self.totals[page] = 0;
    }

    /// An erase begins, if one can.
    fn begin(&mut self, work: Work, time: u64) {
        if self.config == ERASES && !self.is_low && self.work.is_none() && time != 0 {
            self.work = Some((work, time));
        }
    }

    /// An erase of the page that has an address.
    fn begin_page(&mut self, address: u32, part: Option<u32>) {
        let page = address as usize / PAGE;
        if page < PAGES {
            match part {
                None => self.begin(Work::Page(page), PAGE_TIME),
                Some(part) => self.begin(Work::Part(page, part), u64::from(part) * PART_TIME),
            }
        }
    }

    /// The processor fetches an instruction at `address`. The answer is whether the cache has it.
    pub fn fetch(&mut self, address: u32) -> bool {
        if self.cache & ENABLED == 0 {
            return false;
        }
        let line = address / LINE;
        let slot = &mut self.lines[line as usize % LINES];
        let is_hit = *slot == Some(line);
        if !matches!(self.config, WRITES | ERASES) {
            *slot = Some(line);
        }
        if self.cache & COUNTS != 0 {
            let count = if is_hit {
                &mut self.hits
            } else {
                &mut self.misses
            };
            *count = count.saturating_add(1);
        }
        is_hit
    }
}

static KIND: Kind = Kind {
    tasks: 0,
    events: 0,
    shortcuts: &[],
    has_inten: false,
};

impl Block for Flash {
    fn kind(&self) -> &'static Kind {
        &KIND
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, _task: u32) {}

    fn read(&mut self, offset: u64) -> Option<u32> {
        Some(match offset {
            READY => self.work.is_none().into(),
            READYNEXT => self.takes_a_word().into(),
            CONFIG => self.config,
            ERASEPAGEPARTIALCFG => self.part,
            ICACHECNF => self.cache,
            IHIT => self.hits,
            IMISS => self.misses,
            // The five for an erase can only be written.
            _ => return None,
        })
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            CONFIG => {
                self.config = data & 3;
                if matches!(self.config, WRITES | ERASES) {
                    self.lines = [None; LINES];
                }
            }
            ERASEPAGE | ERASEPCR0 => self.begin_page(data, None),
            ERASEPAGEPARTIAL => self.begin_page(data, Some(self.part)),
            ERASEALL if data & 1 == 1 => self.begin(Work::All, ALL_TIME),
            ERASEUICR if data & 1 == 1 && !self.is_protected => {
                self.begin(Work::User, PAGE_TIME);
            }
            ERASEALL | ERASEUICR => {}
            ERASEPAGEPARTIALCFG => self.part = data & 0x7F,
            ICACHECNF => {
                self.cache = data & (ENABLED | COUNTS);
                if self.cache & ENABLED == 0 {
                    self.lines = [None; LINES];
                }
            }
            IHIT if data == 0 => self.hits = 0,
            IMISS if data == 0 => self.misses = 0,
            IHIT | IMISS => {}
            // The two for the state can only be read.
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod checks;
#[cfg(test)]
mod tests;
