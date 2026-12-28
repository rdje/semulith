//! The state of both boards goes out after each step of each firmware probe and comes back into another
//! board with another hart, which goes on. Nothing may differ from the run that nobody stopped.
use super::{Carrier, Carry, Damaged};
use crate::computer::{map, Computer, Passage};
use crate::finisher::{Ask, Finisher};
use crate::probe::{self, Probe};
use crate::ram::Ram;
use crate::tl16c550c::Tl16c550c;
use crate::virtboard::{Stop, Virtboard};
use crate::virtio_blk::VirtioBlk;
use semulith_core::privilege::{PrivilegeMode, PrivilegedHart};
use semulith_core::reservation::Reservation;
use semulith_core::state_rv64gc::{ArchitecturalState, CSR_COUNT};
use semulith_core::translation::{Tlb, TlbEntry};
use std::collections::BTreeSet;
use std::collections::VecDeque;

/// A machine: the hart and its board.
struct Machine<B> {
    hart: ArchitecturalState,
    board: B,
}

impl<B: Carry> Carry for Machine<B> {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        self.hart.carry(by)?;
        self.board.carry(by)
    }
}

/// How a board runs, and what it leaves outside.
trait Runs: Carry {
    fn run(&mut self, hart: &mut ArchitecturalState, steps: u64) -> Stop;
    fn leaves(&mut self) -> Vec<Vec<u8>>;
}

impl Runs for Virtboard {
    fn run(&mut self, hart: &mut ArchitecturalState, steps: u64) -> Stop {
        Virtboard::run(self, hart, steps)
    }

    fn leaves(&mut self) -> Vec<Vec<u8>> {
        vec![self.console().to_vec()]
    }
}

impl Runs for Computer {
    fn run(&mut self, hart: &mut ArchitecturalState, steps: u64) -> Stop {
        Computer::run(self, hart, steps)
    }

    fn leaves(&mut self) -> Vec<Vec<u8>> {
        let mut left = vec![self.console().to_vec(), self.disk0().clone().power_off()];
        left.extend(self.take_sent().into_iter().map(|passage| passage.packet));
        left
    }
}

/// Run `probe` on the board that `new` makes for it, and again with a stop after each step, after which
/// the run goes on in what `other` makes.
fn stopped_after_each_step<B: Runs>(
    probe: &Probe,
    new: impl Fn(&Probe) -> B,
    other: impl Fn() -> B,
) {
    let start = || Machine {
        hart: ArchitecturalState::zeroed_at(map::RAM0.base),
        board: new(probe),
    };
    let mut whole = start();
    let end = whole.board.run(&mut whole.hart, probe.steps);
    let mut machine = start();
    let mut last = Stop::Steps;
    for step in 1..=probe.steps {
        last = machine.board.run(&mut machine.hart, 1);
        let saved = Carrier::out(&mut machine);
        // Whatever this one is, all of it has to be replaced.
        let mut next = Machine {
            hart: ArchitecturalState::zeroed_at(2),
            board: other(),
        };
        Carrier::back(&saved, &mut next)
            .unwrap_or_else(|what| panic!("{}, step {step}: {what:?}", probe.name));
        assert!(
            Carrier::out(&mut next) == saved,
            "{}, step {step}: it came back as another state",
            probe.name
        );
        machine = next;
    }
    assert_eq!(last, end, "{}", probe.name);
    assert!(
        Carrier::out(&mut machine) == Carrier::out(&mut whole),
        "{}: another state at the end",
        probe.name
    );
    assert_eq!(
        machine.board.leaves(),
        whole.board.leaves(),
        "{}",
        probe.name
    );
}

fn computer(probe: &Probe) -> Computer {
    let mut board = Computer::new(probe.serial_input, VirtioBlk::new(probe.disk[0].image()));
    board.load_image(map::RAM0.base, probe.image).unwrap();
    for (tick, packet) in probe.network[0].iter().copied() {
        let packet = packet.to_vec();
        board.bring(Passage { tick, packet }).unwrap();
    }
    board
}

/// A board that has been in use, so that a value which does not come back is another one.
fn used() -> Computer {
    let mut board = Computer::new(b"typed", VirtioBlk::read_only(vec![7; 1024]));
    board.load_image(map::RAM0.base, &[0xAB; 0x3000]).unwrap();
    let packet = vec![9; 60];
    board.bring(Passage { tick: 5, packet }).unwrap();
    let mut hart = ArchitecturalState::zeroed_at(map::RAM0.base);
    board.run(&mut hart, 3);
    board
}

