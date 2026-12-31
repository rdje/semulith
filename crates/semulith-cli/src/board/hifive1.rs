//! `semulith board run <elf> --board=hifive1b-lab-v0`: a program on SiFive's HiFive1 Rev B, a board with a
//! microcontroller (`MCU-FE310.4`).
//!
//! Nothing starts a program here but the board itself. The file is written into the flash memory, as a person's tool
//! does it, the power comes on, and the chip finds its way from its mask ROM to the program. So a program has to be
//! where that way leads: at [`PROGRAM`], behind the boot program, or in the boot program's place at [`BOOT_PROGRAM`].
//! What a file wants in the chip's own memories is refused, for they hold nothing when the power comes on.
//!
//! A step is an instruction and a cycle of the core's clock, whose frequency the program chooses, or a cycle of the slow
//! clock while the core does not run. A program has ended when it stays where it is and nothing can come: no interrupt that
//! it listens to, no bite of the watchdog, no waking, and no character that is still leaving.
use super::micro::{counted, file, run as run_board, script, Refusal, Runs};
use super::script::Script;
use super::{Halt, Request, Trap, Typist, IALIGN_BITS};
use semulith_board::flash;
use semulith_board::hifive1::{Hifive1, Stop, BOOT_PROGRAM, PROGRAM};
use semulith_core::exec_rv64gc::HartEvent;
use semulith_core::state_e31::ArchitecturalState;
use semulith_verify::elf;
use std::process::ExitCode;

/// The board's name.
pub const NAME: &str = "hifive1b-lab-v0";

/// Write what `image` loads into the board's flash memory.
fn load(board: &mut Hifive1, image: &elf::Image, bytes: &[u8]) -> Result<(), String> {
    let end = BOOT_PROGRAM + flash::SIZE as u64;
    let (entry, mut first, mut is_there) = (image.entry, u64::MAX, false);
    for segment in image.segments.iter().filter(|segment| segment.filesz > 0) {
        let (addr, len) = (segment.paddr, segment.filesz);
        let part = &bytes[segment.offset..segment.offset + len];
        // The board would take a part for the chip's own memories too. The file cannot put it there.
        if !(BOOT_PROGRAM..end).contains(&addr) || board.load_image(addr, part).is_err() {
            return Err(format!(
                "{len} bytes at {addr:#x} lie outside the flash memory, {BOOT_PROGRAM:#x} to {end:#x}"
            ));
        }
        first = first.min(addr);
        is_there |= (addr..addr + len as u64).contains(&entry);
    }
    if ![BOOT_PROGRAM, PROGRAM].contains(&entry) {
        return Err(format!(
            "it starts at {entry:#x}, and the board starts what is at {PROGRAM:#x}, or at {BOOT_PROGRAM:#x} without its boot program"
        ));
    }
    if !is_there {
        return Err(format!("it starts at {entry:#x}, where it loads nothing"));
    }
    if first < entry {
        return Err(format!(
            "it loads something at {first:#x}, where the board's boot program is, and does not start there"
        ));
    }
    Ok(())
}

/// The board while a program runs on it.
struct Running {
    board: Hifive1,
    hart: ArchitecturalState,
    /// How often the core has come out of its reset.
    starts: u64,
    was_out: bool,
    last: Option<Trap>,
    /// The first of the traps that have come one behind the other until now.
    chain: Option<Trap>,
    /// The last step was a jump to itself, or a wait.
    stayed: bool,
    events: Vec<HartEvent>,
}

impl Runs for Running {
    fn heard(&self) -> &[u8] {
        self.board.console()
    }

    fn type_in(&mut self, keys: &[u8]) {
        self.board.type_in(keys);
    }

    fn pc(&self) -> Option<u64> {
        self.board.chip().runs().then(|| self.hart.pc())
    }

