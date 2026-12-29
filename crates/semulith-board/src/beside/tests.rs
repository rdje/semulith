//! What a board promises to a block beside it, asked with a block that does what a test tells it.
use super::*;
use crate::clockboard::map::PLAN;
use crate::virtboard;
use crate::virtio_blk::VirtioBlk;
use semulith_core::exec_rv64gc::NoHartObserver;
use semulith_core::state_rv64gc::CSR_MINSTRET;
use std::cell::RefCell;
use std::rc::Rc;

const RAM: u64 = 0x8000_0000;
const BASE: u64 = 0x6000_0000;
const PLIC: u64 = 0xc00_0000;
const NOTHING: u32 = 0x0000_006f; // jal x0, 0

/// It takes `edges` edges for an access, and its line is high at the edges in `high`, which begin with 0 behind a reset.
#[derive(Default)]
struct Told {
    size: u64,
    edges: usize,
    high: Vec<usize>,
    /// It fails at this edge, and at its next reset.
    breaks_at: Option<usize>,
    never_resets: bool,
    now: usize,
    resets: usize,
    asked: Vec<(u64, Option<u32>)>,
}

#[derive(Clone)]
struct Block(Rc<RefCell<Told>>);

impl Design for Block {
    fn size(&self) -> u64 {
        self.0.borrow().size
    }

    fn edge(&mut self, line: &mut VecDeque<bool>) -> Result<(), String> {
        let mut told = self.0.borrow_mut();
        if told.breaks_at == Some(told.now) {
            return Err(format!("it broke at edge {}", told.now));
        }
        line.push_back(told.high.contains(&told.now));
        told.now += 1;
        Ok(())
    }

    fn access(
        &mut self,
        number: u64,
        data: Option<u32>,
        line: &mut VecDeque<bool>,
    ) -> Result<u32, String> {
        self.0.borrow_mut().asked.push((number, data));
        let edges = self.0.borrow().edges;
        for _ in 0..edges {
            self.edge(line)?;
        }
        Ok(data.map_or(0x8765_4320 + number as u32, |_| 0))
    }

    fn reset(&mut self) -> Result<(), String> {
        let mut told = self.0.borrow_mut();
        told.resets += 1;
        told.now = 0;
        if told.never_resets {
            return Err("it does not reset".to_owned());
        }
        Ok(())
    }
}

/// `program` at the beginning of the RAM of a board with a block of 16 bytes beside it, whose line is at source 12.
fn with(told: Told, source: Option<usize>, program: &[u32]) -> (Beside, Block, ArchitecturalState) {
    let block = Block(Rc::new(RefCell::new(Told { size: 16, ..told })));
    let board = Assembled::new(&PLAN, b"", VirtioBlk::new(Vec::new()));
    let mut machine = Beside::new(board, Box::new(block.clone()), BASE, source).expect("it fits");
    let bytes: Vec<u8> = program.iter().flat_map(|word| word.to_le_bytes()).collect();
    machine
        .board_mut()
        .load_image(RAM, &bytes)
        .expect("it fits");
    (machine, block, ArchitecturalState::zeroed_at(RAM))
}

fn runs(machine: &mut Beside, hart: &mut ArchitecturalState, steps: u64) {
    let end = machine.run_heard(hart, steps, &mut NoHartObserver);
    assert!(matches!(end, Ok(Stop::Steps)), "{end:?}");
}

/// The controller hands source 12 to machine mode.
fn listens(machine: &mut Beside) {
    for (addr, data) in [(PLIC + 48, 1), (PLIC + 0x2000, 1 << 12)] {
        let width = AccessWidth::W;
        let done = machine.request(Request::Store { width, addr, data });
        assert_eq!(done, Ok(Response::StoreDone));
    }
}