#[test]
fn a_run_on_the_third_board_goes_on_from_any_step() {
    let subject = &probe::computer_lab_v0::SUBJECT;
    assert_eq!(subject.all().count(), 9);
    // Side by side: this is many states, each with a memory of its own.
    std::thread::scope(|scope| {
        for probe in subject.all() {
            scope.spawn(|| stopped_after_each_step(probe, computer, used));
        }
    });
}

#[test]
fn a_run_on_the_second_board_goes_on_from_any_step() {
    for probe in probe::virtboard_lab_v0::SUBJECT.all() {
        let new = |probe: &Probe| {
            let mut board = Virtboard::new(probe.serial_input);
            board.load_image(map::RAM0.base, probe.image).unwrap();
            board
        };
        stopped_after_each_step(probe, new, || Virtboard::new(b"typed"));
    }
}

#[test]
fn a_state_that_is_cut_short_or_goes_on_is_refused() {
    let mut part = Tl16c550c::new();
    let saved = Carrier::out(&mut part);
    for length in 0..saved.len() {
        let why = Carrier::back(&saved[..length], &mut Tl16c550c::new());
        assert!(why.is_err(), "{length} bytes of {}", saved.len());
    }
    let more = [&saved[..], &[0]].concat();
    let why = Carrier::back(&more, &mut Tl16c550c::new());
    assert_eq!(why, Err(Damaged("something after the end")));
}

#[test]
fn a_value_that_a_part_never_has_is_refused() {
    let refused = |bytes: &[u8], part: &mut dyn FnMut(&[u8]) -> Result<(), Damaged>| {
        part(bytes).unwrap_err().0
    };
    let mut bit = |bytes: &[u8]| Carrier::back(bytes, &mut false);
    assert_eq!(refused(&[2], &mut bit), "a bit");
    let mut many = |bytes: &[u8]| Carrier::back(bytes, &mut vec![0u64; 0]);
    assert_eq!(
        refused(&u64::MAX.to_le_bytes(), &mut many),
        "a number of items"
    );
    let mut asked = |bytes: &[u8]| Carrier::back(bytes, &mut Finisher::new());
    let mut request = [4u8, 0, 0].to_vec();
    request.extend([0; 8]);
    assert_eq!(
        refused(&request, &mut asked),
        "a request to the test device"
    );
    let mut hart = ArchitecturalState::zeroed_at(0);
    let mut saved = Carrier::out(&mut hart);
    let mode = 32 * 16 + 8 * CSR_COUNT + 8;
    assert_eq!(saved[mode], 3, "the hart starts in machine mode");
    saved[mode] = 2;
    assert_eq!(Carrier::back(&saved, &mut hart), Err(Damaged("a mode")));
}

/// A hart in which nothing is as a reset leaves it.
fn a_full_hart() -> ArchitecturalState {
    let mut hart = ArchitecturalState::zeroed_at(0x8000_1234);
    for register in 0..32 {
        hart.write_x(register, 0x100 + u64::from(register));
        hart.write_f(register, 0x200 + u64::from(register));
    }
    for index in 0..CSR_COUNT {
        hart.csr_write_raw(index, 0x300 + index as u64);
    }
    hart.set_mode(PrivilegeMode::S);
    let (mut entries, _) = hart.tlb().snapshot();
    for (number, entry) in (1..).zip(&mut entries) {
        let bit = |place: u32| (number * 37) >> place & 1 == 1;
        *entry = TlbEntry {
            valid: true,
            global: bit(0),
            asid: number as u16,
            vpn: number * 3,
            pa_base: number << 12,
            r: bit(1),
            w: bit(2),
            x: bit(3),
            u: bit(4),
            a: bit(5),
            d: bit(6),
            level: number as i64 % 3,
        };
    }
    *hart.tlb() = Tlb::restore(entries, 3).unwrap();
    *hart.reservation() = Reservation::restore(0x8000_0040, 8, true).unwrap();
    hart.hart_state().enter();
    hart
}

