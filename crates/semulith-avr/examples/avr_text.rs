//! For comparisons with another assembler. `avr_text` prints every instruction with its text at address 0, one line each: `HEX text`. `avr_text FILE`
//! assembles the file for address 0 and prints its bytes in hexadecimal.
use semulith_avr::{asm, decode};
use std::io::Write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    if let Some(file) = std::env::args().nth(1) {
        let program = asm::assemble(0, &std::fs::read_to_string(file)?)?;
        for byte in program.bytes {
            write!(out, "{byte:02x}")?;
        }
        writeln!(out)?;
        return Ok(());
    }
    for first in 0..=0xFFFF_u16 {
        if !decode::is_wide(decode::table(), first) {
            if let Some(text) = asm::text_of(first.into(), 0) {
                writeln!(out, "{first:04x} {text}")?;
            }
            continue;
        }
        // Each bit of the second word alone, and all together.
        for second in (0..16).map(|bit| 1 << bit).chain([0, 0xFFFF]) {
            let op = u32::from(first) << 16 | second;
            if let Some(text) = asm::text_of(op, 0) {
                writeln!(out, "{op:08x} {text}")?;
            }
        }
    }
    Ok(())
}
