//! The rules that all devices of the nRF52833 share, once: the examinations, the ways to break them, and the
//! comparison of a device with its table of registers. A small device of its own shows that they hold.
use super::*;
use crate::contract::held;
use crate::expectations::{pins, steps};
use crate::registers::tests::{every_place_of, of_part};
use crate::registers::Access;
use AccessWidth::{B, D, H, W};

/// A way to break one of the shared rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fault {
    /// A 1 in a task's register starts nothing.
    TasksStandStill,
    /// Any value starts a task.
    AnyValueStarts,
    /// A task's register reads 1.
    TasksReadOne,
    /// An event's register is cleared when it is read.
    EventsFade,
    /// Any value clears an event.
    AnyValueClears,
    /// An event whose register is still 1 is not passed on.
    KeptEventsAreSilent,
    /// Every event requests the interrupt, enabled or not.
    EveryEventInterrupts,
    /// An interrupt is requested for a while after its event is cleared.
    InterruptsLinger,
    /// A write to `INTENSET` disables the others.
    SetWritesAll,
    /// `INTENSET` and `INTENCLR` read 0.
    EnabledReadsZero,
    /// An event starts no task by a shortcut.
    ShortcutsAreOpen,
    /// A load of another width, and any misaligned access, is answered.
    AnswersEverything,
    /// An offset without a register reads all ones.
    OnesInTheGaps,
    /// The reserved bits keep what is written.
    KeepsReservedBits,
    /// What can only be read is written.
    WritesWhatIsReadOnly,
}

/// What the examinations need to know of a device.
pub struct Shape<T> {
    /// A task, and how one sees that it has started.
    pub begins: (u32, fn(&mut T) -> bool),
    /// Every register of its own that can be written, with the bits that can be set in it.
    pub written: &'static [(u64, u32)],
    /// Offsets without a register.
    pub gaps: &'static [u64],
    /// Every register with bits that can only be read, and which these are.
    pub read_only: &'static [(u64, u32)],
}

/// A device behind the bus, with at most one of the shared rules broken.
pub struct Bent<T> {
    pub block: T,
    shape: Shape<T>,
    fault: Option<Fault>,
    kept: Vec<(u64, u32)>,
    /// What stores have changed of the bits that can only be read.
    changed: Vec<(u64, u32)>,
    lingers: bool,
}

impl<T: Block> Bent<T> {
    pub fn new(block: T, shape: Shape<T>, fault: Option<Fault>) -> Self {
        Self {
            block,
            shape,
            fault,
            kept: Vec::new(),
            changed: Vec::new(),
            lingers: false,
        }
    }

    fn is_task(&self, offset: u64) -> bool {
        matches!(place(self.block.kind(), offset), Place::Task(_))
    }

    fn is_event(&self, offset: u64) -> bool {
        matches!(place(self.block.kind(), offset), Place::Event(_))
    }

    pub fn load(&mut self, offset: u64, width: AccessWidth) -> Result<u64, Failure> {
        let before = self.block.signals().strays();
        let answer = self.block.load(offset, width);
        let is_stray = self.block.signals().strays() != before;
        let found = |list: &[(u64, u32)]| {
            let own = list.iter().rev().find(|(at, _)| *at == offset);
            own.map_or(0, |(_, bits)| u64::from(*bits))
        };
        match self.fault {
            Some(Fault::AnswersEverything) if answer.is_err() => Ok(0),
            Some(Fault::OnesInTheGaps) if is_stray => Ok(u32::MAX.into()),
            Some(Fault::TasksReadOne) if self.is_task(offset) => answer.and(Ok(1)),
            Some(Fault::EnabledReadsZero) if matches!(offset, INTENSET | INTENCLR) => {
                answer.and(Ok(0))
            }
            Some(Fault::KeepsReservedBits) => answer.map(|word| word | found(&self.kept)),
            Some(Fault::WritesWhatIsReadOnly) => answer.map(|word| word ^ found(&self.changed)),
            Some(Fault::EventsFade) if self.is_event(offset) && answer.is_ok() => {
                self.block.store(offset, W, 0)?;
                answer
            }
            _ => answer,
        }
    }