/// The firmware probes use neither translation nor floating point, and never wait with a reservation.
#[test]
fn all_of_a_hart_comes_back() {
    let (full, reset) = (a_full_hart(), ArchitecturalState::zeroed_at(0));
    for (one, mut other) in [(&full, reset.clone()), (&reset, full.clone())] {
        let saved = Carrier::out(&mut one.clone());
        Carrier::back(&saved, &mut other).unwrap();
        assert_eq!(&other, one);
    }
}

#[test]
fn a_set_has_one_form() {
    let mut set = BTreeSet::from([7, 2, u32::MAX]);
    let saved = Carrier::out(&mut set);
    let mut back = BTreeSet::from([1]);
    assert_eq!(Carrier::back(&saved, &mut back), Ok(()));
    assert_eq!(back, set);
    for wrong in [vec![2_u32, 2], vec![7, 2]] {
        let bytes = Carrier::out(&mut wrong.clone());
        assert_eq!(
            Carrier::back(&bytes, &mut back),
            Err(Damaged("a set of numbers")),
            "{wrong:?}"
        );
    }
}

#[test]
fn a_page_that_the_memory_does_not_have_is_refused() {
    let state = |numbers: &[u64]| {
        let mut bytes = (numbers.len() as u64).to_le_bytes().to_vec();
        bytes.extend(numbers.iter().flat_map(|number| number.to_le_bytes()));
        bytes.resize(bytes.len() + numbers.len() * 0x1000, 0x5A);
        bytes
    };
    let back = |numbers: &[u64]| Carrier::back(&state(numbers), &mut Ram::new(4 * 0x1000));
    assert_eq!(back(&[0, 3]), Ok(()));
    for wrong in [&[4][..], &[1, 0], &[2, 2]] {
        assert_eq!(
            back(wrong),
            Err(Damaged("a page of the memory")),
            "{wrong:?}"
        );
    }
    let mut ram = Ram::new(4 * 0x1000);
    ram.write(0, &[1]);
    Carrier::back(&state(&[3]), &mut ram).unwrap();
    let mut read = [0; 2];
    ram.read(0, &mut read[..1]);
    ram.read(3 * 0x1000, &mut read[1..]);
    assert_eq!(read, [0, 0x5A], "a page that was not there is gone");
}

/// No firmware probe has a break on its line, so here the part hears one alone, while it sends.
#[test]
fn the_serial_port_comes_back_at_any_moment() {
    let mut part = Tl16c550c::new();
    // The divisor is 1, a character has 8 data bits, and there are FIFOs.
    for (address, data) in [
        (3, 0x83),
        (0, 1),
        (1, 0),
        (3, 3),
        (2, 1),
        (0, 0x55),
        (0, 0x66),
    ] {
        part.store(address, data);
    }
    let mut stale = Tl16c550c::new();
    for period in 0..700 {
        if period % 97 == 0 {
            stale = part.clone();
        }
        // A break, one sample of a mark, which does not end it, and a character after it has ended.
        let spaces = matches!(period, 20..=220 | 222..=260 | 400..=415);
        part.line_in(!spaces);
        part.clock(1);
        let mut other = stale.clone();
        Carrier::back(&Carrier::out(&mut part), &mut other).unwrap();
        assert_eq!(other, part, "after {period} periods");
    }
    let heard = [part.load(5), part.load(0), part.load(5), part.load(0)];
    // A break has no stop bit either, so it is a framing error too.
    assert_eq!(heard, [0xF9, 0, 0x61, 0xFF], "the break, and the character");
}

#[test]
fn what_is_there_no_longer_goes() {
    let mut one = (Some(5u64), vec![1u32, 2, 3], VecDeque::from([4u16, 5]));
    Carrier::back(&Carrier::out(&mut None::<u64>), &mut one.0).unwrap();
    Carrier::back(&Carrier::out(&mut vec![9u32]), &mut one.1).unwrap();
    Carrier::back(&Carrier::out(&mut VecDeque::<u16>::new()), &mut one.2).unwrap();
    assert_eq!(one, (None, vec![9], VecDeque::new()));
}

#[test]
fn each_request_to_the_test_device_comes_back() {
    for asked in [
        None,
        Some(Ask::Pass(7)),
        Some(Ask::Fail(9)),
        Some(Ask::Reset),
    ] {
        let mut one = asked;
        let mut other = Some(Ask::Pass(1));
        Carrier::back(&Carrier::out(&mut one), &mut other).unwrap();
        assert_eq!(other, asked);
    }
}
