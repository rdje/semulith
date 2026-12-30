//! For comparisons with another assembler. `text` prints every instruction with its text at address 0, one line each: `HEX text`. `text FILE`
//! assembles the file for address 0 and prints its bytes in hexadecimal.
use semulith_armv6m::{asm, decode};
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
    for op in (0..=0xFFFF).filter(|op| !decode::is_wide(*op)) {
        if let Some(text) = asm::text_of(op, 0) {
            writeln!(out, "{op:04x} {text}")?;
        }
    }
    // Of those with 32 bits: numbers that change every field, by a sequence that comes to every number.
    let mut op = 1_u32;
    let mut found = 0;
    while found < 60_000 {
        op = op.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        // The pattern of BL is that of a sixteenth of all; the others are drawn from what they leave open.
        let drawn = match op >> 28 {
            0..=11 => op & 0x07FF_2FFF | 0xF000_D000,
            12 => op & 0xF_00FF | 0xF380_8800,
            13 => op & 0xFFF | 0xF3EF_8000,
            14 => op & 0x3F | 0xF3BF_8F40,
            _ => op & 0xF_0FFF | 0xF7F0_A000,
        };
        if let Some(text) = asm::text_of(drawn, 0) {
            writeln!(out, "{drawn:08x} {text}")?;
            found += 1;
        }
    }
    Ok(())
}
