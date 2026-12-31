//! A machine that is put together from a board's description.
//!
//! [`Plan`] is what the description says (`profiles/<board>/board.sexp`): the regions of the address
//! space, what stands in each, how the devices reach the hart, and the clocks. It is generated, so a new
//! board of known parts needs no code of its own. [`Assembled`] is the machine. The boards that were
//! written by hand are its judges: from their descriptions it does what they do, to the last value of
//! their state (`BOARD-COMPOSE.3`).
//!
//! Between two steps of the hart, in this order: the timer block and the clocks go on, each disk works if it is time, each
//! network card sends a packet if it is time and receives what arrives now, the devices' lines reach the
//! interrupt controller, and the hart is handed its inputs.
use crate::bus::{self, OutsideRam, Region};
use crate::carry::{Carrier, Carry, Damaged};
use crate::clint::Clint;
use crate::computer::{NotOnTheWire, Passage, Turn, Wire};
use crate::finisher::Finisher;
use crate::goldfish::Goldfish;
use crate::plic::{Plic, Shape};
use crate::ram::Ram;
use crate::virtboard::{Line, Stop};
use crate::virtio_blk::{Memory, VirtioBlk};
use crate::virtio_net::VirtioNet;
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};
use semulith_core::exec_rv64gc::{HartObserver, NoHartObserver};
use semulith_core::inputs::Inputs;
use semulith_core::state_rv64gc::ArchitecturalState;

/// A board's description, as the machine needs it.
#[derive(Debug)]
pub struct Plan {
    /// The board's name.
    pub board: &'static str,
    /// Steps of the hart in a second of the board's time.
    pub steps_hz: u64,
    /// Steps of the hart in one tick of `mtime`.
    pub steps_per_tick: u64,
    /// How many steps after they change the timer block's two levels reach the hart.
    pub level_delay: u32,
    /// What answers where. Programs are loaded into the first RAM.
    pub places: &'static [Place],
}

/// The boards whose machine can be put together from their description.
pub static PLANS: [&Plan; 4] = [
    &crate::virtboard::map::PLAN,
    &crate::computer::map::PLAN,
    &crate::oddboard::map::PLAN,
    &crate::clockboard::map::PLAN,
];

/// A region and what stands in it.
#[derive(Debug)]
pub struct Place {
    /// Its name on the board.
    pub name: &'static str,
    /// Its addresses.
    pub region: Region,
    /// What is there.
    pub part: Part,
}

/// What can stand in a region.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    /// Memory that programs write.
    Ram {
        /// After a reset each aligned word of 4 bytes holds the complement of its own address, and not 0.
        complemented: bool,
    },
    /// Memory that no program writes: the board's boot program. Its last 8 bytes hold the address of the
    /// loaded program's first instruction. The hart begins at its first byte.
    BootRom {
        /// The program, before that address.
        words: &'static [u32],
    },
    /// A 16550 serial port with a terminal at its other end.
    Serial {
        /// The bytes from one register to the next.
        apart: u64,
        /// The clock at its input.
        input_hz: u64,
        /// Its source of the interrupt controller, if it has one.
        source: Option<usize>,
    },
    /// The timer block of one hart.
    Timer,
    /// The test device.
    Finisher,
    /// A clock that knows the date.
    Clock {
        /// The date at which it is switched on, in nanoseconds since the beginning of 1970.
        starts_at: u64,
        /// Its source of the interrupt controller, if it has one.
        source: Option<usize>,
    },
    /// The interrupt controller.
    Controller {
        /// Its sources, contexts and bits of priority.
        shape: Shape,
        /// The numbers of its contexts for machine and supervisor mode.
        contexts: [usize; 2],
        /// So many steps after a program has completed a source it may ask again.
        rest: u32,
    },
    /// A disk.
    Disk {
        /// The ticks between its looks at its queue.
        every: u64,
        /// Its source of the interrupt controller.
        source: usize,
    },
    /// A network card.
    Network {
        /// The ticks between its looks at its queue.
        every: u64,
        /// Its source of the interrupt controller.
        source: usize,
        /// Its Ethernet address.
        address: [u8; 6],
    },
}

