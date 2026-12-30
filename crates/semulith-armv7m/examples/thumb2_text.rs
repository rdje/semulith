//! For comparisons with another assembler. `thumb2_text` prints instructions with their texts at address 0, one line each: `HEX text`: each halfword that
//! is one, and several hundred of each encoding with 32 bits. `thumb2_text FILE` assembles the file for address 0 and prints its bytes in hexadecimal.
//!
//! Of an instruction in an IT block, only its own line is there. Its condition says which `it` stands before it.
use semulith_armv7m::{asm, decode, definition::PATTERNS};
use std::io::Write;

const OF_EACH: usize = 300;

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
    // An instruction alone, or in an IT block for this condition.
    let mut say = |op: u32, condition: Option<u8>| -> std::io::Result<bool> {
        let digits = if decode::is_wide(op >> 16) { 8 } else { 4 };
        let Some(text) = asm::text_of(op, 0, condition) else {
            return Ok(false);
        };
        writeln!(out, "{op:0digits$x} {text}")?;
        Ok(true)
    };
    // What may stand in an IT block, by the manual: not another one, no branch with a condition of its own, and none of these. The other
    // branches are left out because the listing does not show the block, and without it their text is that of a branch with a condition.
    let is_free = |row: &str| {
        !matches!(
            row,
            "it" | "b-1" | "b-2" | "b-3" | "b-4" | "cbz" | "cps" | "bkpt"
        )
    };
    for op in (0..=0xFFFF).filter(|op| !decode::is_wide(*op)) {
        say(op, None)?;
        let row = usize::from(decode::table().row(op));
        if PATTERNS.get(row).is_some_and(|p| is_free(p.name)) {
            say(op, Some((op % 14) as u8))?;
        }
    }
    // Numbers that change every field, by a sequence that comes to every number.
    let mut state = 1_u32;
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        state.rotate_left(16)
    };
    for (row, pattern) in PATTERNS.iter().enumerate().filter(|(_, p)| p.wide) {
        let mut found = 0;
        for _ in 0..40 * OF_EACH {
            let mut bits = next();
            // Now and then a part of the instruction is all zeros or all ones, because these are the exceptions.
            let part = 0xF_u32 << (4 * (next() % 5));
            bits = match next() % 4 {
                0 => bits & !part,
                1 => bits | part,
                _ => bits,
            };
            let op = pattern.value | bits & !pattern.mask;
            let condition =
                Some((next() % 14) as u8).filter(|_| is_free(pattern.name) && found % 2 == 1);
            if usize::from(decode::table().row(op)) == row && say(op, condition)? {
                found += 1;
            }
            if found == OF_EACH {
                break;
            }
        }
    }
    Ok(())
}