/// The processor does one instruction, and everything on the board goes on for as many steps as the block makes it wait.
#[test]
fn the_board_goes_on_while_the_processor_waits() {
    let program = [
        0x6000_02b7, // lui x5, 0x60000
        0x0082_a303, // lw x6, 8(x5)
        0x0062_a223, // sw x6, 4(x5)
        0x0070_0393, // addi x7, x0, 7
        NOTHING,
    ];
    for edges in [1, 2, 5] {
        let told = Told {
            edges,
            ..Told::default()
        };
        let (mut machine, block, mut hart) = with(told, None, &program);
        let mut after = Vec::new();
        for _ in 0..5 {
            runs(&mut machine, &mut hart, 1);
            let time = machine.board().timer().expect("it has one").mtime();
            assert_eq!(time, machine.board().now(), "one tick for each step");
            after.push(time as usize);
        }
        assert_eq!(
            after,
            [1, 1 + edges, 1 + 2 * edges, 2 + 2 * edges, 3 + 2 * edges]
        );
        let told = block.0.borrow();
        assert_eq!(
            told.now,
            3 + 2 * edges,
            "an edge for each step of the board"
        );
        assert_eq!(told.asked, [(2, None), (1, Some(0x8765_4322))]);
        assert_eq!([hart.read_x(6), hart.read_x(7)], [0xFFFF_FFFF_8765_4322, 7]);
        assert_eq!(machine.uses(), [2, 2 * (edges as u64 - 1)]);
    }
}

/// The controller sees the line one step after the step in which it changed, and keeps what it saw while the processor waited.
#[test]
fn the_line_reaches_the_controller() {
    let reads = 0x0002_a303; // lw x6, 0(x5)
    let program = [0x6000_02b7, NOTHING];
    let told = Told {
        edges: 1,
        high: (3..9).collect(),
        ..Told::default()
    };
    let (mut machine, _, mut hart) = with(told, Some(12), &program);
    listens(&mut machine);
    let mut seen = Vec::new();
    for _ in 0..12 {
        runs(&mut machine, &mut hart, 1);
        seen.push(machine.board().inputs().machine_external);
    }
    // The request stays until it is claimed, although the line has fallen.
    assert_eq!(
        seen,
        [false, false, false, true, true, true, true, true, true, true, true, true]
    );

    // Nobody claims, but a program that asks later sees a short pulse too.
    let program = [0x6000_02b7, reads, NOTHING];
    for (high, comes) in [
        (vec![3], true),
        (vec![0], true),
        (vec![5], true),
        (vec![6], false),
    ] {
        let told = Told {
            edges: 5,
            high: high.clone(),
            ..Told::default()
        };
        let (mut machine, _, mut hart) = with(told, Some(12), &program);
        listens(&mut machine);
        runs(&mut machine, &mut hart, 2);
        assert_eq!(machine.board().inputs().machine_external, comes, "{high:?}");
        assert!(machine.interrupts());
    }
    // A line that leads nowhere.
    let told = Told {
        edges: 1,
        high: (0..99).collect(),
        ..Told::default()
    };
    let (mut machine, _, mut hart) = with(told, None, &program);
    listens(&mut machine);
    runs(&mut machine, &mut hart, 20);
    assert!(!machine.board().inputs().machine_external && !machine.interrupts());
}

/// A claimed request comes again as long as the line is high, and not when it is low.
#[test]
fn a_line_that_stays_high_asks_again() {
    let program = [0x6000_02b7, NOTHING];
    for (high, again) in [((2..99).collect::<Vec<_>>(), 12), ((1..2).collect(), 0)] {
        let told = Told {
            edges: 1,
            high,
            ..Told::default()
        };
        let (mut machine, _, mut hart) = with(told, Some(12), &program);
        listens(&mut machine);
        let claim = PLIC + 0x20_0004;
        let claims = |machine: &mut Beside| {
            let width = AccessWidth::W;
            let Ok(Response::Load(source)) = machine.request(Request::Load { width, addr: claim })
            else {
                panic!("the controller answers");
            };
            let data = source;
            machine
                .request(Request::Store {
                    width,
                    addr: claim,
                    data,
                })
                .expect("it takes it");
            source
        };
        assert_eq!(claims(&mut machine), 0);
        runs(&mut machine, &mut hart, 4);
        assert_eq!(claims(&mut machine), 12);
        runs(&mut machine, &mut hart, 8);
        assert_eq!(claims(&mut machine), again);
        assert_eq!(claims(&mut machine), again);
    }
}

