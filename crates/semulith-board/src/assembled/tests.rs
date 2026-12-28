use super::*;
use crate::computer;
use crate::laboratory::WIDTHS;
use crate::probe::{self, Board, Place, Probe, Subject};
use crate::virtboard;
use semulith_core::exec_rv64gc;

/// The boards that were written by hand and the plans from their descriptions.
const PAIRS: [(&Subject, &Plan); 2] = [
    (&probe::virtboard_lab_v0::SUBJECT, &virtboard::map::PLAN),
    (&probe::computer_lab_v0::SUBJECT, &computer::map::PLAN),
];

/// The machine of `plan` as `subject` sets its own up for `probe`.
fn put_together(plan: &'static Plan, subject: &Subject, probe: &Probe) -> Assembled {
    let mut board = Assembled::new(
        plan,
        probe.serial_input,
        VirtioBlk::new(probe.disk[0].image()),
    );
    board
        .load_image(subject.ram.base, probe.image)
        .expect("the program fits");
    for (tick, packet) in probe.network[0].iter().copied() {
        let packet = packet.to_vec();
        board
            .bring(Passage { tick, packet })
            .expect("the list is in order");
    }
    board
}

type Heard = Vec<(Request, Result<Response, BoundaryError>)>;

/// A board, and what it was asked and has answered.
struct Overheard<'a>(&'a mut dyn Board, Heard);

impl Environment for Overheard<'_> {
    fn request(&mut self, request: Request) -> Result<Response, BoundaryError> {
        let answer = self.0.request(request);
        self.1.push((request, answer));
        answer
    }
}

/// One step of a hart on `board`, and what it asked there.
fn step(board: &mut dyn Board, hart: &mut ArchitecturalState) -> Heard {
    hart.drive(board.inputs());
    let mut overheard = Overheard(board, Vec::new());
    let _ = exec_rv64gc::step(hart, &mut overheard);
    let heard = overheard.1;
    board.tick(hart);
    heard
}

fn everything(hart: &ArchitecturalState) -> Vec<u8> {
    Carrier::out(&mut hart.clone())
}

/// The two boards hold the same, have sent the same and count the same.
fn are_alike(judge: &mut dyn Board, machine: &mut Assembled, ram: Region, when: &str) {
    let mut held = [(); 2].map(|()| vec![0; 1 << 20]);
    for at in (ram.base..ram.base + ram.size).step_by(1 << 20) {
        assert!(judge.ram(at, &mut held[0]) && machine.ram(at, &mut held[1]));
        assert!(held[0] == held[1], "{when}: the memory from {at:#x} on");
    }
    for place in [Place::Uart0, Place::Disk0, Place::Net0] {
        assert_eq!(
            judge.output(place),
            machine.output(place),
            "{when}: {place:?}"
        );
    }
}

#[test]
fn it_runs_each_probe_as_the_board_that_was_written_by_hand() {
    for (subject, plan) in PAIRS {
        for probe in subject.all() {
            let mut judge = (subject.new)(probe);
            let mut machine = put_together(plan, subject, probe);
            let mut harts = [(); 2].map(|()| ArchitecturalState::zeroed_at(subject.ram.base));
            let [there, here] = &mut harts;
            for number in 0..probe.steps {
                let when = format!("{} on {} at step {number}", probe.name, plan.board);
                assert_eq!(step(&mut *judge, there), step(&mut machine, here), "{when}");
                assert_eq!(judge.inputs(), machine.inputs(), "{when}");
                assert_eq!(judge.asked(), machine.asked(), "{when}");
                if number % 64 == 0 || there.pc() == probe.end {
                    assert!(everything(there) == everything(here), "{when}");
                }
                if there.pc() == probe.end || judge.asked().is_some() {
                    break;
                }
            }
            are_alike(&mut *judge, &mut machine, subject.ram, probe.name);
        }
    }
}

/// Numbers without a pattern, the same in every run.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

/// A request that a processor could make, near a register of the board more often than not.
fn any_request(dice: &mut Dice, plan: &Plan, devices: &[crate::registers::Device]) -> Request {
    let near = &plan.places[dice.below(plan.places.len() as u64) as usize];
    let registers = devices.iter().find(|device| device.name == near.name);
    let offset = match (dice.below(8), registers) {
        (0, _) | (_, None) => match dice.below(3) {
            0 => dice.below(near.region.size),
            1 => dice.below(64),
            _ => near
                .region
                .size
                .wrapping_sub(32)
                .wrapping_add(dice.below(64)),
        },
        (_, Some(device)) => {
            let register = &device.registers[dice.below(device.registers.len() as u64) as usize];
            let each = register.each.iter();
            register.at
                + each
                    .map(|each| dice.below(each.count.min(40)) * each.apart)
                    .sum::<u64>()
        }
    };
    let width = WIDTHS[dice.below(4) as usize];
    let addr = near.region.base.wrapping_add(offset);
    let aligned = addr & !(width.bytes() - 1);
    let addr = if dice.below(32) == 0 { addr } else { aligned };
    let small = [0, 1, 3, 5, 0x0F, 0x80, 0x83, 0x3333, 0x5555, 0x7777];
    let data = match dice.below(4) {
        0 => dice.next(),
        1 => 1 << dice.below(64),
        _ => small[dice.below(small.len() as u64) as usize],
    };
    match dice.below(24) {
        0 => Request::FetchParcel { addr },
        1 => Request::WalkAccess { addr },
        2 => Request::AtomicLoad { width, addr },
        3 => Request::StorePermission { width, addr },
        4 => Request::Fetch { addr },
        5..=12 => Request::Store { width, addr, data },
        _ => Request::Load { width, addr },
    }
}

