//! A run that stops in the middle and goes on later, in another process (`P7-COMPUTER.6`).
//!
//! The file holds all that the rest of the run depends on: the processor, the board with its memory, its
//! disk and what its devices have under way, how far the run has come, what is still to be typed, and
//! what is left of a network recording. Another machine that is a program has a state of its own, which
//! nobody here can save, so a run with one cannot be stopped this way; its recording can be played.
//!
//! Before anything runs the file must prove that it fits:
//!
//! - it is whole: a SHA-256 stands before everything else;
//! - it was written by this very build of `semulith`. What the bytes mean is the code's to say, and a
//!   part that has one value more would read all the others wrong;
//! - it is of this board, this program and, if a file is the disk, that disk as it was.
use super::{Machine, Outside, Progress, Shares};
use semulith_board::carried;
use semulith_board::carry::{Carrier, Carry, Damaged};
use semulith_board::virtio_blk::VirtioBlk;
use semulith_core::state_rv64gc::ArchitecturalState;
use semulith_verify::sha256::sha256_hex;
use std::fs::File;
use std::io::Write;

const MAGIC: &[u8] = b"semulith snapshot\n";
const DIGEST: usize = 64;

/// What a run was begun with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Origin {
    /// The digest of this executable file.
    build: String,
    board: String,
    /// The digest of the program's file.
    program: String,
    /// The digest of the file that is the disk, and whether it can only be read.
    disk: Option<Disk>,
}
carried!(Origin {
    build,
    board,
    program,
    disk
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Disk {
    digest: String,
    read_only: bool,
}
carried!(Disk { digest, read_only });

impl Origin {
    /// `program` is the program's file, and `disk` the disk as its file has it.
    pub fn new(
        board: &str,
        program: &[u8],
        disk: Option<(&VirtioBlk, bool)>,
    ) -> Result<Self, String> {
        let build = std::env::current_exe().and_then(std::fs::read);
        let build = build.map_err(|why| format!("this program cannot read its own file: {why}"))?;
        Ok(Self {
            build: sha256_hex(&build),
            board: board.to_owned(),
            program: sha256_hex(program),
            disk: disk.map(|(disk, read_only)| Disk {
                digest: sha256_hex(&disk.clone().contents()),
                read_only,
            }),
        })
    }

    /// Why a run that began as `self` cannot go on as `now`.
    fn differs(&self, now: &Self) -> Option<String> {
        if self.build != now.build {
            return Some("it was written by another build of semulith".to_owned());
        }
        if self.board != now.board {
            return Some(format!(
                "it is of {}, and this is {}",
                self.board, now.board
            ));
        }
        if self.program != now.program {
            return Some("it is of another program".to_owned());
        }
        match (&self.disk, &now.disk) {
            (None, Some(_)) => Some("its run began without a disk".to_owned()),
            (Some(began), Some(is)) if began.read_only != is.read_only => {
                let how = if is.read_only { "written" } else { "only read" };
                Some(format!("its disk can be {how}"))
            }
            (Some(began), Some(is)) if began.digest != is.digest => {
                Some("the disk is not as it was when the run began".to_owned())
            }
            _ => None,
        }
    }

    /// Whether the run began with a file that gets what is on its disk in the end.
    pub fn has_a_file(&self) -> bool {
        self.disk.as_ref().is_some_and(|disk| !disk.read_only)
    }
}

/// The file, but for what stands before its digest.
#[derive(Default)]
struct Contents {
    origin: Origin,
    state: Vec<u8>,
}
carried!(Contents { origin, state });

/// All of a run that its snapshot holds.
pub struct Run<'a, M> {
    pub hart: &'a mut ArchitecturalState,
    pub board: &'a mut M,
    pub progress: &'a mut Progress,
    pub shares: &'a mut Shares,
    pub outside: &'a mut Outside,
}

impl<M: Machine> Carry for Run<'_, M> {
    fn carry(&mut self, by: &mut Carrier<'_>) -> Result<(), Damaged> {
        let Self {
            hart,
            board,
            progress,
            shares,
            outside,
        } = self;
        hart.carry(by)?;
        board.state(by)?;
        progress.carry(by)?;
        shares.carry(by)?;
        outside.typist.script.carry(by)?;
        outside.network.carry(by)
    }
}

/// Write `run` to a new file at `path`.
///
/// # Errors
/// Why there is no such file now.
pub fn save<M: Machine>(path: &str, origin: &Origin, run: &mut Run<'_, M>) -> Result<(), String> {
    let mut contents = Contents {
        origin: origin.clone(),
        state: Carrier::out(run),
    };
    let contents = Carrier::out(&mut contents);
    let digest = sha256_hex(&contents);
    let mut file = File::create_new(path).map_err(|why| why.to_string())?;
    let written = [MAGIC, digest.as_bytes(), &contents]
        .iter()
        .try_for_each(|part| file.write_all(part))
        .and_then(|()| file.sync_all());
    if written.is_err() {
        // Best effort: the reason to report is why it could not be written.
        let _ = std::fs::remove_file(path);
    }
    written.map_err(|why| why.to_string())
}

/// A snapshot that is whole.
pub struct Saved(Contents);

/// Every refusal of a file that is whole, and does not mean what it should.
fn meaningless(Damaged(what): Damaged) -> String {
    format!("it was written by another build of semulith: {what}")
}

impl Saved {
    /// Read the file at `path`.
    ///
    /// # Errors
    /// Why it is no snapshot, or no whole one.
    pub fn read(path: &str) -> Result<Self, String> {
        let file = std::fs::read(path).map_err(|why| why.to_string())?;
        let rest = file.strip_prefix(MAGIC).ok_or("it is no snapshot")?;
        let damaged = "it is damaged: its contents do not have its digest";
        let (digest, contents) = rest.split_at_checked(DIGEST).ok_or(damaged)?;
        if sha256_hex(contents).as_bytes() != digest {
            return Err(damaged.to_owned());
        }
        let mut read = Contents::default();
        Carrier::back(contents, &mut read).map_err(meaningless)?;
        Ok(Self(read))
    }

    /// Give `run` the state, if it is that of a run which began as `now`. Returns how that run began.
    ///
    /// # Errors
    /// Why it cannot go on. `run` is then of no use.
    pub fn go_on<M: Machine>(self, now: &Origin, run: &mut Run<'_, M>) -> Result<Origin, String> {
        let Contents { origin, state } = self.0;
        if let Some(why) = origin.differs(now) {
            return Err(why);
        }
        Carrier::back(&state, run).map_err(meaningless)?;
        Ok(origin)
    }
}