    pub fn store(&mut self, offset: u64, width: AccessWidth, data: u64) -> Result<(), Failure> {
        let word = data as u32;
        let mut value = data;
        match self.fault {
            Some(Fault::TasksStandStill) if self.is_task(offset) => value = 0,
            Some(Fault::AnyValueStarts) if self.is_task(offset) => value = 1,
            Some(Fault::AnyValueClears) if self.is_event(offset) => value = 0,
            Some(Fault::ShortcutsAreOpen) if offset == SHORTS => value = 0,
            Some(Fault::SetWritesAll) if offset == INTENSET && width == W => {
                self.block.store(INTENCLR, W, u32::MAX.into())?;
            }
            Some(Fault::InterruptsLinger) if self.is_event(offset) && word == 0 => {
                self.lingers = self.block.signals().is_requested();
            }
            Some(Fault::KeepsReservedBits) => {
                if let Some((at, mask)) = self.written().into_iter().find(|(at, _)| *at == offset) {
                    self.kept.push((at, word & !mask));
                }
            }
            Some(Fault::WritesWhatIsReadOnly) => {
                if let Some((at, mask)) = self.shape.read_only.iter().find(|(at, _)| *at == offset)
                {
                    let old = self.block.load(*at, W)? as u32;
                    self.changed.push((*at, (old ^ word) & mask));
                }
            }
            _ => {}
        }
        let answer = self.block.store(offset, width, value);
        match self.fault {
            Some(Fault::AnswersEverything) => Ok(()),
            _ => answer,
        }
    }

    /// The registers that can be written, the shared ones too.
    fn written(&self) -> Vec<(u64, u32)> {
        let mut all = self.shape.written.to_vec();
        if self.block.kind().has_inten {
            all.push((INTEN, self.block.kind().events));
        }
        if self.block.kind().shorts() != 0 {
            all.push((SHORTS, self.block.kind().shorts()));
        }
        all
    }

    /// An event of the device happens.
    pub fn happens(&mut self, event: u32) {
        self.block.happen(event);
    }

    /// The events that have gone to the interconnect since the last call.
    pub fn passed_on(&mut self, before: u32) -> u32 {
        let raised = self.block.signals().take_raised();
        match self.fault {
            Some(Fault::KeptEventsAreSilent) => raised & !before,
            _ => raised,
        }
    }

    pub fn is_requested(&mut self) -> bool {
        let signals = *self.block.signals();
        match self.fault {
            Some(Fault::EveryEventInterrupts) => signals.kept() != 0,
            Some(Fault::InterruptsLinger) => {
                std::mem::take(&mut self.lingers) || signals.is_requested()
            }
            _ => signals.is_requested(),
        }
    }

    pub fn writes(&mut self, offset: u64, data: u32) -> Result<(), String> {
        self.store(offset, W, data.into())
            .map_err(|failure| format!("a store at {offset:#x} is refused: {failure:?}"))
    }

    /// Hold a load to one answer.
    pub fn reads(&mut self, offset: u64, wanted: u32, why: &str) -> Result<(), String> {
        let answer = self.load(offset, W);
        held(answer == Ok(wanted.into()), || {
            format!("{why}: {offset:#x} is {answer:x?}, not {wanted:#x}")
        })
    }

    fn requests(&mut self, wanted: bool, why: &str) -> Result<(), String> {
        let is_requested = self.is_requested();
        held(is_requested == wanted, || {
            format!("{why}: the interrupt is {is_requested}")
        })
    }

    /// `TASK`: a 1 starts it.
    pub fn starts_a_task(&mut self) -> Result<(), String> {
        let (task, begins) = self.shape.begins;
        held(!begins(&mut self.block), || {
            "it has started before".to_owned()
        })?;
        self.writes(u64::from(4 * task), 1)?;
        held(begins(&mut self.block), || {
            format!("task {task} does not start")
        })
    }

    /// `TASK-OTHER`: the choice is that nothing starts.
    pub fn starts_nothing_by_another_value(&mut self) -> Result<(), String> {
        let (task, begins) = self.shape.begins;
        for data in [0, 2, 3, 0x100, u32::MAX] {
            self.writes(u64::from(4 * task), data)?;
            held(!begins(&mut self.block), || {
                format!("{data:#x} starts task {task}")
            })?;
        }
        Ok(())
    }

