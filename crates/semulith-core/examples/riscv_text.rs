//! For comparisons with another assembler. `riscv_text` prints instructions with their texts at address 0, one line each: `HEX text`: several hundred
//! of each instruction of the Hazard3 with 32 bits, and of each short name. `riscv_text FILE` assembles the file for address 0 and prints its
//! bytes in hexadecimal.
//!
//! The instructions of the Hazard3 alone, `h3.…`, are left out: no other assembler has them.
use semulith_core::definition_rv64gc::InsnDef;
use semulith_core::hart::Hart;
use semulith_core::privilege::PrivilegedHart;
use semulith_core::{asm, state_hazard3::ArchitecturalState};
use std::io::Write;

const OF_EACH: usize = 300;

/// The operands of each short name: a register, a branch's target, a jump's target, a control register, a small number, any number.
const SHORT: &str = "nop; mv r,r; not r,r; neg r,r; zext.b r,r; seqz r,r; snez r,r; sltz r,r; sgtz r,r; sgt r,r,r; beqz r,b; bnez r,b; blez r,b; \
    bgez r,b; bltz r,b; bgtz r,b; bgt r,r,b; ble r,r,b; bgtu r,r,b; bleu r,r,b; j j; jal j; jr r; jalr r; ret; csrr r,c; csrw c,r; csrs c,r; csrc c,r; \
    csrwi c,z; csrsi c,z; csrci c,z; fence; fence.i; li r,v";

/// A sequence that comes to every number.
struct Numbers(u32);

impl Numbers {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0.rotate_left(16)
    }

    /// A number with a sign and so many bits, now and then the least or the greatest.
    fn signed(&mut self, bits: u32) -> i32 {
        let any = self.next();
        let any = match self.next() % 8 {
            0 => 1 << (bits - 1),
            1 => (1 << (bits - 1)) - 1,
            _ => any,
        };
        (any << (32 - bits)) as i32 >> (32 - bits)
    }

    fn register(&mut self) -> String {
        const NAMES: [&str; 12] = [
            "zero", "ra", "sp", "gp", "tp", "t0", "t6", "fp", "s1", "a0", "a7", "s11",
        ];
        let any = self.next();
        if any.is_multiple_of(3) {
            NAMES[(any >> 8) as usize % 12].into()
        } else {
            format!("x{}", any >> 8 & 31)
        }
    }

    fn operand(&mut self, kind: &str, csrs: &[String]) -> String {
        match kind {
            "r" | "rd" | "rs1" | "rs2" => self.register(),
            "b" | "bimm12hi" => format!("{:#x}", self.signed(13) & !1),
            "j" | "jimm20" => format!("{:#x}", self.signed(21) & !1),
            "c" | "csr" => csrs[self.next() as usize % csrs.len()].clone(),
            "imm12" | "imm12hi" => self.signed(12).to_string(),
            "imm20" => format!("{:#x}", self.next() >> 12),
            "pred" | "succ" => {
                let set = self.next() % 15 + 1;
                "iorw"
                    .chars()
                    .enumerate()
                    .filter(|(n, _)| set >> n & 1 == 1)
                    .map(|(_, letter)| letter)
                    .collect()
            }
            "v" => format!("{:#x}", self.next() >> (self.next() % 32)),
            _ => (self.next() % 32).to_string(),
        }
    }

    fn row(&mut self, row: &InsnDef, csrs: &[String]) -> String {
        let name = row.name;
        let mut of = |kind| self.operand(kind, csrs);
        match row.operands {
            _ if name == "fence" => format!("{name} {}, {}", of("pred"), of("succ")),
            _ if name == "fence.i" => name.into(),
            ["imm12hi", ..] => format!("{name} {}, {}({})", of("r"), of("imm12"), of("r")),
            ["bimm12hi", ..] => format!("{name} {}, {}, {}", of("r"), of("r"), of("b")),
            ["rd", "rs1", "csr"] => format!("{name} {}, {}, {}", of("r"), of("csr"), of("r")),
            ["rd", "rs1", "imm12"] if name.starts_with(['l', 'j']) => {
                format!("{name} {}, {}({})", of("r"), of("imm12"), of("r"))
            }
            [first @ .., "aq", "rl"] => {
                let order = ["", ".aq", ".rl", ".aqrl"][self.next() as usize % 4];
                let before: String = first[1..]
                    .iter()
                    .map(|_| format!("{}, ", self.register()))
                    .collect();
                format!("{name}{order} {before}({})", self.register())
            }
            all => {
                let all: Vec<_> = all.iter().map(|kind| of(kind)).collect();
                format!("{name} {}", all.join(", "))
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let hart = ArchitecturalState::zeroed_at(0);
    if let Some(file) = std::env::args().nth(1) {
        for byte in asm::assemble(&hart, 0, &std::fs::read_to_string(file)?)?.bytes {
            write!(out, "{byte:02x}")?;
        }
        writeln!(out)?;
        return Ok(());
    }
    // the names that not only this processor has, and numbers
    let named = hart
        .csr_meta()
        .iter()
        .map(|csr| csr.name)
        .filter(|name| name.starts_with('m') && !name.starts_with("mei") && *name != "msleep");
    let csrs: Vec<String> = named
        .map(String::from)
        .chain((0..64).map(|n| format!("{:#x}", n * 0x41)))
        .collect();
    let mut numbers = Numbers(1);
    let mut say = |text: String| -> Result<(), Box<dyn std::error::Error>> {
        let program = asm::assemble(&hart, 0, &text).map_err(|why| format!("{text}: {why}"))?;
        for half in program.bytes.chunks(2) {
            write!(out, "{:02x}{:02x}", half[1], half[0])?;
        }
        Ok(writeln!(out, " {text}")?)
    };
    for row in ArchitecturalState::insns()
        .iter()
        .filter(|row| row.length == 4 && !row.name.starts_with("h3."))
    {
        for _ in 0..OF_EACH {
            say(numbers.row(row, &csrs))?;
        }
    }
    for form in SHORT.split("; ") {
        let (name, operands) = form.split_once(' ').unwrap_or((form, ""));
        for _ in 0..OF_EACH {
            let all: Vec<_> = operands
                .split(',')
                .filter(|kind| !kind.is_empty())
                .map(|kind| numbers.operand(kind, &csrs))
                .collect();
            say(format!("{name} {}", all.join(", ")).trim_end().into())?;
        }
    }
    Ok(())
}
