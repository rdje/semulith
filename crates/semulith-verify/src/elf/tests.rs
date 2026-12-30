//! Tests for the bounded ELF parser: every refusal names the field; a synthetic image
//! round-trips through parse into the same entry and payload.

use super::*;

/// Synthetic parser fixture: EHDR + one PHDR + payload + strings + three zero SHDRs.
/// It retains the legacy compact layout; it is not a production-writer or ABI
/// conformance test. This parser reads only the header and segment fields it validates.
fn write_elf64(entry: u64, payload: &[u8]) -> Vec<u8> {
    let shstrtab = b"\0.text\0.shstrtab\0";
    let phoff = ELF64.header;
    let text_off = phoff + ELF64.program_header;
    let shstr_off = text_off + payload.len();
    let shoff = shstr_off + shstrtab.len();
    let mut out = Vec::new();
    out.extend_from_slice(&0x7fu64.to_le_bytes()[..1]);
    out.extend_from_slice(b"ELF");
    out.push(2); // ELFCLASS64
    out.push(1); // ELFDATA2LSB
    out.push(1); // EV_CURRENT
    out.push(0); // ABI SysV
    out.push(0);
    out.extend_from_slice(&[0u8; 7]);
    out.extend_from_slice(&ET_EXEC.to_le_bytes());
    out.extend_from_slice(&EM_RISCV.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&entry.to_le_bytes());
    out.extend_from_slice(&(phoff as u64).to_le_bytes());
    out.extend_from_slice(&(shoff as u64).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(ELF64.header as u16).to_le_bytes());
    out.extend_from_slice(&(ELF64.program_header as u16).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&64u16.to_le_bytes());
    out.extend_from_slice(&3u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    // PT_LOAD, R|W|X, offset, vaddr = paddr = entry, filesz = memsz = payload, align 0x1000.
    out.extend_from_slice(&PT_LOAD.to_le_bytes());
    out.extend_from_slice(&7u32.to_le_bytes());
    out.extend_from_slice(&(text_off as u64).to_le_bytes());
    out.extend_from_slice(&entry.to_le_bytes());
    out.extend_from_slice(&entry.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(&0x1000u64.to_le_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(shstrtab);
    out.extend_from_slice(&[0u8; 3 * 64]);
    out
}

#[test]
fn a_synthetic_image_round_trips_through_parse() {
    let entry = 0x8000_0000u64;
    let payload: [u8; 8] = [0x93, 0x00, 0x50, 0x00, 0x13, 0x81, 0xf0, 0xff];
    let image = write_elf64(entry, &payload);
    let parsed = parse(&image, 32).unwrap();
    assert_eq!(parsed.entry, entry);
    assert_eq!(parsed.segments.len(), 1);
    let seg = parsed.segments[0];
    assert_eq!(seg.paddr, entry);
    assert_eq!(seg.filesz, payload.len());
    assert_eq!(seg.memsz, payload.len() as u64);
    assert_eq!(image[seg.offset..seg.offset + seg.filesz], payload);
}

#[test]
fn refusals_name_the_field() {
    let entry = 0x8000_0000u64;
    let good = write_elf64(entry, &[0u8; 4]);

    let mut bad = good.clone();
    bad[0] = 0x7e;
    assert_eq!(
        parse(&bad, 32).unwrap_err(),
        ElfError("bad magic — not an ELF file")
    );

    let mut bad = good.clone();
    bad[4] = 1;
    assert_eq!(
        parse(&bad, 32).unwrap_err(),
        ElfError("not a 64-bit (ELFCLASS64) file")
    );

    let mut bad = good.clone();
    bad[5] = 2;
    assert_eq!(
        parse(&bad, 32).unwrap_err(),
        ElfError("not a little-endian (ELFDATA2LSB) file")
    );

    let mut bad = good.clone();
    bad[16] = 3; // ET_DYN
    assert_eq!(
        parse(&bad, 32).unwrap_err(),
        ElfError("not an executable (ET_EXEC) file")
    );

    let mut bad = good.clone();
    bad[18] = 0x28; // EM_AARCH64
    assert_eq!(
        parse(&bad, 32).unwrap_err(),
        ElfError("not a RISC-V (EM_RISCV) file")
    );

    let mut bad = good.clone();
    bad[24] = 0x02; // entry 0x...02, misaligned
    assert_eq!(
        parse(&bad, 32).unwrap_err(),
        ElfError("the entry address is not 4-byte aligned (IALIGN=32)")
    );

    assert_eq!(
        parse(&good[..32], 32).unwrap_err(),
        ElfError("smaller than the 64-byte ELF header")
    );

    let mut bad = good.clone();
    let phnum_at = 56;
    bad[phnum_at] = 0xff; // 255 program headers: table runs past the image
    assert_eq!(
        parse(&bad, 32).unwrap_err(),
        ElfError("program-header table extends past the image")
    );

    let mut bad = good;
    // filesz (phdr+32) larger than the image allows.
    let filesz_at = ELF64.header + 32;
    bad[filesz_at] = 0xff;
    assert_eq!(
        parse(&bad, 32).unwrap_err(),
        ElfError("a PT_LOAD segment extends past the image")
    );
}

/// The same file for a 32-bit hart, by hand from the format's 32-bit layout: a header of 52 bytes, one program header of 32.
fn write_elf32(entry: u32, payload: &[u8], memsz: u32) -> Vec<u8> {
    let mut out = b"\x7fELF\x01\x01\x01".to_vec();
    out.resize(16, 0);
    out.extend_from_slice(&ET_EXEC.to_le_bytes());
    out.extend_from_slice(&EM_RISCV.to_le_bytes());
    for word in [1, entry, 52, 0, 0] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    for half in [52u16, 32, 1, 40, 0, 0] {
        out.extend_from_slice(&half.to_le_bytes());
    }
    // type, offset, vaddr, paddr, filesz, memsz, flags, align
    let size = payload.len() as u32;
    for word in [PT_LOAD, 84, 0x1234_5678, entry, size, memsz, 7, 4] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    assert_eq!(out.len(), 84);
    out.extend_from_slice(payload);
    out
}

#[test]
fn a_32_bit_file_is_read_by_its_own_layout() {
    let payload = [0x13, 0, 0, 0, 0x6F, 0];
    let image = write_elf32(0x8000_0002, &payload, 0x9000_0000);
    let parsed = parse32(&image, 16).unwrap();
    assert_eq!(parsed.entry, 0x8000_0002);
    let expected = Segment {
        paddr: 0x8000_0002,
        offset: 84,
        filesz: 6,
        memsz: 0x9000_0000,
    };
    assert_eq!(parsed.segments, [expected]);
    assert_eq!(image[84..90], payload);
}

#[test]
fn each_class_is_refused_where_the_other_is_wanted() {
    let narrow = write_elf32(0x8000_0000, &[0; 60], 60);
    let wide = write_elf64(0x8000_0000, &[0; 4]);
    let why = |result: Result<Image, ElfError>| result.unwrap_err().0;
    assert_eq!(why(parse(&narrow, 16)), "not a 64-bit (ELFCLASS64) file");
    assert_eq!(why(parse32(&wide, 16)), "not a 32-bit (ELFCLASS32) file");
    assert_eq!(
        why(parse32(&narrow[..51], 16)),
        "smaller than the 52-byte ELF header"
    );
    let mut sized = narrow.clone();
    sized[42] = 56;
    assert_eq!(
        why(parse32(&sized, 16)),
        "program-header entry size is not 32 bytes"
    );
    let cut = &narrow[..narrow.len() - 1];
    assert_eq!(
        why(parse32(cut, 16)),
        "a PT_LOAD segment extends past the image"
    );
}

/// A file for an Arm processor is one for no other, and its entry may have the bit that says Thumb.
#[test]
fn a_file_for_an_arm_processor() {
    let mut image = write_elf32(0x1000_0100, &[0, 0xBF], 2);
    assert_eq!(
        parse_arm(&image).unwrap_err(),
        ElfError("not an Arm (EM_ARM) file")
    );
    image[18..20].copy_from_slice(&EM_ARM.to_le_bytes());
    image[24] |= 1;
    let parsed = parse_arm(&image).unwrap();
    assert_eq!(parsed.entry & 1, 1);
    assert_eq!(parsed.segments.len(), 1);
    assert_eq!(
        parse32(&image, 16).unwrap_err(),
        ElfError("not a RISC-V (EM_RISCV) file")
    );
}

/// A file for an AVR processor is one for no other, and what is not for the program memory keeps its high address.
#[test]
fn a_file_for_an_avr_processor() {
    let mut image = write_elf32(0x81_0000, &[1, 2], 2);
    let why = |image: &[u8]| parse_avr(image).unwrap_err();
    assert_eq!(why(&image), ElfError("not an AVR (EM_AVR) file"));
    image[18..20].copy_from_slice(&EM_ARM.to_le_bytes());
    assert_eq!(why(&image), ElfError("not an AVR (EM_AVR) file"));
    image[18..20].copy_from_slice(&83_u16.to_le_bytes());
    let parsed = parse_avr(&image).unwrap();
    assert_eq!(
        (parsed.segments.len(), parsed.segments[0].paddr),
        (1, 0x81_0000)
    );
    let why = parse_arm(&image).unwrap_err();
    assert_eq!(why, ElfError("not an Arm (EM_ARM) file"));
}