    /// `TASK-READ`: the choice is 0.
    pub fn reads_nothing_of_a_task(&mut self) -> Result<(), String> {
        for task in each(self.block.kind().tasks) {
            self.reads(u64::from(4 * task), 0, "a task")?;
        }
        Ok(())
    }

    /// `EVENT`: its register keeps an event until a program writes 0.
    pub fn keeps_an_event(&mut self) -> Result<(), String> {
        for event in each(self.block.kind().events) {
            self.reads(at(event), 0, "before it")?;
            self.happens(event);
            for other in each(self.block.kind().events) {
                for _ in 0..2 {
                    self.reads(at(other), u32::from(other <= event), "it stays")?;
                }
            }
        }
        for event in each(self.block.kind().events) {
            self.writes(at(event), 0)?;
            for other in each(self.block.kind().events) {
                self.reads(at(other), u32::from(other > event), "only this one goes")?;
            }
        }
        Ok(())
    }

    /// `EVENT-OTHER`: the choice is that nothing changes.
    pub fn ignores_another_value_for_an_event(&mut self) -> Result<(), String> {
        let event = self.block.kind().events.trailing_zeros();
        for was in [0, 1] {
            for data in [1, 2, 0x100, u32::MAX] {
                self.writes(at(event), data)?;
                self.reads(at(event), was, "it stays as it was")?;
            }
            self.happens(event);
        }
        Ok(())
    }

    /// `EVENT-AGAIN`: an event is one, whether its register is clear or not.
    pub fn passes_on_every_event(&mut self) -> Result<(), String> {
        let event = self.block.kind().events.trailing_zeros();
        let mut before = 0;
        for _ in 0..3 {
            self.happens(event);
            let found = self.passed_on(before);
            held(found == 1 << event, || format!("{found:#x} is passed on"))?;
            before = self.block.signals().kept();
        }
        let found = self.passed_on(0);
        held(found == 0, || format!("{found:#x} is passed on twice"))
    }

    /// `INTERRUPT`: it is requested while an event is kept that is enabled.
    pub fn requests_its_interrupt(&mut self) -> Result<(), String> {
        for event in each(self.block.kind().events) {
            self.writes(INTENSET, 1 << event)?;
            self.requests(false, "no event")?;
            self.happens(event);
            self.requests(true, "an event that is enabled")?;
            self.requests(true, "it goes on")?;
            self.writes(INTENCLR, 1 << event)?;
            self.requests(false, "not enabled any more")?;
            self.writes(INTENSET, self.block.kind().events & !(1 << event))?;
            self.requests(false, "the others are enabled")?;
            self.writes(INTENCLR, u32::MAX)?;
            self.writes(at(event), 0)?;
        }
        Ok(())
    }

    /// `INTERRUPT-END`: the choice is that the request ends with the store.
    pub fn ends_its_interrupt_at_once(&mut self) -> Result<(), String> {
        let event = self.block.kind().events.trailing_zeros();
        self.writes(INTENSET, 1 << event)?;
        self.happens(event);
        self.requests(true, "an event")?;
        self.writes(at(event), 0)?;
        self.requests(false, "it is cleared")
    }

    /// `ENABLE`: single bits are set and cleared, and the others stay.
    pub fn enables_single_interrupts(&mut self) -> Result<(), String> {
        let all = self.block.kind().events;
        let first = 1 << all.trailing_zeros();
        self.writes(INTENSET, first)?;
        self.writes(INTENSET, all & !first)?;
        self.writes(INTENSET, 0)?;
        self.reads(INTENSET, all, "both writes count")?;
        self.writes(INTENCLR, 0)?;
        self.reads(INTENSET, all, "a 0 has no effect")?;
        self.writes(INTENCLR, first)?;
        self.reads(INTENSET, all & !first, "the others stay")
    }