/// The odd board's controller lets a source rest for 40 steps behind its completion. A line that falls in the last of them has asked again,
/// as one of the board's own parts would have.
#[test]
fn a_line_falls_while_its_source_rests() {
    let plic = crate::oddboard::map::PLIC0.base;
    let ram = crate::oddboard::map::RAM0.base;
    for (last, again) in [(39, false), (40, false), (41, true), (42, true)] {
        // Edge 2 is the one of step 3, and the completion comes behind step 3. The first low edge is that of step `last + 2`.
        let told = Told {
            size: 16,
            edges: 1,
            high: (2..=last).collect(),
            ..Told::default()
        };
        let board = Assembled::new(&crate::oddboard::map::PLAN, b"", VirtioBlk::new(Vec::new()));
        let block = Block(Rc::new(RefCell::new(told)));
        let mut machine = Beside::new(board, Box::new(block), BASE, Some(12)).expect("it fits");
        machine
            .board_mut()
            .load_image(ram, &NOTHING.to_le_bytes())
            .expect("it fits");
        let mut asks = |request| machine.request(request).expect("it answers");
        let width = AccessWidth::W;
        // On this board the first context is the supervisor's.
        for (addr, data) in [(plic + 48, 1), (plic + 0x2080, 1 << 12)] {
            asks(Request::Store { width, addr, data });
        }
        let mut hart = ArchitecturalState::zeroed_at(ram);
        runs(&mut machine, &mut hart, 3);
        assert!(machine.board().inputs().machine_external);
        let addr = plic + 0x20_1004;
        assert_eq!(
            machine.request(Request::Load { width, addr }),
            Ok(Response::Load(12))
        );
        machine
            .request(Request::Store {
                width,
                addr,
                data: 12,
            })
            .expect("it answers");
        assert!(!machine.board().inputs().machine_external);
        runs(&mut machine, &mut hart, 60);
        assert_eq!(machine.board().inputs().machine_external, again, "{last}");
    }
}

#[test]
fn only_words_reach_the_block() {
    let told = Told {
        edges: 1,
        ..Told::default()
    };
    let (mut machine, block, _) = with(told, None, &[NOTHING]);
    let refused = |machine: &mut Beside, request| match machine.request(request) {
        Err(BoundaryError::Target(why)) => why,
        other => panic!("{request:?}: {other:?}"),
    };
    for (width, len) in [
        (AccessWidth::B, 1),
        (AccessWidth::H, 2),
        (AccessWidth::D, 8),
    ] {
        for addr in [BASE, BASE + 8, BASE + 16 - len] {
            for request in [
                Request::Load { width, addr },
                Request::Store {
                    width,
                    addr,
                    data: 1,
                },
            ] {
                assert_eq!(refused(&mut machine, request), Failure::AccessFault);
            }
        }
    }
    let (width, addr) = (AccessWidth::W, BASE + 2);
    assert_eq!(
        refused(&mut machine, Request::Load { width, addr }),
        Failure::Misaligned
    );
    for request in [
        Request::Fetch { addr: BASE },
        Request::AtomicLoad { width, addr: BASE },
        Request::StorePermission { width, addr: BASE },
        // Before and behind the block there is nothing.
        Request::Load {
            width,
            addr: BASE - 4,
        },
        Request::Load {
            width,
            addr: BASE + 16,
        },
    ] {
        assert_eq!(refused(&mut machine, request), Failure::AccessFault);
    }
    assert!(block.0.borrow().asked.is_empty() && machine.uses() == [0, 0]);
    let last = machine.request(Request::Load {
        width,
        addr: BASE + 12,
    });
    assert_eq!(last, Ok(Response::Load(0x8765_4323)));
    // The board's own places are where they were.
    let own = machine.request(Request::Load { width, addr: RAM });
    assert_eq!(own, Ok(Response::Load(NOTHING.into())));
}

