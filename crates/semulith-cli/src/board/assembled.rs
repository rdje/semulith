//! A board whose machine is put together from its description ([`semulith_board::assembled`],
//! `BOARD-COMPOSE.3`), as this command needs it.
use super::{
    a_timer, remarks_of, remarks_of_masters, supervisor_timer_expired, Machine, Network, Step,
};
use semulith_board::assembled::{Assembled, Part, Plan, PLANS};
use semulith_board::beside::Beside;
use semulith_board::carry::{Carrier, Carry, Damaged};
use semulith_board::computer::WIRE_TICKS;
use semulith_board::goldfish::Goldfish;
use semulith_board::netboard::Region;
use semulith_board::virtboard::Stop;
use semulith_board::virtio_blk::VirtioBlk;
use semulith_board::virtio_net::VirtioNet;
use semulith_core::exec_rv64gc::HartEvent;
use semulith_core::inputs::Inputs;
use semulith_core::state_rv64gc::ArchitecturalState;

/// The plan of `board`, if a machine can be put together from its description.
pub fn plan(board: &str) -> Option<&'static Plan> {
    PLANS.into_iter().find(|plan| plan.board == board)
}

/// Whether the description of `board` has a part of that kind.
pub fn has(board: &str, kind: impl Fn(&Part) -> bool) -> bool {
    plan(board).is_some_and(|plan| plan.places.iter().any(|place| kind(&place.part)))
}

fn ram(plan: &Plan) -> impl Iterator<Item = (Region, bool)> + '_ {
    plan.places.iter().filter_map(|place| match place.part {
        Part::Ram { complemented } => Some((place.region, complemented)),
        _ => None,
    })
}

impl Machine for Assembled {
    fn ram_regions(&self) -> Vec<Region> {
        ram(self.plan()).map(|(region, _)| region).collect()
    }

    fn start(&mut self, entry: u64) -> u64 {
        Assembled::start(self, entry)
    }

    fn place(&mut self, addr: u64, part: &[u8]) -> bool {
        self.load_image(addr, part).is_ok()
    }

    fn clear(&mut self, mut addr: u64, len: u64) {
        const ZEROS: [u8; 4096] = [0; 4096];
        if !ram(self.plan()).any(|(region, complemented)| {
            complemented && addr >= region.base && addr - region.base < region.size
        }) {
            return;
        }
        let end = addr + len;
        while addr < end {
            let part = (end - addr).min(ZEROS.len() as u64);
            self.load_image(addr, &ZEROS[..part as usize])
                .expect("the segment lies in the RAM");
            addr += part;
        }
    }

    fn read(&self, addr: u64, out: &mut [u8]) {
        self.read_ram(addr, out).expect("the RAM has it");
    }

    fn step(&mut self, hart: &mut ArchitecturalState, seen: &mut Vec<HartEvent>) -> Step {
        match self.run_heard(hart, 1, seen) {
            Stop::Steps => Step::Went,
            Stop::Asked(ask) => Step::Asked(ask),
            Stop::Failed(error) => Step::Failed(error),
        }
    }

    /// Time alone can raise the timer's level where there is a timer block. A software interrupt may be
    /// on its way to the hart, and what the devices have to say comes through a controller if there is one.
    fn may_be_interrupted(&self, hart: &mut ArchitecturalState, outside: bool) -> bool {
        let now = self.inputs();
        let coming =
            outside || !self.rests() || !self.sent().is_empty() || self.alarm_in().is_some();
        let coming = coming && self.controller().is_some();
        // The board drives the levels again at its next step.
        hart.drive(Inputs {
            machine_software: self.software_interrupt_comes(),
            machine_timer: self.timer().is_some(),
            machine_external: now.machine_external || coming,
            supervisor_external: now.supervisor_external || coming,
            ..now
        });
        supervisor_timer_expired(hart)
    }

    fn said(&self) -> &[u8] {
        self.serial().map_or(&[], |serial| serial.sent())
    }

    fn type_in(&mut self, characters: &[u8]) {
        Assembled::type_in(self, characters);
    }

    fn meet(&mut self, network: &mut Network, begins: bool) -> Result<(), String> {
        if self.card().is_none() {
            return Ok(());
        }
        network.look(self, begins)
    }