    /// `ENABLE-READ`: both registers read what is enabled.
    pub fn reads_what_is_enabled(&mut self) -> Result<(), String> {
        let first = 1 << self.block.kind().events.trailing_zeros();
        self.writes(INTENSET, first)?;
        self.reads(INTENSET, first, "to enable")?;
        self.reads(INTENCLR, first, "to disable")?;
        if self.block.kind().has_inten {
            self.reads(INTEN, first, "the register itself")?;
        }
        Ok(())
    }

    /// `SHORTCUT`: an event starts the task that its shortcut names, while that is enabled. `begins` says for a task
    /// how one sees that it has started; it may be asked once for each start.
    pub fn takes_its_shortcuts(&mut self, begins: fn(&mut T, u32) -> bool) -> Result<(), String> {
        for shortcut in self.block.kind().shortcuts {
            for (shorts, wanted) in [
                (0, false),
                (1 << shortcut.bit, true),
                (!(1 << shortcut.bit), false),
            ] {
                self.writes(SHORTS, shorts)?;
                self.happens(shortcut.event);
                let has_begun = begins(&mut self.block, shortcut.task);
                held(has_begun == wanted, || {
                    format!("{shortcut:?} with {shorts:#x}: {has_begun}")
                })?;
            }
        }
        Ok(())
    }

    /// `ACCESS-OTHER`: the choice is to refuse it, by the reason.
    pub fn refuses_the_rest(&mut self) -> Result<(), String> {
        self.writes(INTENSET, u32::MAX)?;
        for (offset, width, failure) in [
            (INTENCLR, B, Failure::AccessFault),
            (INTENCLR, H, Failure::AccessFault),
            (INTENCLR, D, Failure::AccessFault),
            (INTENCLR + 1, H, Failure::Misaligned),
            (INTENCLR + 2, W, Failure::Misaligned),
            (INTENCLR - 4, D, Failure::Misaligned),
        ] {
            let (loaded, stored) = (
                self.load(offset, width),
                self.store(offset, width, u64::MAX),
            );
            held(loaded == Err(failure) && stored == Err(failure), || {
                format!("{width:?} at {offset:#x}: {loaded:x?}, {stored:?}")
            })?;
        }
        self.reads(INTENSET, self.block.kind().events, "nothing was written")
    }

    /// `RESERVED`: the choice is 0, nothing kept, and counted.
    pub fn has_nothing_in_the_gaps(&mut self) -> Result<(), String> {
        for offset in self.shape.gaps {
            let before = self.block.signals().strays();
            self.writes(*offset, u32::MAX)?;
            self.reads(*offset, 0, "there is no register")?;
            let count = self.block.signals().strays() - before;
            held(count == 2, || format!("{count} noted at {offset:#x}"))?;
        }
        Ok(())
    }

    /// `RESERVED-BITS`: the choice is that they read 0 and keep nothing.
    pub fn has_no_reserved_bits(&mut self) -> Result<(), String> {
        for (at, mask) in self.written() {
            self.writes(at, u32::MAX)?;
            self.reads(at, mask, "the fields alone")?;
        }
        Ok(())
    }

    /// `READ-ONLY`: a store that asks for the opposite changes nothing.
    pub fn ignores_a_store_to_what_is_read_only(&mut self) -> Result<(), String> {
        for (at, mask) in self.shape.read_only {
            let before =
                self.load(*at, W)
                    .map_err(|failure| format!("{at:#x}: {failure:?}"))? as u32;
            self.writes(*at, before ^ mask)?;
            self.reads(*at, before, "it can only be read")?;
        }
        Ok(())
    }
}

fn each(signals: u32) -> impl Iterator<Item = u32> {
    (0..32).filter(move |signal| signals >> signal & 1 != 0)
}

fn at(event: u32) -> u64 {
    EVENTS + u64::from(4 * event)
}

/// Every place of a block, both ways and in every width, against the table in its dossier.
pub fn every_place<T: Block>(table: &str, new: impl Fn() -> T) {
    every_place_of(&of_part(table), SIZE, |way, offset, width| {
        let mut block = new();
        match way {
            Access::Write => block.store(offset, width, 0)?,
            _ => drop(block.load(offset, width)?),
        }
        Ok(block.signals().strays() == 0)
    });
}

