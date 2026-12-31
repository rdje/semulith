//! Refuses to build `semulith-core` without its generated sources (`GEN-UNTRACK.5`).
//!
//! Six files this crate compiles or reads are written by `scripts/regenerate_sources.py` (`make sources`) from the
//! profiles' tracked descriptors. Without them rustc would report a missing module and suggest creating the file by
//! hand, which is exactly what a generated file must never be; this script names the step instead. It only checks
//! that the files exist: whether each is its generator's current output is DEF-GEN's, STATE-GEN's and FP-VECTORS'
//! question, at every commit.

use std::path::Path;
use std::process::ExitCode;

/// The generated files, relative to this crate's directory.
const GENERATED: &[&str] = &[
    "src/definition.rs",
    "src/definition_e31.rs",
    "src/definition_hazard3.rs",
    "src/definition_rv64gc.rs",
    "src/state.rs",
    "src/state_e31.rs",
    "src/state_hazard3.rs",
    "src/state_rv64gc.rs",
    "src/fp/tests/vectors.rs",
    "src/fp/tests/fixtures.txt",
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
        "semulith-core: {} generated source(s) missing: {}.\n\
         Write them from the repository root with `make sources` (python3 -B scripts/regenerate_sources.py); \
         never by hand.",
        missing.len(),
        missing.join(", ")
    );
    ExitCode::FAILURE
}