/// The run ends with the block's own words, and what it said stays so.
#[test]
fn a_block_that_fails_ends_the_run() {
    let program = [0x6000_02b7, 0x0002_a303, 0x0070_0393, NOTHING];
    // In a step without an access, in the first, a middle and the last edge of one, and behind it.
    for (at, done) in [(0, 1), (1, 2), (3, 2), (5, 2), (6, 3), (7, 4)] {
        let told = Told {
            edges: 5,
            breaks_at: Some(at),
            ..Told::default()
        };
        let (mut machine, _, mut hart) = with(told, None, &program);
        let end = machine.run_heard(&mut hart, 99, &mut NoHartObserver);
        assert_eq!(end.expect_err("it broke"), format!("it broke at edge {at}"));
        // The step in which it broke is the last one.
        assert_eq!(hart.read_csr(CSR_MINSTRET), done, "edge {at}");
    }
    let told = Told {
        edges: 1,
        never_resets: true,
        ..Told::default()
    };
    let (machine, _, _) = with(told, None, &program);
    let mut machine = machine.restarted(b"");
    let end = machine.run_heard(
        &mut ArchitecturalState::zeroed_at(RAM),
        1,
        &mut NoHartObserver,
    );
    assert_eq!(end.expect_err("it broke"), "it does not reset");
}

/// The block has its reset too, and nothing of the line is left.
#[test]
fn a_reset_is_one_for_both() {
    let program = [0x6000_02b7, 0x0002_a303, NOTHING];
    let told = Told {
        edges: 3,
        high: vec![1, 2, 3],
        ..Told::default()
    };
    let (mut machine, block, mut hart) = with(told, Some(12), &program);
    listens(&mut machine);
    runs(&mut machine, &mut hart, 2);
    assert!(machine.board().inputs().machine_external);
    let mut machine = machine.restarted(b"");
    assert_eq!((block.0.borrow().resets, block.0.borrow().now), (1, 0));
    assert_eq!(machine.board().now(), 0);
    let bytes: Vec<u8> = program.iter().flat_map(|word| word.to_le_bytes()).collect();
    machine
        .board_mut()
        .load_image(RAM, &bytes)
        .expect("it fits");
    listens(&mut machine);
    let mut hart = ArchitecturalState::zeroed_at(RAM);
    runs(&mut machine, &mut hart, 1);
    assert!(!machine.board().inputs().machine_external);
    runs(&mut machine, &mut hart, 1);
    assert!(machine.board().inputs().machine_external);
    assert_eq!(block.0.borrow().now, 4);
}

/// Many steps in one call are the same steps, and another hart hears at once what the controller has told the first one.
#[test]
fn steps_go_together_or_one_by_one() {
    let program = [
        0x0000_0297, // auipc x5, 0
        0x1002_8293, // addi x5, x5, 0x100
        0x3052_9073, // csrrw x0, mtvec, x5
        0x0000_12b7, // lui x5, 1
        0x8002_8293, // addi x5, x5, -0x800
        0x3042_9073, // csrrw x0, mie, x5
        0x3004_6073, // csrrsi x0, mstatus, 8
        NOTHING,
    ];
    let told = || Told {
        edges: 1,
        high: (12..99).collect(),
        ..Told::default()
    };
    let (mut whole, _, mut one) = with(told(), Some(12), &program);
    let (mut parts, _, mut other) = with(told(), Some(12), &program);
    for machine in [&mut whole, &mut parts] {
        machine
            .board_mut()
            .load_image(RAM + 0x100, &NOTHING.to_le_bytes())
            .expect("it fits");
        listens(machine);
    }
    runs(&mut whole, &mut one, 13);
    for _ in 0..13 {
        runs(&mut parts, &mut other, 1);
    }
    assert_eq!(
        [one.pc(), other.pc()],
        [RAM + 0x1c; 2],
        "the line has only just reached the controller"
    );
    runs(&mut whole, &mut one, 7);
    for _ in 0..7 {
        runs(&mut parts, &mut other, 1);
    }
    assert_eq!(one.pc(), RAM + 0x100, "the interrupt came");
    assert!(one == other);

    let program = [0x3440_22f3, NOTHING]; // csrrs x5, mip, x0
    let (mut machine, _, mut hart) = with(told(), Some(12), &program);
    listens(&mut machine);
    runs(&mut machine, &mut hart, 20);
    assert_eq!(
        hart.read_x(5) >> 11 & 1,
        0,
        "it read them before the line was high"
    );
    let mut hart = ArchitecturalState::zeroed_at(RAM);
    runs(&mut machine, &mut hart, 1);
    assert_eq!(hart.read_x(5) >> 11 & 1, 1);
}