impl Part {
    /// Its source of the interrupt controller, if it has one.
    #[must_use]
    pub const fn source(&self) -> Option<usize> {
        match *self {
            Self::Serial { source, .. } | Self::Clock { source, .. } => source,
            Self::Disk { source, .. } | Self::Network { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Memory at its place.
#[derive(Clone)]
struct Store {
    region: Region,
    ram: Ram,
    /// Programs write it, and the disk and the network card reach it.
    open: bool,
}

impl Carry for Store {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        self.ram.carry(by)
    }
}

/// A device that has a line to the interrupt controller, with the level that the controller has.
#[derive(Clone)]
struct Wired<T> {
    device: T,
    source: Option<usize>,
    line: bool,
}

impl<T: Carry> Carry for Wired<T> {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        self.device.carry(by)?;
        self.line.carry(by)
    }
}

/// A device that looks at its queue in turns.
#[derive(Clone)]
struct InTurns<T> {
    device: T,
    turn: Turn,
}

impl<T: Carry> Carry for InTurns<T> {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        self.device.carry(by)?;
        self.turn.carry(by)
    }
}

const NS_IN_A_SECOND: u64 = 1_000_000_000;

/// A clock that goes as the hart's steps do. The nanoseconds of a step need not be a whole number.
#[derive(Clone)]
struct Paced {
    clock: Goldfish,
    steps_hz: u64,
    /// What has passed and the clock has not been told, in units of 1 ns / `steps_hz`.
    behind: u64,
}

carried!(Paced {
    clock,
    steps_hz,
    behind
});

impl Paced {
    /// One step has passed.
    fn step(&mut self) {
        let passed = NS_IN_A_SECOND + self.behind;
        self.clock.pass(passed / self.steps_hz);
        self.behind = passed % self.steps_hz;
    }

    /// The steps until the alarm asks for an interrupt, if one waits and may ask.
    fn asks_in(&self) -> Option<u64> {
        let waits = self.clock.waits().filter(|_| self.clock.is_enabled())?;
        let of_a_step = u128::from(waits) * u128::from(self.steps_hz) - u128::from(self.behind);
        let steps = of_a_step.div_ceil(u128::from(NS_IN_A_SECOND));
        Some(u64::try_from(steps).unwrap_or(u64::MAX))
    }
}

/// The interrupt controller, its contexts for machine and supervisor mode, and what it notifies there.
#[derive(Clone)]
struct Controller {
    plic: Plic,
    contexts: [usize; 2],
    notifies: [bool; 2],
}

impl Carry for Controller {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        self.plic.carry(by)?;
        self.notifies.carry(by)
    }
}

impl Controller {
    fn look(&mut self) {
        self.notifies = self.contexts.map(|context| self.plic.notifies(context));
    }
}

/// Which device stands in a region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Site {
    Serial(usize, u64),
    Timer,
    Finisher,
    Controller,
    Clock(usize),
    Disk(usize),
    Card(usize),
}

/// The machine after its cold reset, and as a run leaves it.
#[derive(Clone)]
pub struct Assembled {
    plan: &'static Plan,
    stores: Vec<Store>,
    serials: Vec<Wired<Line>>,
    timer: Option<Clint>,
    finisher: Option<Finisher>,
    controller: Option<Controller>,
    clocks: Vec<Wired<Paced>>,
    disks: Vec<Wired<InTurns<VirtioBlk>>>,
    cards: Vec<Wired<InTurns<VirtioNet>>>,
    wire: Wire,
    /// The devices in the order of the plan, and how often a program has reached each.
    sites: Vec<(&'static Place, Site)>,
    uses: Vec<u64>,
    /// Steps since the reset.
    now: u64,
    /// Steps until `mtime` ticks.
    until_tick: u64,
    /// The timer block's levels after each of the last steps, MSIP and MTIP, the newest in the lowest bit.
    levels: [u64; 2],
}

impl Carry for Assembled {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        // The plan is the board's, and so is which device stands where. The rest is state.
        let Self {
            plan: _,
            stores,
            serials,
            timer,
            finisher,
            controller,
            clocks,
            disks,
            cards,
            wire,
            sites: _,
            uses,
            now,
            until_tick,
            levels,
        } = self;
        Carry::carry_all(stores, by)?;
        Carry::carry_all(serials, by)?;
        Carry::carry_all(timer.as_mut_slice(), by)?;
        Carry::carry_all(finisher.as_mut_slice(), by)?;
        Carry::carry_all(controller.as_mut_slice(), by)?;
        Carry::carry_all(clocks, by)?;
        Carry::carry_all(disks, by)?;
        Carry::carry_all(cards, by)?;
        wire.carry(by)?;
        Carry::carry_all(uses, by)?;
        now.carry(by)?;
        until_tick.carry(by)?;
        levels.carry(by)
    }
}

