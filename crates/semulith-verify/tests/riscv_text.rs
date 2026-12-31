//! The assembler for RISC-V text against the project's other one.
//!
//! `scripts/gen_guests.py` puts the test programs of a processor into words, with an assembler of its own in Python, and compares what it
//! has with the upstream tables. The assembler in [`semulith_core::asm`] reads the same texts here. It has no text for the forms of two
//! bytes; they stand as `.half` here, with what the other one made of them.
use semulith_core::hart::Hart;
use semulith_core::{asm, state_e31, state_hazard3};
use std::path::Path;

/// Read the text `name` of a unit with `hart`'s instructions, and compare it with these words. The answer is how many statements were read.
fn same<H: Hart>(hart: &H, unit: &str, name: &str, entry: u64, image: &[u8]) -> usize {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../../profiles/{unit}/guests/{name}.s"));
    let source =
        std::fs::read_to_string(&file).unwrap_or_else(|why| panic!("{}: {why}", file.display()));
    let (mut text, mut at, mut count) = (String::new(), 0, 0);
    for line in source.lines() {
        let mut line = line.split('#').next().unwrap().trim();
        while let Some((label, rest)) = line.split_once(':') {
            text += &format!("{label}: ");
            line = rest.trim();
        }
        let word = line.split_whitespace().next().unwrap_or("");
        let length = match word {
            "" => 0,
            ".half" => 2,
            _ if word.starts_with("c.") || word.starts_with("cm.") => 2,
            _ => 4,
        };
        let last = line.rsplit([' ', ',']).next().unwrap_or("");
        let is_jump = matches!(
            word,
            "jal" | "beq" | "bne" | "blt" | "bge" | "bltu" | "bgeu"
        );
        if length == 2 && word != ".half" {
            text += &format!(
                ".half {:#x}\n",
                u16::from_le_bytes([image[at], image[at + 1]])
            );
        } else if let (true, Ok(distance)) = (is_jump, last.parse::<i64>()) {
            // a number is a distance there, and an address here
            let place = (entry as i64 + at as i64 + distance) as u32;
            text += &format!("{}{place:#x}\n", &line[..line.len() - last.len()]);
            count += 1;
        } else {
            text += &format!("{line}\n");
            count += usize::from(length == 4 && word != ".word");
        }
        at += length;
    }
    // one program has a label with the name of a register
    let words = text.split_inclusive(|c: char| !c.is_ascii_alphanumeric());
    let text: String = words
        .map(|word| {
            if word.starts_with("zero") {
                word.replacen("zero", "nought", 1)
            } else {
                word.into()
            }
        })
        .collect();
    let program = asm::assemble(hart, entry as u32, &text)
        .unwrap_or_else(|why| panic!("{unit}/{name}: {why}"));
    assert_eq!(program.bytes.len(), image.len(), "{unit}/{name}");
    for (at, (mine, theirs)) in program.bytes.chunks(4).zip(image.chunks(4)).enumerate() {
        assert_eq!(
            mine,
            theirs,
            "{unit}/{name} at {:#x}",
            entry + 4 * at as u64
        );
    }
    count
}

#[test]
fn the_programs_of_the_hazard3() {
    let hart = state_hazard3::ArchitecturalState::zeroed_at(0);
    let guests = semulith_verify::guests_hazard3::GUESTS;
    let read = guests.iter().map(|guest| {
        same(
            &hart,
            "hazard3-lab-v0",
            guest.name,
            guest.entry,
            guest.image,
        )
    });
    let read: usize = read.sum();
    assert!(
        guests.len() >= 25 && read > 1_500,
        "{} programs with {read} statements",
        guests.len()
    );
}

#[test]
fn the_programs_of_the_e31() {
    let hart = state_e31::ArchitecturalState::zeroed_at(0);
    let guests = semulith_verify::guests_e31::GUESTS;
    let read = guests
        .iter()
        .map(|guest| same(&hart, "e31-lab-v0", guest.name, guest.entry, guest.image));
    let read: usize = read.sum();
    assert!(
        guests.len() >= 10 && read > 500,
        "{} programs with {read} statements",
        guests.len()
    );
}
