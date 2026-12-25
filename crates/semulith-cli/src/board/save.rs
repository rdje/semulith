//! The processor and the RAM as a run left them, in two files of a new directory (`P6-LINUX.3`).
//!
//! `processor.sexp` has the pc, the mode, the registers and every CSR that has storage of its own;
//! `ram.bin` has the whole RAM, from its first byte. The devices are not in it.
use semulith_core::privilege::PrivilegedHart;
use semulith_core::state_rv64gc::{ArchitecturalState, CSR_ELEMENTS};
use std::fmt::Write;
use std::io::Result;
use std::path::Path;

/// Save `hart` and `ram`, which starts at `base`, in `directory`.
///
/// # Errors
/// The directory is there already, or it or a file in it cannot be written.
pub fn save(directory: &str, hart: &ArchitecturalState, base: u64, ram: &[u8]) -> Result<()> {
    let directory = Path::new(directory);
    std::fs::create_dir(directory)?;
    std::fs::write(directory.join("processor.sexp"), processor(hart, base))?;
    std::fs::write(directory.join("ram.bin"), ram)
}

fn processor(hart: &ArchitecturalState, base: u64) -> String {
    let mut text = format!(
        "(processor\n  (pc \"{:#x}\")\n  (mode {:?})\n  (ram_base \"{base:#x}\")\n",
        hart.pc(),
        hart.mode()
    );
    let mut line = |kind: &str, name: &str, value: u64| {
        writeln!(text, "  ({kind} {name} \"{value:#x}\")").expect("a string takes all");
    };
    for number in 0..32 {
        line("x", &number.to_string(), hart.read_x(number));
    }
    for number in 0..32 {
        line("f", &number.to_string(), hart.read_f(number));
    }
    for csr in &CSR_ELEMENTS {
        if let Some(index) = ArchitecturalState::csr_index(csr.address) {
            line("csr", csr.name, hart.csr_raw(index));
        }
    }
    text + ")\n"
}