impl Assembled {
    /// The machine of `plan` after a cold reset, with `serial_input` recorded as what the first serial
    /// port will receive. What is on `disk` stays, stable or not, and the rest of it is reset too. A board
    /// without a disk leaves it alone.
    ///
    /// # Panics
    /// If the plan has two disks, two timer blocks, two controllers or two test devices, or a delay of more
    /// than 63 steps. The rules for boards refuse such a description.
    #[must_use]
    pub fn new(plan: &'static Plan, serial_input: &[u8], disk: VirtioBlk) -> Self {
        assert!(plan.level_delay < 64 && plan.steps_per_tick > 0, "{plan:?}");
        let mut disk = Some(disk.restarted());
        let mut machine = Self {
            plan,
            stores: Vec::new(),
            serials: Vec::new(),
            timer: None,
            finisher: None,
            controller: None,
            clocks: Vec::new(),
            disks: Vec::new(),
            cards: Vec::new(),
            wire: Wire::default(),
            sites: Vec::new(),
            uses: Vec::new(),
            now: 0,
            until_tick: plan.steps_per_tick,
            levels: [0; 2],
        };
        for place in plan.places {
            if let Some(site) = machine.put(place, serial_input, &mut disk) {
                machine.sites.push((place, site));
                machine.uses.push(0);
            }
        }
        // The levels have been what they are now for as long as the hart can tell.
        machine.levels =
            timer_levels(machine.timer.as_ref()).map(|level| if level { u64::MAX } else { 0 });
        machine
    }

    /// This machine after a cold reset, with `serial_input` recorded for the first serial port. What is on the
    /// disk stays, stable or not, and the clocks go on.
    #[must_use]
    pub fn restarted(self, serial_input: &[u8]) -> Self {
        let clocks: Vec<Paced> = self
            .clocks
            .iter()
            .map(|clock| clock.device.clone())
            .collect();
        let plan = self.plan;
        let disk = self.into_disk();
        let disk = disk.unwrap_or_else(|| VirtioBlk::new(Vec::new()));
        let mut machine = Self::new(plan, serial_input, disk);
        for (clock, before) in machine.clocks.iter_mut().zip(clocks) {
            clock.device = before;
            clock.device.clock.reset();
        }
        machine
    }

