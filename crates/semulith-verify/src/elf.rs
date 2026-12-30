//! A minimal ELF loader for the laboratory's freestanding guests — `P1-LAB.8`; both classes since `MCU-FE310.1`.
//!
//! The tracked guests are written by `scripts/riscv_asm.py`'s `write_elf64`: one `PT_LOAD`
//! program header carrying the payload at the entry address, plus a section header table
//! the references' loader strictness requires. This loader validates the ELF header fields
//! that establish it IS that kind of file (the processor and its width, little-endian, executable) and
//! surfaces every `PT_LOAD` segment; placement into a fixture region is the caller's act,
//! with its own knowledge of the platform's memory map.
//!
//! Deliberately strict: a field this loader cannot interpret is refused with its name, not
//! guessed — the guests are the only inputs, and an input only one reader accepts is not a
//! matched experiment (DIFF-ELF-STRICTNESS in `references.sexp`).

/// Why an ELF image was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElfError(pub &'static str);

impl std::fmt::Display for ElfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// One loadable segment: where it goes and which bytes of the image it carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    /// Physical (== virtual for these guests) load address.
    pub paddr: u64,
    /// Offset of the segment's bytes within the image.
    pub offset: usize,
    /// How many bytes the image carries for this segment.
    pub filesz: usize,
    /// How many bytes the segment occupies in memory (the remainder is zero-filled).
    pub memsz: u64,
}

/// A parsed executable: the entry point and its loadable segments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// The entry point address from the ELF header.
    pub entry: u64,
    /// The loadable segments, in file order.
    pub segments: Vec<Segment>,
}

const EM_ARM: u16 = 40;
const EM_AVR: u16 = 83;
const EM_RISCV: u16 = 0xF3;
const ET_EXEC: u16 = 2;
const PT_LOAD: u32 = 1;

/// Where the two classes of the format keep the same fields: the offsets in the file header and in a program header.
struct Layout {
    class: u8,
    not_this_class: ElfError,
    header: usize,
    too_small: ElfError,
    program_headers: usize,
    entry_size: usize,
    program_header: usize,
    not_this_size: ElfError,
    offset: usize,
    paddr: usize,
    filesz: usize,
    memsz: usize,
}

const ELF64: Layout = Layout {
    class: 2,
    not_this_class: ElfError("not a 64-bit (ELFCLASS64) file"),
    header: 64,
    too_small: ElfError("smaller than the 64-byte ELF header"),
    program_headers: 32,
    entry_size: 54,
    program_header: 56,
    not_this_size: ElfError("program-header entry size is not 56 bytes"),
    offset: 8,
    paddr: 24,
    filesz: 32,
    memsz: 40,
};

const ELF32: Layout = Layout {
    class: 1,
    not_this_class: ElfError("not a 32-bit (ELFCLASS32) file"),
    header: 52,
    too_small: ElfError("smaller than the 52-byte ELF header"),
    program_headers: 28,
    entry_size: 42,
    program_header: 32,
    not_this_size: ElfError("program-header entry size is not 32 bytes"),
    offset: 4,
    paddr: 12,
    filesz: 16,
    memsz: 20,
};

impl Layout {
    /// An address or a size at `at`, as wide as the class has them.
    fn word(&self, b: &[u8], at: usize) -> u64 {
        if self.class == 2 {
            read_u64(b, at)
        } else {
            u64::from(read_u32(b, at))
        }
    }
}

fn read_u16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn read_u32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn read_u64(b: &[u8], at: usize) -> u64 {
    let mut v = [0u8; 8];
    v.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(v)
}

/// Parse the image, judging the entry against the profile's instruction-address
/// alignment in BITS (`ialign` — rv64i: 32; rv64gc with C: 16, D-IALIGN-16; profile data,
/// never assumed — P4-SYSTEM.2 slice (d) retired the hard-coded 32, the twin of the
/// assembler's old line-486 assumption). Refuses, naming the field, anything that is not
/// a 64-bit little-endian RISC-V executable with program headers this loader can walk.
pub fn parse(image: &[u8], ialign: u64) -> Result<Image, ElfError> {
    parse_as(&ELF64, image, EM_RISCV, Some(ialign))
}