    fn take_input(&mut self) -> Vec<u8> {
        Assembled::take_input(self)
    }

    fn restarted(self, serial_input: &[u8]) -> Self {
        Assembled::restarted(self, serial_input)
    }

    fn into_disk(self) -> Option<VirtioBlk> {
        Assembled::into_disk(self)
    }

    fn state(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        self.carry(by)
    }

    fn under_way(&self, hart: &ArchitecturalState) -> Vec<String> {
        let timer = self.timer();
        let timer = timer.and_then(|clint| a_timer(clint, hart, |due| self.steps_until(due)));
        let mut begun: Vec<String> = timer.into_iter().collect();
        if let Some(steps) = self.alarm_in() {
            begun.push(format!("an alarm that rings in {steps} steps"));
        }
        if self.disk().is_some_and(VirtioBlk::is_notified) {
            begun.push("a request to the disk".to_owned());
        }
        if self.card().is_some_and(VirtioNet::is_notified) {
            begun.push("a packet to send".to_owned());
        }
        if let Some(steps) = self.packet_in().filter(|steps| *steps <= WIRE_TICKS) {
            begun.push(format!("a packet that arrives in {steps} steps"));
        }
        begun
    }

    fn console(&mut self) -> &[u8] {
        Assembled::console(self)
    }

    fn remarks(&mut self) -> Vec<String> {
        let mut said = remarks_of(self.serial(), self.timer(), self.finisher());
        said.extend(remarks_of_masters(
            self.controller(),
            self.disk(),
            self.card(),
        ));
        let ignored = self.clock().map_or(0, Goldfish::off_map);
        if ignored > 0 {
            said.push(format!(
                "accesses to the clock that reach no register: {ignored}"
            ));
        }
        said
    }
}

/// A board with a design beside it. It is the board for everything but a step, a reset, and what there is to save.
impl Machine for Beside {
    fn ram_regions(&self) -> Vec<Region> {
        self.board().ram_regions()
    }

    fn start(&mut self, entry: u64) -> u64 {
        self.board_mut().start(entry)
    }

    fn place(&mut self, addr: u64, part: &[u8]) -> bool {
        self.board_mut().place(addr, part)
    }

    fn clear(&mut self, addr: u64, len: u64) {
        self.board_mut().clear(addr, len);
    }

    fn read(&self, addr: u64, out: &mut [u8]) {
        self.board().read(addr, out);
    }

    fn step(&mut self, hart: &mut ArchitecturalState, seen: &mut Vec<HartEvent>) -> Step {
        match self.run_heard(hart, 1, seen) {
            Err(why) => Step::Broke(why),
            Ok(Stop::Steps) => Step::Went,
            Ok(Stop::Asked(ask)) => Step::Asked(ask),
            Ok(Stop::Failed(error)) => Step::Failed(error),
        }
    }

    /// Nobody can tell what a design will do, so its line may always rise.
    fn may_be_interrupted(&self, hart: &mut ArchitecturalState, outside: bool) -> bool {
        self.board()
            .may_be_interrupted(hart, outside || self.interrupts())
    }

    fn said(&self) -> &[u8] {
        self.board().said()
    }

    fn type_in(&mut self, characters: &[u8]) {
        self.board_mut().type_in(characters);
    }

    fn meet(&mut self, network: &mut Network, begins: bool) -> Result<(), String> {
        self.board_mut().meet(network, begins)
    }

    fn take_input(&mut self) -> Vec<u8> {
        self.board_mut().take_input()
    }

    fn restarted(self, serial_input: &[u8]) -> Self {
        Beside::restarted(self, serial_input)
    }

    fn into_disk(self) -> Option<VirtioBlk> {
        self.into_board().into_disk()
    }

    fn under_way(&self, hart: &ArchitecturalState) -> Vec<String> {
        self.board().under_way(hart)
    }

    fn console(&mut self) -> &[u8] {
        self.board_mut().console()
    }

    fn remarks(&mut self) -> Vec<String> {
        let [accesses, waited] = self.uses();
        let mut said = self.board_mut().remarks();
        said.push(format!(
            "accesses to the design: {accesses}, for which the processor waited {waited} steps"
        ));
        said
    }
}