    /// Put what the plan has at `place` there. Returns which device it is, or nothing for memory.
    fn put(
        &mut self,
        place: &Place,
        serial_input: &[u8],
        disk: &mut Option<VirtioBlk>,
    ) -> Option<Site> {
        let region = place.region;
        match place.part {
            Part::Ram { complemented } => {
                let ram = if complemented {
                    Ram::complemented(region.base, region.size)
                } else {
                    Ram::new(region.size)
                };
                let open = true;
                self.stores.push(Store { region, ram, open });
                None
            }
            Part::BootRom { words } => {
                let mut ram = Ram::new(region.size);
                let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
                ram.write(0, &bytes);
                let open = false;
                self.stores.push(Store { region, ram, open });
                None
            }
            Part::Serial {
                apart,
                input_hz,
                source,
            } => {
                let recorded = if self.serials.is_empty() {
                    serial_input
                } else {
                    &[]
                };
                self.serials.push(Wired {
                    device: Line::at(self.plan.steps_hz, input_hz, recorded),
                    source,
                    line: false,
                });
                Some(Site::Serial(self.serials.len() - 1, apart))
            }
            Part::Timer => {
                assert!(self.timer.replace(Clint::new(1)).is_none(), "{place:?}");
                Some(Site::Timer)
            }
            Part::Finisher => {
                let before = self.finisher.replace(Finisher::new());
                assert!(before.is_none(), "{place:?}");
                Some(Site::Finisher)
            }
            Part::Controller {
                shape,
                contexts,
                rest,
            } => {
                let before = self.controller.replace(Controller {
                    plic: Plic::new(shape).resting(rest),
                    contexts,
                    notifies: [false; 2],
                });
                assert!(before.is_none(), "{place:?}");
                Some(Site::Controller)
            }
            Part::Clock { starts_at, source } => {
                self.clocks.push(Wired {
                    device: Paced {
                        clock: Goldfish::new(starts_at),
                        steps_hz: self.plan.steps_hz,
                        behind: 0,
                    },
                    source,
                    line: false,
                });
                Some(Site::Clock(self.clocks.len() - 1))
            }
            Part::Disk { every, source } => {
                self.disks.push(Wired {
                    device: InTurns {
                        device: disk.take().expect("a board has one disk at most"),
                        turn: Turn::every(every),
                    },
                    source: Some(source),
                    line: false,
                });
                Some(Site::Disk(self.disks.len() - 1))
            }
            Part::Network {
                every,
                source,
                address,
            } => {
                self.cards.push(Wired {
                    device: InTurns {
                        device: VirtioNet::new(address),
                        turn: Turn::every(every),
                    },
                    source: Some(source),
                    line: false,
                });
                Some(Site::Card(self.cards.len() - 1))
            }
        }
    }

