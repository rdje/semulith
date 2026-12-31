//! Refuses to build `semulith-verify` without its generated sources (`GEN-UNTRACK.5`).
//!
//! Four files this crate compiles or reads are written by `scripts/regenerate_sources.py` (`make sources`) from the
//! profiles' tracked guest corpora and the M-vector generator. Without them rustc would report a missing module and
//! suggest creating the file by hand, which is exactly what a generated file must never be; this script names the step
//! instead. It only checks that the files exist: whether each is its generator's current output is GUEST-GEN's and
//! M-VECTORS' question, at every commit. The files it reads from `semulith-core` are that crate's build script's.

use std::path::Path;
use std::process::ExitCode;

/// The generated files, relative to this crate's directory.
const GENERATED: &[&str] = &[
    "src/guests.rs",
    "src/guests_e31.rs",
    "src/guests_hazard3.rs",
    "src/guests_rv64gc.rs",
    "src/m_vectors/vectors.txt",
];

fn main() -> ExitCode {
    let crate_dir = env!("CARGO_MANIFEST_DIR");
    let missing: Vec<&str> = GENERATED
        .iter()
        .copied()
        .inspect(|path| println!("cargo:rerun-if-changed={path}"))
        .filter(|path| !Path::new(crate_dir).join(path).is_file())
        .collect();
    if missing.is_empty() {
        return ExitCode::SUCCESS;
    }
    eprintln!(
        "semulith-verify: {} generated source(s) missing: {}.\n\
         Write them from the repository root with `make sources` (python3 -B scripts/regenerate_sources.py); \
         never by hand.",
        missing.len(),
        missing.join(", ")
    );
    ExitCode::FAILURE
}