/// The controller is a new one after a reset. A line that is high at once is news to it, although it was high before.
#[test]
fn a_line_is_high_right_behind_a_reset() {
    let told = Told {
        edges: 1,
        high: vec![0, 1],
        ..Told::default()
    };
    let (mut machine, _, mut hart) = with(told, Some(12), &[NOTHING]);
    listens(&mut machine);
    runs(&mut machine, &mut hart, 2);
    assert!(machine.board().inputs().machine_external);
    let mut machine = machine.restarted(b"");
    machine
        .board_mut()
        .load_image(RAM, &NOTHING.to_le_bytes())
        .expect("it fits");
    listens(&mut machine);
    assert!(!machine.board().inputs().machine_external);
    runs(&mut machine, &mut ArchitecturalState::zeroed_at(RAM), 1);
    assert!(machine.board().inputs().machine_external);
}

/// A program that ends its run ends it with a block beside the board too.
#[test]
fn the_test_device_ends_the_run() {
    let program = [
        0x0010_0537, // lui x10, 0x100
        0x0000_5737, // lui x14, 5
        0x5557_0713, // addi x14, x14, 0x555
        0x00e5_2023, // sw x14, 0(x10)
        NOTHING,
    ];
    let (mut machine, block, mut hart) = with(
        Told {
            edges: 1,
            ..Told::default()
        },
        None,
        &program,
    );
    // It is told in the step that asks for it, and again whenever somebody wants to go on.
    for steps in [4, 99, 0] {
        let end = machine.run_heard(&mut hart, steps, &mut NoHartObserver);
        assert!(matches!(end, Ok(Stop::Asked(_))), "{end:?}");
        assert_eq!(block.0.borrow().now, 4);
    }
}

#[test]
fn where_a_block_can_stand() {
    let at = |base, size, source| fits(&PLAN, Region { base, size }, source);
    for (base, size, source) in [
        (BASE, 4, None),
        (BASE, 1 << 28, Some(1)),
        (0, 0x1000, Some(95)),
        (u64::MAX - 15, 16, Some(9)),
        // Right before the serial port, and right behind the RAM.
        (0x0FFF_FFF0, 16, None),
        (0x8800_0000, 16, None),
    ] {
        assert_eq!(at(base, size, source), Ok(()), "{base:#x}");
    }
    for (base, size, source, why) in [
        (BASE, 0, None, "a power of 2"),
        (BASE, 2, None, "a power of 2"),
        (BASE, 24, None, "a power of 2"),
        (BASE + 8, 16, None, "a multiple of its size"),
        (0x1000_0000, 16, None, "uart0 is there"),
        (0x1000_0000, 4, None, "uart0 is there"),
        (0x87FF_FFF0, 16, None, "ram0 is there"),
        (0, 1 << 32, None, "is there"),
        (BASE, 16, Some(0), "there are 1 to 95"),
        (BASE, 16, Some(96), "there are 1 to 95"),
        (BASE, 16, Some(10), "uart0 has it"),
        (BASE, 16, Some(11), "rtc0 has it"),
    ] {
        let said = at(base, size, source).expect_err(why);
        assert!(said.contains(why), "{said}");
    }
    // A machine is only made where the block fits.
    let block = Block(Rc::new(RefCell::new(Told {
        size: 16,
        ..Told::default()
    })));
    let board = Assembled::new(&PLAN, b"", VirtioBlk::new(Vec::new()));
    let said = Beside::new(board, Box::new(block), RAM, None)
        .err()
        .expect("the RAM is there");
    assert!(said.contains("ram0 is there"), "{said}");
    let region = Region {
        base: BASE,
        size: 16,
    };
    assert_eq!(fits(&virtboard::map::PLAN, region, None), Ok(()));
    let said = fits(&virtboard::map::PLAN, region, Some(1)).expect_err("it has none");
    assert_eq!(said, "virtboard-lab-v0 has no interrupt controller");
}
