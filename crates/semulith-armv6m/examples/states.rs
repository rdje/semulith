//! The registers before each step of a raw image at address 0, one line each: `states IMAGE STEPS [m0|m3]`. For comparisons with other simulators.
use semulith_armv6m::{Options, Processor, Step};
use semulith_core::env::{AccessWidth, BoundaryError, Environment, Failure, Request, Response};
use std::io::Write;

struct Machine {
    flash: Vec<u8>,
    ram: Vec<u8>,
    nothing: [u8; 4],
    m3: bool,
    /// The program asked for a device, which this machine has not.
    device: bool,
}

impl Machine {
    fn place(&mut self, addr: u64, bytes: usize, write: bool) -> Result<&mut [u8], BoundaryError> {
        // What a device does is another matter: the program ends there. The micro:bit has factory data at 0x1000_0000 and a device that
        // erases the program.
        self.device |=
            matches!(addr >> 28, 4 | 5) && (self.m3 || write) || addr >> 28 == 1 && !self.m3;
        // As on QEMU's micro:bit: places without a device answer 0, and the flash memory ignores a word but refuses less.
        // On the mps2 the memory at 0 can be written.
        if !self.m3
            && (matches!(addr >> 28, 4 | 5 | 15)
                || write && bytes == 4 && addr < self.flash.len() as u64)
        {
            self.nothing = [0; 4];
            return Ok(&mut self.nothing[..bytes]);
        }
        let (memory, base) = match addr >> 28 {
            0 if !write || self.m3 => (&mut self.flash, 0),
            2 => (&mut self.ram, 0x2000_0000),
            _ => return Err(Failure::AccessFault.into()),
        };
        let at = (addr - base) as usize;
        memory
            .get_mut(at..at + bytes)
            .ok_or(BoundaryError::Target(Failure::AccessFault))
    }
}

impl Machine {
    /// The word at `addr` for this tool; 0 where there is none.
    fn word(&mut self, addr: u32) -> u32 {
        let device = self.device;
        let word = self
            .place(addr.into(), 4, false)
            .map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        self.device = device;
        word
    }

    /// The status word of the frame that the instruction `op` returns with, if it is `BX` or a `POP` with PC in an exception's program.
    fn status_word(&mut self, cpu: &Processor, op: u32) -> Option<u32> {
        let above = 4 * (op & 0xFF).count_ones();
        let (value, main) = match op {
            0x4700..=0x477F => (cpu.r(op >> 3 & 15), cpu.r(13)),
            0xBD00..=0xBDFF => (
                self.word(cpu.r(13).wrapping_add(above)),
                cpu.r(13).wrapping_add(above + 4),
            ),
            _ => return None,
        };
        let frame = if value == 0xFFFF_FFFD {
            cpu.stacks()[1]
        } else {
            main
        };
        (cpu.handler() && value >> 28 == 15).then(|| self.word(frame.wrapping_add(28)))
    }
}

impl Environment for Machine {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let bytes = |w: AccessWidth| w.bytes() as usize;
        match request {
            Request::FetchParcel { addr } => {
                let b = self.place(addr, 2, false)?;
                Ok(Response::FetchParcel(u16::from_le_bytes([b[0], b[1]])))
            }
            Request::Load { width, addr } => {
                let mut value = 0;
                for (i, b) in self.place(addr, bytes(width), false)?.iter().enumerate() {
                    value |= u64::from(*b) << (8 * i);
                }
                Ok(Response::Load(value))
            }
            Request::Store { width, addr, data } => {
                for (i, b) in self.place(addr, bytes(width), true)?.iter_mut().enumerate() {
                    *b = (data >> (8 * i)) as u8;
                }
                Ok(Response::StoreDone)
            }
            _ => unreachable!("an Armv6-M processor does not ask {request:?}"),
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut flash = std::fs::read(&args[1]).expect("the image");
    let steps: u64 = args[2].parse().expect("the number of steps");
    // QEMU's micro:bit has a Cortex-M0; its mps2-an385 has a Cortex-M3, which has a protection unit and two levels of privilege.
    let m3 = args.get(3).is_some_and(|a| a == "m3");
    flash.resize(if m3 { 4 << 20 } else { 256 << 10 }, 0);
    let options = Options {
        cpuid: if m3 { 0x410F_C231 } else { 0x410C_C200 },
        interrupts: 32,
        regions: if m3 { 8 } else { 0 },
        vector_mask: 0xFFFF_FF80, // QEMU gives its Cortex-M0 a movable table too
        unprivileged: m3,
        debug: true,
        multiplier: 1,
        timer: true,
        calibration: 0,
        debugger: false,
    };
    let mut cpu = Processor::new(options);
    let mut machine = Machine {
        flash,
        ram: vec![0; if m3 { 4 << 20 } else { 16 << 10 }],
        nothing: [0; 4],
        m3,
        device: false,
    };
    cpu.reset(&mut machine).expect("the contract");
    let quiet = args.len() > 4;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for _ in 0..steps {
        let mut status = None;
        if machine.device {
            writeln!(out, "stopped at a device").expect("output");
            break;
        }
        if !quiet {
            // From this state no instruction runs: an exception begins.
            if cpu.next_exception().is_some() {
                write!(out, "~ ").expect("output");
            }
            for n in 0..15 {
                write!(out, "{:08x} ", cpu.r(n)).expect("output");
            }
            let (mut op, device) = (0, machine.device);
            for i in 0..2 {
                let addr = u64::from(cpu.pc()) + 2 * i;
                op = op << 16
                    | machine
                        .place(addr, 2, false)
                        .map_or(0, |b| u32::from(b[0]) | u32::from(b[1]) << 8);
            }
            machine.device = device;
            writeln!(out, "{:08x} {:08x} {op:08x}", cpu.pc(), cpu.xpsr()).expect("output");
            status = machine.status_word(&cpu, op >> 16);
        }
        let step = cpu.step(&mut machine).expect("the contract");
        if let Some(word) = status {
            // QEMU looks at more of its bits.
            writeln!(out, "# {word:08x}").expect("output");
        }
        if matches!(step, Step::LockedUp | Step::Asleep) {
            writeln!(out, "stopped {:?} {}", cpu.sleep(), cpu.locked_up()).expect("output");
            break;
        }
    }
    writeln!(out, "cycles {}", cpu.cycles()).expect("output");
}