/// [`parse`] for a 32-bit hart: a 32-bit file, whose addresses all lie below 2^32.
pub fn parse32(image: &[u8], ialign: u64) -> Result<Image, ElfError> {
    parse_as(&ELF32, image, EM_RISCV, Some(ialign))
}

/// The same for a 32-bit Arm processor. The entry is not judged: a board that starts from its memory does not see it.
pub fn parse_arm(image: &[u8]) -> Result<Image, ElfError> {
    parse_as(&ELF32, image, EM_ARM, None)
}

/// The same for an AVR processor. What is not for the program memory has an address from 0x800000 on.
pub fn parse_avr(image: &[u8]) -> Result<Image, ElfError> {
    parse_as(&ELF32, image, EM_AVR, None)
}

/// Without an instruction alignment the entry is not judged.
fn parse_as(
    layout: &Layout,
    image: &[u8],
    machine: u16,
    ialign: Option<u64>,
) -> Result<Image, ElfError> {
    if image.len() < layout.header {
        return Err(layout.too_small.clone());
    }
    if image[0..4] != [0x7f, b'E', b'L', b'F'] {
        return Err(ElfError("bad magic — not an ELF file"));
    }
    if image[4] != layout.class {
        return Err(layout.not_this_class.clone());
    }
    if image[5] != 1 {
        return Err(ElfError("not a little-endian (ELFDATA2LSB) file"));
    }
    if read_u16(image, 16) != ET_EXEC {
        return Err(ElfError("not an executable (ET_EXEC) file"));
    }
    if read_u16(image, 18) != machine {
        return Err(ElfError(match machine {
            EM_ARM => "not an Arm (EM_ARM) file",
            EM_AVR => "not an AVR (EM_AVR) file",
            _ => "not a RISC-V (EM_RISCV) file",
        }));
    }
    let entry = layout.word(image, 24);
    let quantum = match ialign {
        Some(32) => 4,
        Some(16) => 2,
        None => 1,
        _ => return Err(ElfError("an IALIGN this loader does not know how to state")),
    };
    if !entry.is_multiple_of(quantum) {
        return Err(ElfError(if ialign == Some(32) {
            "the entry address is not 4-byte aligned (IALIGN=32)"
        } else {
            "the entry address is not 2-byte aligned (IALIGN=16)"
        }));
    }
    let phoff = layout.word(image, layout.program_headers) as usize;
    let phentsize = read_u16(image, layout.entry_size) as usize;
    let phnum = read_u16(image, layout.entry_size + 2) as usize;
    if phentsize != layout.program_header {
        return Err(layout.not_this_size.clone());
    }
    let table_end = phoff
        .checked_add(
            phnum
                .checked_mul(phentsize)
                .ok_or(ElfError("program-header count overflows"))?,
        )
        .ok_or(ElfError("program-header table extends past the image"))?;
    if table_end > image.len() {
        return Err(ElfError("program-header table extends past the image"));
    }
    let mut segments = Vec::new();
    for i in 0..phnum {
        let at = phoff + i * phentsize;
        if read_u32(image, at) != PT_LOAD {
            continue;
        }
        let offset = layout.word(image, at + layout.offset) as usize;
        let paddr = layout.word(image, at + layout.paddr);
        let filesz = layout.word(image, at + layout.filesz) as usize;
        let memsz = layout.word(image, at + layout.memsz);
        let end = offset
            .checked_add(filesz)
            .ok_or(ElfError("segment extent overflows"))?;
        if end > image.len() {
            return Err(ElfError("a PT_LOAD segment extends past the image"));
        }
        if (filesz as u64) > memsz {
            return Err(ElfError(
                "a PT_LOAD segment carries more file bytes than memory bytes",
            ));
        }
        segments.push(Segment {
            paddr,
            offset,
            filesz,
            memsz,
        });
    }
    if segments.is_empty() {
        return Err(ElfError("no PT_LOAD segment — nothing to place in memory"));
    }
    Ok(Image { entry, segments })
}

#[cfg(test)]
mod tests;