    fn step(&mut self, step: u64, _: &mut Typist) -> Result<Option<String>, Halt> {
        let failed = |why| Err(Halt::Failed(why));
        let Self { board, hart, .. } = self;
        let is_out = board.chip().runs();
        self.starts += u64::from(is_out && !self.was_out);
        self.was_out = is_out;
        let from_pc = hart.pc();
        if let Stop::Failed(error) = board.run_observed(hart, 1, &mut self.events) {
            return failed(format!("the model failed: {error:?}"));
        }
        let quiet = self.events.is_empty();
        let before = self.chain.take();
        for event in self.events.drain(..) {
            let HartEvent::Trap {
                cause,
                tval: value,
                epc: at,
                from,
                to,
                handler,
            } = event
            else {
                continue;
            };
            let trap = Trap { cause, value, at };
            self.last = Some(trap);
            let first = before.unwrap_or(trap);
            // A second trap in a row is at the first instruction of a handler, and leads there again.
            if before.is_some() && from == to && board.rests(hart) {
                return failed(format!(
                    "crashed after {step} steps: {first}, and no handler runs at {handler:#x}"
                ));
            }
            self.chain = Some(first);
        }
        if !board.chip().runs() {
            self.stayed = false;
            let rests = board.rests(hart);
            return Ok(rests.then(|| {
                format!("ended after {step} steps: the chip sleeps, and only a button wakes it")
            }));
        }
        // A jump to itself may have written the register that it jumps through. The second one writes the same again.
        let stays = quiet && is_out && hart.pc() == from_pc;
        let ends = stays && self.stayed && board.rests(hart);
        self.stayed = stays;
        Ok(ends.then(|| format!("ended after {step} steps")))
    }

    fn last(&self) -> Option<String> {
        self.last.map(|trap| format!("its last trap: {trap}"))
    }

    fn registers(&self) -> String {
        let (pc, x10) = (self.hart.pc(), self.hart.read_x(10));
        format!("pc = {pc:#x}, x10 = {x10:#x}")
    }

    fn remarks(&self) -> Vec<String> {
        let Self { board, starts, .. } = self;
        let mut said = Vec::new();
        let (fast, slow) = board.chip().cycles();
        let clock = match board.chip().hfclk() {
            Some(hz) => format!("now at {hz} Hz"),
            None => "which stands still now".to_owned(),
        };
        said.push(format!(
            "the board was on for {}.{:03} s; {fast} cycles of the core's clock, {clock}",
            slow / 32_768,
            slow % 32_768 * 1000 / 32_768
        ));
        if *starts > 1 {
            said.push(format!("the chip started {starts} times"));
        }
        for light in board.lights().iter().filter(|light| light.times > 0) {
            let (name, times) = (light.name, light.times);
            let now = if light.is_on { "on" } else { "off" };
            said.push(format!(
                "the {name} light went on {times} times, and is {now}"
            ));
        }
        let (characters, rate) = board.misheard();
        let (waiting, unread) = board.left_over();
        let flash = board.flash().notes();
        let last = flash.last_unknown.unwrap_or_default();
        said.extend(counted([
            (
                characters,
                format!(
                    "characters that the terminal could not read, the last at {rate} bits a second"
                ),
            ),
            (
                waiting as u64,
                "characters of the serial input that never arrived".to_owned(),
            ),
            (
                unread,
                "characters of the serial input that came at another rate than the port's"
                    .to_owned(),
            ),
            (
                board.chip().unmodelled(),
                "accesses to the I2C block, which has no model".to_owned(),
            ),
            (
                flash.unknown,
                format!(
                "commands that the model of the flash memory does not have, the last {last:02X}h"
            ),
            ),
            (
                flash.out_of_form,
                "commands to the flash memory that were not in their form".to_owned(),
            ),
            (
                flash.not_enabled,
                "writes to the flash memory without a write enable before them".to_owned(),
            ),
            (
                flash.too_early,
                "commands to the flash memory while it was busy".to_owned(),
            ),
        ]));
        said
    }
}

/// The board with the program of `request` in its flash memory.
fn made(request: &Request, typist: &mut Typist) -> Result<Running, Refusal> {
    typist.script = script(request, Script::read)?;
    let bytes = file(&request.program)?;
    let mut board = Hifive1::new(request.serial_input.as_bytes());
    let image = elf::parse32(&bytes, IALIGN_BITS).map_err(|why| why.to_string());
    let loaded = image.and_then(|image| load(&mut board, &image, &bytes));
    loaded.map_err(|why| (request.program.clone(), why))?;
    Ok(Running {
        board,
        hart: ArchitecturalState::zeroed_at(0),
        starts: 0,
        was_out: false,
        last: None,
        chain: None,
        stayed: false,
        events: Vec::new(),
    })
}

/// Run the program that `request` names on the board.
pub fn run(request: &Request) -> ExitCode {
    run_board(request, |typist| made(request, typist))
}
