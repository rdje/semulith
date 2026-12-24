//! What every board's tests share: the laboratory's programs and memory, which a board has to match.
use crate::bus::Region;
use semulith_core::env::{AccessWidth, Environment, Request};
use semulith_core::state_rv64gc::ArchitecturalState;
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

/// Run one of the laboratory's guests on `board`: every step gives what it gives there, and so does
/// the memory at the end.
pub(crate) fn runs_unchanged(guest: &Guest, board: &mut impl Board) {
    let name = guest.name;
    let (laboratory, memory) = run_rv64gc::run_guest(guest);
    board.place(guest.entry, guest.image);
    let mut hart = ArchitecturalState::zeroed_at(guest.entry);
    for (number, step) in laboratory.steps.iter().enumerate() {
        let before: Vec<u64> = (0..32).map(|x| hart.read_x(x)).collect();
        assert_eq!(hart.pc(), step.pc, "{name} step {number}");
        board.step(&mut hart);
        let writes: Vec<(u8, u64)> = (0..32)
            .map(|x| (x, hart.read_x(x)))
            .filter(|(x, now)| before[usize::from(*x)] != *now)
            .collect();
        let seen = (hart.mode(), &writes);
        assert_eq!(seen, (step.mode, &step.writes), "{name} step {number}");
    }
    let written = memory.bytes();
    assert_eq!(board.held(guest.entry, written.len()), written, "{name}");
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
            for request in requests(addr) {
                let answer = board.request(request);
                assert_eq!(answer, laboratory.request(request), "{request:x?}");
            }
        }
        assert_eq!(board.held(base, WINDOW), laboratory.bytes());
    }
}