    /// The board's description.
    #[must_use]
    pub fn plan(&self) -> &'static Plan {
        self.plan
    }

    /// Place `image` at the physical address `addr`, before the run.
    ///
    /// # Errors
    /// [`OutsideRam`], with nothing written.
    pub fn load_image(&mut self, addr: u64, image: &[u8]) -> Result<(), OutsideRam> {
        let (ram, at) = ram_at(&mut self.stores, addr, image.len())?;
        ram.write(at, image);
        Ok(())
    }

    /// Copy what RAM holds at the physical address `addr` into `out`.
    ///
    /// # Errors
    /// [`OutsideRam`], with `out` as it was.
    pub fn read_ram(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
        read_ram(&self.stores, addr, out)
    }

    /// Where the hart begins when the loaded program's first instruction is at `entry`: there, or at the
    /// first instruction of the board's boot program, which goes there when it is done.
    pub fn start(&mut self, entry: u64) -> u64 {
        let Some(rom) = self.stores.iter_mut().find(|store| !store.open) else {
            return entry;
        };
        let last = rom.region.size as usize - 8;
        rom.ram.write(last, &entry.to_le_bytes());
        rom.region.base
    }

    /// Run `hart` on this board for at most `steps` steps.
    pub fn run(&mut self, hart: &mut ArchitecturalState, steps: u64) -> Stop {
        self.run_heard(hart, steps, &mut NoHartObserver)
    }

    /// [`Assembled::run`], reporting the hart's own events, such as the traps it takes, to `seen`.
    pub fn run_heard(
        &mut self,
        hart: &mut ArchitecturalState,
        steps: u64,
        seen: &mut dyn HartObserver,
    ) -> Stop {
        hart.drive(self.inputs());
        for _ in 0..steps {
            // A run that has ended stays ended.
            if let Some(ask) = self.asked() {
                return Stop::Asked(ask);
            }
            if let Err(error) = bus::step(self, hart, seen) {
                return Stop::Failed(error);
            }
            self.between(hart);
            hart.drive(self.inputs());
        }
        self.asked().map_or(Stop::Steps, Stop::Asked)
    }

    /// What a program has asked of the test device.
    pub(crate) fn asked(&self) -> Option<crate::finisher::Ask> {
        self.finisher.as_ref().and_then(Finisher::asked)
    }

    /// What happens between two steps, but for the hart's inputs.
    pub(crate) fn between(&mut self, hart: &mut ArchitecturalState) {
        self.now += 1;
        self.until_tick -= 1;
        if self.until_tick == 0 {
            self.until_tick = self.plan.steps_per_tick;
            if let Some(clint) = &mut self.timer {
                clint.tick(1);
            }
        }
        for clock in &mut self.clocks {
            clock.device.step();
        }
        for serial in &mut self.serials {
            serial.device.tick();
        }
        let mut port = Port {
            stores: &mut self.stores,
            hart,
        };
        for Wired { device: disk, .. } in &mut self.disks {
            if disk.turn.comes(disk.device.is_notified()) {
                disk.device.serve(&mut port);
            }
        }
        for Wired { device: card, .. } in &mut self.cards {
            if card.turn.comes(card.device.is_notified()) {
                let sent = card.device.send(&mut port);
                let tick = self.now;
                let sent = sent.map(|packet| Passage { tick, packet });
                self.wire.sent.extend(sent);
            }
            while let Some(packet) = self.wire.arrival(self.now) {
                card.device.receive(&mut port, &packet);
            }
        }
        self.lines_reach_the_controller();
        for (levels, level) in self
            .levels
            .iter_mut()
            .zip(timer_levels(self.timer.as_ref()))
        {
            *levels = *levels << 1 | u64::from(level);
        }
    }

    fn lines_reach_the_controller(&mut self) {
        let Some(controller) = &mut self.controller else {
            return;
        };
        let mut changed = controller.plic.pass();
        let mut drive = |source: Option<usize>, line: &mut bool, level: bool| {
            if let Some(source) = source.filter(|_| *line != level) {
                *line = level;
                controller.plic.drive(source, level);
                changed = true;
            }
        };
        for serial in &mut self.serials {
            drive(serial.source, &mut serial.line, serial.device.interrupt());
        }
        for clock in &mut self.clocks {
            drive(clock.source, &mut clock.line, clock.device.clock.line());
        }
        for disk in &mut self.disks {
            let level = disk.device.device.interrupts();
            drive(disk.source, &mut disk.line, level);
        }
        for card in &mut self.cards {
            let level = card.device.device.interrupts();
            drive(card.source, &mut card.line, level);
        }
        if changed {
            controller.look();
        }
    }

    /// The line of `source` has the level `level` now, by something that is not one of the board's parts.
    pub(crate) fn drives(&mut self, source: usize, level: bool) {
        if let Some(controller) = &mut self.controller {
            controller.plic.drive(source, level);
            controller.look();
        }
    }

    /// What the hart is handed before its next step.
    #[must_use]
    pub fn inputs(&self) -> Inputs {
        let reaches = |levels: u64| levels >> self.plan.level_delay & 1 != 0;
        let [machine_software, machine_timer] = self.levels.map(reaches);
        let notifies = self
            .controller
            .as_ref()
            .map(|controller| controller.notifies);
        let [machine_external, supervisor_external] = notifies.unwrap_or_default();
        Inputs {
            machine_software,
            machine_timer,
            machine_external,
            supervisor_external,
            external_lines: 0,
            time: self.timer.as_ref().map(Clint::mtime),
        }
    }

    /// Whether the software interrupt has reached the hart or is on its way there.
    #[must_use]
    pub fn software_interrupt_comes(&self) -> bool {
        self.levels[0] & (u64::MAX >> (63 - self.plan.level_delay)) != 0
    }

    /// The steps until `mtime` is `due`, a later time than it is now.
    #[must_use]
    pub fn steps_until(&self, due: u64) -> u64 {
        let ticks = due - self.timer.as_ref().map_or(0, Clint::mtime) - 1;
        ticks
            .saturating_mul(self.plan.steps_per_tick)
            .saturating_add(self.until_tick)
    }

    /// The devices in the order of the description, and how often the program has reached each.
    pub fn uses(&self) -> impl Iterator<Item = (&'static str, u64)> + '_ {
        let names = self.sites.iter().map(|(place, _)| place.name);
        names.zip(self.uses.iter().copied())
    }

    /// The first serial port, for what it noted and what it has sent so far.
    #[must_use]
    pub fn serial(&self) -> Option<&Line> {
        self.serials.first().map(|serial| &serial.device)
    }

    /// The timer block, for the time and for what it noted.
    #[must_use]
    pub fn timer(&self) -> Option<&Clint> {
        self.timer.as_ref()
    }

    /// The test device, for what it noted.
    #[must_use]
    pub fn finisher(&self) -> Option<&Finisher> {
        self.finisher.as_ref()
    }

    /// The interrupt controller, for what it noted.
    #[must_use]
    pub fn controller(&self) -> Option<&Plic> {
        self.controller.as_ref().map(|controller| &controller.plic)
    }

    /// The first clock, for the date and for what it noted.
    #[must_use]
    pub fn clock(&self) -> Option<&Goldfish> {
        self.clocks.first().map(|clock| &clock.device.clock)
    }

    /// The steps until the alarm of a clock asks for an interrupt, if one waits and may ask.
    #[must_use]
    pub fn alarm_in(&self) -> Option<u64> {
        let clocks = self.clocks.iter();
        clocks.filter_map(|clock| clock.device.asks_in()).min()
    }

    /// The disk, for what it noted.
    #[must_use]
    pub fn disk(&self) -> Option<&VirtioBlk> {
        self.disks.first().map(|disk| &disk.device.device)
    }

    /// The network card, for what it noted.
    #[must_use]
    pub fn card(&self) -> Option<&VirtioNet> {
        self.cards.first().map(|card| &card.device.device)
    }

    /// The board's time: steps since its reset. No program can change it.
    #[must_use]
    pub fn now(&self) -> u64 {
        self.now
    }

    /// The steps until the next packet arrives, if one is on its way.
    #[must_use]
    pub fn packet_in(&self) -> Option<u64> {
        self.wire.due().map(|step| step - self.now)
    }

    /// `passage` is on its way to the board's network card, as [`crate::computer::Computer::bring`] has it.
    ///
    /// # Errors
    /// [`NotOnTheWire`], and nothing arrives.
    pub fn bring(&mut self, passage: Passage) -> Result<(), NotOnTheWire> {
        self.wire.bring(passage, self.now)
    }

    /// What the network card has sent and nobody has taken.
    #[must_use]
    pub fn sent(&self) -> &[Passage] {
        &self.wire.sent
    }

    /// What the network card has sent since this was last asked.
    pub fn take_sent(&mut self) -> Vec<Passage> {
        std::mem::take(&mut self.wire.sent)
    }

    /// The first serial port's line brings `characters` too, after what it still has to bring.
    pub fn type_in(&mut self, characters: &[u8]) {
        if let Some(serial) = self.serials.first_mut() {
            serial.device.will_arrive(characters);
        }
    }

    /// What has not arrived on the first serial port's line, taken from it.
    pub fn take_input(&mut self) -> Vec<u8> {
        let serial = self.serials.first_mut();
        serial.map_or_else(Vec::new, |serial| serial.device.take_input())
    }

    /// Nothing is under way outside the hart but time, as [`crate::computer::Computer::rests`] has it.
    #[must_use]
    pub fn rests(&self) -> bool {
        self.disks
            .iter()
            .all(|disk| !disk.device.device.is_notified())
            && self
                .cards
                .iter()
                .all(|card| !card.device.device.is_notified())
            && self.wire.due().is_none()
            && self.serials.iter().all(|serial| serial.device.rests())
            && self
                .controller
                .iter()
                .all(|controller| !controller.plic.is_resting())
    }

    /// The run is over: what the guest wrote on the first serial port, whole.
    pub fn console(&mut self) -> &[u8] {
        let serial = self.serials.first_mut();
        serial.map_or(&[], |serial| serial.device.finish())
    }

    /// The run is over: the disk, with its power on.
    #[must_use]
    pub fn into_disk(self) -> Option<VirtioBlk> {
        let disk = self.disks.into_iter().next();
        disk.map(|disk| disk.device.device)
    }
}

