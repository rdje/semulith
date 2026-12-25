//! What every board's tests share: the laboratory's programs and memory, which a board has to match.
use crate::bus::Region;
use semulith_core::env::{AccessWidth, Environment, Request};
use semulith_core::state_rv64gc::{ArchitecturalState, CSR_COUNT};
use semulith_verify::fixtures::FlatMemory;
use semulith_verify::guests_rv64gc::Guest;
use semulith_verify::run_rv64gc;

pub(crate) const WIDTHS: [AccessWidth; 4] = [
    AccessWidth::B,
    AccessWidth::H,
    AccessWidth::W,
    AccessWidth::D,
];

/// Every request there is at `addr`.
pub(crate) fn requests(addr: u64) -> Vec<Request> {
    let data = 0x8899_AABB_CCDD_EEFF;
    let mut requests = vec![
        Request::Fetch { addr },
        Request::FetchParcel { addr },
        Request::WalkAccess { addr },
    ];
    for width in WIDTHS {
        requests.push(Request::Store { width, addr, data });
        requests.push(Request::Load { width, addr });
        requests.push(Request::AtomicLoad { width, addr });
        requests.push(Request::StorePermission { width, addr });
    }
    requests
}

/// What the shared tests need of a board.
pub(crate) trait Board: Environment {
    /// One step of the hart, which ends no run.
    fn step(&mut self, hart: &mut ArchitecturalState);
    /// Place an image in RAM.
    fn place(&mut self, addr: u64, image: &[u8]);
    /// `len` bytes of RAM from `addr`.
    fn held(&self, addr: u64, len: usize) -> Vec<u8>;
}

/// Run one of the laboratory's guests on `board` and there, step by step. After each step the two
/// harts agree in the program counter, the mode, every register and every CSR, and at the end so do
/// the two memories. The first difference is the error.
pub(crate) fn runs_unchanged(guest: &Guest, board: &mut impl Board) -> Result<(), String> {
    let mut laboratory = run_rv64gc::guest_env(guest);
    board.place(guest.entry, guest.image);
    let mut harts = [(); 2].map(|()| ArchitecturalState::zeroed_at(guest.entry));
    let [there, here] = &mut harts;
    for step in 0..guest.executed_steps {
        let ran = run_rv64gc::run_from(&mut laboratory, there, 1);
        assert_eq!(ran.steps.len(), 1, "{} ends at step {step}", guest.name);
        board.step(here);
        if let Some(difference) = difference(there, here) {
            return Err(format!("{} step {step}: {difference}", guest.name));
        }
    }
    let written = laboratory.bytes();
    if board.held(guest.entry, written.len()) != written {
        return Err(format!("{}: the memory at the end", guest.name));
    }
    Ok(())
}

/// The first place where two harts differ, with what each has there.
fn difference(there: &ArchitecturalState, here: &ArchitecturalState) -> Option<String> {
    if there.mode() != here.mode() {
        return Some(format!("mode {:?} and {:?}", there.mode(), here.mode()));
    }
    let all = |hart: &ArchitecturalState| {
        let x = (0..32).map(|index| ("x", hart.read_x(index)));
        let f = (0..32).map(|index| ("f", hart.read_f(index)));
        let csrs = (0..CSR_COUNT).map(|index| ("csr", hart.read_csr(index)));
        [("pc", hart.pc())]
            .into_iter()
            .chain(x)
            .chain(f)
            .chain(csrs)
            .collect::<Vec<_>>()
    };
    let (there, here) = (all(there), all(here));
    let first = there.iter().zip(&here).position(|(a, b)| a != b)?;
    let name = there[first].0;
    let number = there[..first].iter().filter(|(n, _)| *n == name).count();
    Some(format!(
        "{name}{number} {:#x} and {:#x}",
        there[first].1, here[first].1
    ))
}

/// RAM answers as the laboratory's memory does, request by request, at both its edges. The
/// laboratory's region is as small as each edge needs.
pub(crate) fn ram_answers_alike(board: &mut impl Board, ram: Region) {
    const WINDOW: usize = 0x2000;
    let end = ram.base + ram.size;
    for (base, edge) in [(ram.base, ram.base), (end - WINDOW as u64, end)] {
        let mut laboratory = FlatMemory::with_fetch_align(base, WINDOW, 2);
        let middle = base + 0x1000;
        let near = |address: u64| address - 9..address + 10;
        for addr in near(edge)
            .chain(near(middle))
            .chain([0, 1, u64::MAX - 7, u64::MAX])
        {
            // Twice, so that every kind of read also finds what the stores have left.
            for request in [requests(addr), requests(addr)].concat() {
                let answer = board.request(request);
                assert_eq!(answer, laboratory.request(request), "{request:x?}");
            }
        }
        assert_eq!(board.held(base, WINDOW), laboratory.bytes());
    }
}