/// The offset of a register by its name in the dossier's table. `cc3` is the one with the number 3 of an array.
pub fn offset_of(table: &str, name: &str) -> u64 {
    let array = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let registers = of_part(table);
    let named = |name: &str| registers.iter().find(|register| register.name == name);
    let register = named(name)
        .or_else(|| named(array))
        .unwrap_or_else(|| panic!("no register {name}"));
    let number = name[register.name.len()..].parse().unwrap_or(0);
    register.at
        + register
            .each
            .iter()
            .map(|each| each.apart * number)
            .sum::<u64>()
}

/// Replay `file`: each step first does its own thing, and then everything that it names is looked at. `line` is the
/// interrupt. What is neither that nor a register of `table`, `act` has to give, by its name.
pub fn replay<T: Block, A>(
    table: &str,
    file: &str,
    block: &mut T,
    stimulus: &[&[A]],
    act: impl Fn(&mut T, &A) -> Option<(&'static str, u32)>,
) {
    let steps = steps(file);
    assert_eq!(steps.len(), stimulus.len());
    for (index, (step, acts)) in steps.iter().zip(stimulus).enumerate() {
        let seen: Vec<_> = acts.iter().filter_map(|one| act(block, one)).collect();
        assert!(!step.is_empty(), "step {} pins nothing", index + 1);
        for (name, value) in step {
            let found = match seen.iter().rev().find(|(other, _)| other == name) {
                Some((_, found)) => *found,
                None if *name == "line" => block.signals().is_requested().into(),
                None => block.load(offset_of(table, name), W).unwrap() as u32,
            };
            let (mask, bits) = value
                .parse()
                .map_or_else(|_| pins(value), |bits| (u32::MAX, bits));
            assert_eq!(
                found & mask,
                bits,
                "step {}: {name} is {found:#x}",
                index + 1
            );
        }
    }
}

/// Two tasks and three events with two shortcuts, a register of 8 bits at 0x504, and one at 0x508 that can only be read.
#[derive(Default)]
struct Sample {
    signals: Signals,
    begun: u32,
    size: u32,
}

impl Block for Sample {
    fn kind(&self) -> &'static Kind {
        &Kind {
            tasks: 0b101,
            events: 1 << 1 | 1 << 2 | 1 << 17,
            shortcuts: &[
                Shortcut {
                    bit: 3,
                    event: 1,
                    task: 2,
                },
                Shortcut {
                    bit: 8,
                    event: 17,
                    task: 0,
                },
            ],
            has_inten: true,
        }
    }

    fn signals(&mut self) -> &mut Signals {
        &mut self.signals
    }

    fn start(&mut self, task: u32) {
        self.begun |= 1 << task;
        if task == 0 {
            self.happen(2);
        }
    }

    fn read(&mut self, offset: u64) -> Option<u32> {
        match offset {
            0x504 => Some(self.size),
            0x508 => Some(0x7654_3210),
            _ => None,
        }
    }

    fn write(&mut self, offset: u64, data: u32) -> Option<()> {
        match offset {
            0x504 => self.size = data & 0xFF,
            0x508 => {}
            _ => return None,
        }
        Some(())
    }
}

impl Sample {
    /// Whether the task has started since the last question.
    fn has_begun(&mut self, task: u32) -> bool {
        std::mem::take(&mut self.begun) >> task & 1 != 0
    }
}

fn sample(fault: Option<Fault>) -> Bent<Sample> {
    let shape = Shape {
        begins: (2, |sample: &mut Sample| sample.has_begun(2)),
        written: &[(0x504, 0xFF)],
        gaps: &[
            0x4, 0xC, 0x7C, 0x80, 0x100, 0x10C, 0x140, 0x180, 0x204, 0x30C, 0x500, 0xFFC,
        ],
        read_only: &[(0x508, u32::MAX)],
    };
    Bent::new(Sample::default(), shape, fault)
}

type Examination = fn(&mut Bent<Sample>) -> Result<(), String>;