/// The timer block's two levels, MSIP and MTIP.
fn timer_levels(timer: Option<&Clint>) -> [bool; 2] {
    timer.map_or([false; 2], |clint| {
        [clint.software_pending(0), clint.timer_pending(0)]
    })
}

/// The memory that holds the `len` bytes at `addr` and that programs write, and where they are in it.
fn ram_at(stores: &mut [Store], addr: u64, len: usize) -> Result<(&mut Ram, usize), OutsideRam> {
    let mut open = stores.iter_mut().filter(|store| store.open);
    open.find_map(|store| {
        let at = store.region.offset(addr, len as u64)?;
        Some((&mut store.ram, at as usize))
    })
    .ok_or(OutsideRam)
}

fn read_ram(stores: &[Store], addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
    let mut open = stores.iter().filter(|store| store.open);
    let there = open.find_map(|store| Some((store, store.region.offset(addr, out.len() as u64)?)));
    let (store, at) = there.ok_or(OutsideRam)?;
    store.ram.read(at as usize, out);
    Ok(())
}

/// RAM as the disk and the network card reach it. The hart hears of every write.
struct Port<'a> {
    stores: &'a mut [Store],
    hart: &'a mut ArchitecturalState,
}

impl Memory for Port<'_> {
    fn holds(&self, addr: u64, len: u64) -> bool {
        let mut open = self.stores.iter().filter(|store| store.open);
        open.any(|store| store.region.offset(addr, len).is_some())
    }

    fn read(&self, addr: u64, out: &mut [u8]) -> Result<(), OutsideRam> {
        read_ram(self.stores, addr, out)
    }

    fn write(&mut self, addr: u64, bytes: &[u8]) -> Result<(), OutsideRam> {
        let (ram, at) = ram_at(self.stores, addr, bytes.len())?;
        ram.write(at, bytes);
        self.hart.memory_written(addr, bytes.len() as u64);
        Ok(())
    }
}