#[test]
fn it_answers_any_request_as_the_board_that_was_written_by_hand() {
    let devices = [virtboard::map::DEVICES, computer::map::DEVICES];
    for ((subject, plan), devices) in PAIRS.into_iter().zip(devices) {
        for seed in 1..=12_u64 {
            let mut dice = Dice(0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed));
            let probe = subject.all().nth(seed as usize % subject.all().count());
            let probe = probe.expect("a board has probes");
            let mut judge = (subject.new)(probe);
            let mut machine = put_together(plan, subject, probe);
            let mut harts = [(); 2].map(|()| ArchitecturalState::zeroed_at(subject.ram.base));
            for number in 0..40_000 {
                let when = || format!("{}, seed {seed}, number {number}", plan.board);
                // A program that asks for the end has nothing after it.
                let request = any_request(&mut dice, plan, devices);
                if judge.asked().is_none() {
                    let answers = [judge.request(request), machine.request(request)];
                    assert_eq!(answers[0], answers[1], "{}: {request:x?}", when());
                }
                for _ in 0..[0, 1, 1, 1, 7][dice.below(5) as usize] {
                    judge.tick(&mut harts[0]);
                    machine.tick(&mut harts[1]);
                    assert_eq!(judge.inputs(), machine.inputs(), "{}", when());
                }
                assert_eq!(judge.asked(), machine.asked(), "{}: {request:x?}", when());
            }
            are_alike(
                &mut *judge,
                &mut machine,
                subject.ram,
                &format!("seed {seed}"),
            );
        }
    }
}

/// Three steps in a second, and a clock for which a step is a third of a second.
static THIRDS: Plan = Plan {
    board: "thirds",
    steps_hz: 3,
    steps_per_tick: 1,
    level_delay: 0,
    places: &[
        crate::assembled::Place {
            name: "one",
            region: Region {
                base: 0,
                size: 0x1000,
            },
            part: Part::Clock {
                starts_at: 7,
                source: None,
            },
        },
        crate::assembled::Place {
            name: "other",
            region: Region {
                base: 0x1000,
                size: 0x1000,
            },
            part: Part::Clock {
                starts_at: 0,
                source: None,
            },
        },
    ],
};

#[test]
fn a_clock_loses_nothing_of_a_step_that_is_no_whole_nanosecond() {
    let mut board = Assembled::new(&THIRDS, b"", VirtioBlk::new(Vec::new()));
    let mut hart = ArchitecturalState::zeroed_at(0);
    let mut seen = Vec::new();
    for _ in 0..3 {
        board.between(&mut hart);
        seen.push(board.clock().unwrap().time() - 7);
    }
    assert_eq!(seen, [333_333_333, 666_666_666, 1_000_000_000]);
    // Of two clocks each keeps its own time, and the first alarm counts.
    let mut set = |addr: u64, data: u64| {
        let width = AccessWidth::W;
        board.request(Request::Store { width, addr, data }).unwrap();
    };
    for (clock, alarm) in [(0, 1_333_333_341), (0x1000, 1_333_333_333)] {
        set(clock + 0x10, 1);
        set(clock + 8, alarm);
    }
    // One third of a second leads to the second alarm, and is a nanosecond too short for the first.
    assert_eq!(board.alarm_in(), Some(1));
    board.between(&mut hart);
    assert_eq!(board.clocks[1].device.asks_in(), None);
    assert_eq!(board.alarm_in(), Some(1));
    // Two thirds of a nanosecond are carried here, so one step is enough for a wait that looks a nanosecond longer than it.
    let mut near = board.clone();
    near.between(&mut hart);
    let (width, addr, data) = (AccessWidth::W, 8, 2_000_000_007);
    near.request(Request::Store { width, addr, data }).unwrap();
    assert_eq!(near.alarm_in(), Some(1));
    near.between(&mut hart);
    assert_eq!(near.alarm_in(), None);
    // A saved machine has the fraction of a nanosecond too.
    let mut other = Assembled::new(&THIRDS, b"", VirtioBlk::new(Vec::new()));
    Carrier::back(&Carrier::out(&mut board), &mut other).expect("it fits");
    // And it goes on through a reset.
    let mut again = board.clone().restarted(b"");
    for _ in 0..2 {
        for machine in [&mut board, &mut other, &mut again] {
            machine.between(&mut hart);
            let of_the_first = (machine.clock().unwrap().time() - 7) % 1_000_000_000;
            assert!([666_666_666, 0].contains(&of_the_first), "{of_the_first}");
        }
    }
}