#[test]
fn each_examination_finds_its_own_fault() {
    let pairs: [(Examination, Fault); 15] = [
        (Bent::starts_a_task, Fault::TasksStandStill),
        (Bent::starts_nothing_by_another_value, Fault::AnyValueStarts),
        (Bent::reads_nothing_of_a_task, Fault::TasksReadOne),
        (Bent::keeps_an_event, Fault::EventsFade),
        (
            Bent::ignores_another_value_for_an_event,
            Fault::AnyValueClears,
        ),
        (Bent::passes_on_every_event, Fault::KeptEventsAreSilent),
        (Bent::requests_its_interrupt, Fault::EveryEventInterrupts),
        (Bent::ends_its_interrupt_at_once, Fault::InterruptsLinger),
        (Bent::enables_single_interrupts, Fault::SetWritesAll),
        (Bent::reads_what_is_enabled, Fault::EnabledReadsZero),
        (
            |bent| bent.takes_its_shortcuts(Sample::has_begun),
            Fault::ShortcutsAreOpen,
        ),
        (Bent::refuses_the_rest, Fault::AnswersEverything),
        (Bent::has_nothing_in_the_gaps, Fault::OnesInTheGaps),
        (Bent::has_no_reserved_bits, Fault::KeepsReservedBits),
        (
            Bent::ignores_a_store_to_what_is_read_only,
            Fault::WritesWhatIsReadOnly,
        ),
    ];
    // An event that fades is not kept for the examinations after it either, what is enabled and which shortcuts are
    // there cannot be read back, and a task is read like a place without a register.
    let also: [(Fault, &[Fault]); 4] = [
        (Fault::ShortcutsAreOpen, &[Fault::KeepsReservedBits]),
        (Fault::OnesInTheGaps, &[Fault::TasksReadOne]),
        (Fault::EventsFade, &[Fault::AnyValueClears]),
        (
            Fault::EnabledReadsZero,
            &[Fault::SetWritesAll, Fault::AnswersEverything],
        ),
    ];
    for (examination, own) in pairs {
        assert_eq!(examination(&mut sample(None)), Ok(()), "{own:?}");
        for (_, fault) in pairs {
            let answer = examination(&mut sample(Some(fault)));
            let is_known = also
                .iter()
                .any(|(first, others)| *first == fault && others.contains(&own));
            assert_eq!(
                answer.is_err(),
                fault == own || is_known,
                "{own:?} and {fault:?}: {answer:?}"
            );
        }
    }
}

#[test]
fn a_device_has_four_kibibytes() {
    // §6.1.1: "Every peripheral is assigned a fixed block of 0x1000 bytes of address space".
    assert_eq!(SIZE, 0x4000_1000 - 0x4000_0000);
}

#[test]
fn a_task_can_make_an_event_and_a_shortcut_goes_on_from_there() {
    let mut sample = Sample::default();
    sample.store(SHORTS, W, 1 << 8).unwrap();
    sample.happen(17);
    assert_eq!(sample.begun, 1, "the shortcut");
    assert_eq!(
        sample.signals.kept(),
        1 << 17 | 1 << 2,
        "the event of the task"
    );
    assert_eq!(sample.signals.take_raised(), 1 << 17 | 1 << 2);
    assert_eq!(sample.signals.take_raised(), 0);
}

#[test]
fn a_device_without_events_has_none_of_the_shared_registers() {
    struct Bare(Signals);
    impl Block for Bare {
        fn kind(&self) -> &'static Kind {
            &Kind {
                tasks: 0,
                events: 0,
                shortcuts: &[],
                has_inten: false,
            }
        }
        fn signals(&mut self) -> &mut Signals {
            &mut self.0
        }
        fn start(&mut self, task: u32) {
            panic!("there is no task {task}");
        }
        fn read(&mut self, _offset: u64) -> Option<u32> {
            None
        }
        fn write(&mut self, _offset: u64, _data: u32) -> Option<()> {
            None
        }
    }
    let mut bare = Bare(Signals::new());
    for (count, offset) in (0..SIZE).step_by(4).enumerate() {
        assert_eq!(bare.store(offset, W, 1), Ok(()));
        assert_eq!(bare.load(offset, W), Ok(0));
        assert_eq!(bare.0.strays(), 2 * (count as u64 + 1), "{offset:#x}");
    }
}