impl Environment for Assembled {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let (addr, width) = bus::target(request)?;
        let len = width.bytes();
        for store in &mut self.stores {
            if let Some(offset) = store.region.offset(addr, len) {
                let reads = matches!(
                    request,
                    Request::Fetch { .. } | Request::FetchParcel { .. } | Request::Load { .. }
                );
                if !(store.open || reads) {
                    return Err(Failure::AccessFault.into());
                }
                let (at, len) = (offset as usize, len as usize);
                return Ok(bus::memory(&mut store.ram, request, at, len));
            }
        }
        // A device answers loads and stores alone.
        let data = match request {
            Request::Load { .. } => None,
            Request::Store { data, .. } => Some(data),
            _ => return Err(Failure::AccessFault.into()),
        };
        let mut sites = self.sites.iter().enumerate();
        let there = sites.find_map(|(number, (place, site))| {
            Some((number, *site, place.region.offset(addr, len)?))
        });
        let (number, site, offset) = there.ok_or(Failure::AccessFault)?;
        self.uses[number] += 1;
        let answer = self.device(site, offset, width, data)?;
        Ok(data.map_or(Response::Load(answer), |_| Response::StoreDone))
    }
}

impl Assembled {
    /// One load, or one store of `data`, at `offset` in the device at `site`.
    fn device(
        &mut self,
        site: Site,
        offset: u64,
        width: AccessWidth,
        data: Option<u64>,
    ) -> Result<u64, Failure> {
        const PUT: &str = "the device stands where it was put";
        /// Both directions of a device that has them apart.
        macro_rules! either {
            ($device:expr) => {{
                let device = $device;
                match data {
                    None => device.load(offset, width),
                    Some(data) => device.store(offset, width, data).map(|()| 0),
                }
            }};
        }
        match site {
            Site::Serial(number, 1) => self.serials[number].device.access(offset, width, data),
            Site::Serial(number, apart) => {
                // The part has 8 data lines, and the registers are `apart` bytes from each other.
                if !offset.is_multiple_of(apart) || width.bytes() > apart {
                    return Err(Failure::AccessFault);
                }
                let line = &mut self.serials[number].device;
                line.access(offset / apart, AccessWidth::B, data)
            }
            // The block itself takes any width at a reserved offset.
            Site::Timer if width.bytes() < 4 => Err(Failure::AccessFault),
            Site::Timer => either!(self.timer.as_mut().expect(PUT)),
            Site::Finisher => either!(self.finisher.as_mut().expect(PUT)),
            Site::Controller => {
                let controller = self.controller.as_mut().expect(PUT);
                let answer = either!(&mut controller.plic);
                controller.look();
                answer
            }
            Site::Clock(number) => either!(&mut self.clocks[number].device.clock),
            Site::Disk(number) => either!(&mut self.disks[number].device.device),
            Site::Card(number) => either!(&mut self.cards[number].device.device),
        }
    }
}

#[cfg(test)]
mod tests;
