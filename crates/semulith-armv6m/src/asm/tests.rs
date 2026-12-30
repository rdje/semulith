use super::{assemble, text_of};
use crate::decode;

/// The halfwords of a text at address 0.
fn made(text: &str) -> Vec<u16> {
    assemble(0, text)
        .unwrap_or_else(|refused| panic!("{refused}\n{text}"))
        .halfwords()
}

fn refusal(text: &str) -> (usize, String) {
    let refused = assemble(0x100, text).expect_err(text);
    (refused.line, refused.why)
}

/// One line for each form that an operand can have, with its encoding by the diagrams of the manual.
#[test]
fn each_form_of_an_operand() {
    for (text, wanted) in [
        ("lsls r1, r2, #3", 0x00D1),
        ("lsls r1, r2, #0", 0x0011),
        ("lsrs r1, r2, #32", 0x0811),
        ("asrs r1, r2, #1", 0x1051),
        ("asrs r1, r2, #32", 0x1011),
        ("movs r1, r2", 0x0011),
        ("movs r5, #255", 0x25FF),
        ("adds r3, r4, r5", 0x1963),
        ("adds r3, r4, #7", 0x1DE3),
        ("adds r3, #200", 0x33C8),
        ("rsbs r1, r2, #0", 0x4251),
        ("muls r1, r2, r1", 0x4351),
        ("add r9, r3", 0x4499),
        ("add r3, sp, r3", 0x446B),
        ("add sp, r3", 0x449D),
        ("cmp r3, r9", 0x454B),
        ("mov pc, lr", 0x46F7),
        ("mov r8, r1", 0x4688),
        ("MOV R1, LR", 0x4671),
        ("bx lr", 0x4770),
        ("blx r3", 0x4798),
        ("str r1, [r2, r3]", 0x50D1),
        ("ldrsh r1, [r2, r3]", 0x5ED1),
        ("ldr r1, [r2, #124]", 0x6FD1),
        ("ldr r1, [r2]", 0x6811),
        ("strh r1, [r2, #62]", 0x87D1),
        ("strb r1, [r2, #31]", 0x77D1),
        ("ldr r1, [sp, #1020]", 0x99FF),
        ("ldr r1, [pc, #8]", 0x4902),
        ("ldr r1, 12", 0x4902),
        ("str r1, [sp]", 0x9100),
        ("add r1, sp, #4", 0xA901),
        ("add sp, sp, #508", 0xB07F),
        ("sub sp, sp, #8", 0xB082),
        ("push {r0, r4-r7, lr}", 0xB5F1),
        ("push {r1-r2}", 0xB406),
        ("pop {r3, pc}", 0xBD08),
        ("cpsie i", 0xB662),
        ("CPSID i", 0xB672),
        ("bkpt #171", 0xBEAB),
        ("nop", 0xBF00),
        ("wfe", 0xBF20),
        ("stm r2!, {r0-r1, r7}", 0xC283),
        ("ldm r2!, {r0}", 0xCA01),
        ("ldm r2, {r1-r3}", 0xCA0E),
        ("svc #1", 0xDF01),
        ("udf #2", 0xDE02),
    ] {
        assert_eq!(made(text), [wanted], "{text}");
    }
    for (text, wanted) in [
        ("mrs r3, primask", [0xF3EF, 0x8310]),
        ("msr control, r2", [0xF382, 0x8814]),
        ("dsb", [0xF3BF, 0x8F4F]),
        ("dmb sy", [0xF3BF, 0x8F5F]),
        ("isb", [0xF3BF, 0x8F6F]),
        ("udf.w #0x1234", [0xF7F1, 0xA234]),
        ("bl 4", [0xF000, 0xF800]),
        ("bl 0", [0xF7FF, 0xFFFE]),
        ("bl 0x1000002", [0xF3FF, 0xD7FF]),
        ("bl 0x400004", [0xF000, 0xF000]),
        ("bl 0x800004", [0xF000, 0xD800]),
    ] {
        assert_eq!(made(text), wanted, "{text}");
    }
}

/// Branches in both directions, as far as they reach, and one step further.
#[test]
fn how_far_a_branch_reaches() {
    for (text, wanted) in [
        ("beq 0x102", 0xD07F),
        ("bne 4", 0xD100),
        ("blo 0", 0xD3FE),
        ("bhs 2", 0xD2FF),
        ("b 0x802", 0xE3FF),
        ("b 0", 0xE7FE),
    ] {
        assert_eq!(made(text), [wanted], "{text}");
    }
    let conditions = "eq ne cs cc mi pl vs vc hi ls ge lt gt le";
    for (number, name) in (0_u16..).zip(conditions.split(' ')) {
        assert_eq!(
            made(&format!("b{name} 0")),
            [0xD0FE | number << 8],
            "{name}"
        );
    }
    let at = |base, text| assemble(base, text).map(|p| p.halfwords());
    assert_eq!(at(0x1000, "beq 0xF04"), Ok(vec![0xD080]));
    assert_eq!(at(0x1000, "b 0x804"), Ok(vec![0xE400]));
    assert_eq!(at(0x0200_0000, "bl 0x1000004"), Ok(vec![0xF400, 0xD000]));
    for text in [
        "beq 0x1104",
        "beq 0xF02",
        "b 0x1804",
        "b 0x802",
        "b 0x1001",
        "bl 0x1001004",
        "bl 0x3",
    ] {
        let refused = at(0x1000, text).expect_err(text);
        assert!(refused.why.ends_with("is out of reach"), "{refused}");
    }
}

#[test]
fn labels_values_and_the_pool() {
    let program = assemble(
        0x2000_0100,
        "
        .equ  STEP, 1<<4 + 2      @ a name
start:  ldr   r0, =0x12345678     // from the pool
        ldr   r1, =start+1 ; ldr r2, =0x12345678
        adr   r3, text
        ldr   r4, text
        b     start
        .ltorg
        .balign 8, 0
text:   .asciz \"a;b@c\\n\"
        .byte 'x', ';', -1, STEP, '-'-1
        .hword 0xFFFE, -2
        .balign 4
        .word text, last - start, 'a'+1
        ldr   r5, =text
last:   nop
        .org  0x40
        .space 2
",
    );
    let program = program.expect("a program");
    assert_eq!(program.base, 0x2000_0100);
    assert_eq!(program.value("start"), Some(0x2000_0100));
    assert_eq!(program.value("text"), Some(0x2000_0118));
    assert_eq!(program.value("STEP"), Some(18));
    assert_eq!(program.value("nothing"), None);
    let mut wanted = Vec::new();
    for half in [0x4802_u16, 0x4903, 0x4A01, 0xA304, 0x4C03, 0xE7F9] {
        wanted.extend(half.to_le_bytes());
    }
    for word in [0x1234_5678_u32, 0x2000_0101, 0] {
        wanted.extend(word.to_le_bytes());
    }
    wanted.extend(b"a;b@c\n\0x;\xFF\x12\x2C\0\0\0\0");
    wanted.truncate(0x18 + 12);
    wanted.extend([0xFE, 0xFF, 0xFE, 0xFF]);
    for word in [0x2000_0118_u32, 0x36, 0x62] {
        wanted.extend(word.to_le_bytes());
    }
    wanted.extend([0x03, 0x4D, 0x00, 0xBF]);
    wanted.extend([0; 8 + 2 + 2]);
    wanted.extend(0x2000_0118_u32.to_le_bytes());
    assert_eq!(program.bytes, wanted, "{:x?}", program.bytes);
    assert_eq!(program.halfwords()[..2], [0x4802, 0x4903]);
}

/// Each pool has the values that were asked for since the last one, and a program can end within a halfword.
#[test]
fn a_value_in_two_pools() {
    let program = made("ldr r0, =5; b 8; .ltorg; ldr r1, =5; ldr r2, =6; ldr r3, =5; .byte 1");
    let wanted = [0x4800, 0xE001, 5, 0, 0x4901, 0x4A02, 0x4B00, 1, 5, 0, 6, 0];
    assert_eq!(program, wanted);
    assert_eq!(made(".byte 1"), [1]);
}

#[test]
fn what_is_refused_and_where() {
    for (text, line, why) in [
        ("nop\nmove r0, r1", 2, "no instruction `move`"),
        ("bxx r0", 1, "no instruction `bxx`"),
        ("bnv 0x100", 1, "no instruction `bnv`"),
        ("movs r0", 1, "`movs` does not take `r0`"),
        ("movs r8, #1", 1, "`movs` does not take `r8,#1`"),
        ("mov r16, r1", 1, "`mov` does not take `r16,r1`"),
        (
            "movs r0, #256",
            1,
            "256 is not one of the multiples of 1 up to 255",
        ),
        (
            "adds r0, r1, #8",
            1,
            "8 is not one of the multiples of 1 up to 7",
        ),
        ("muls r0, r1, r2", 1, "`muls` does not take `r0,r1,r2`"),
        ("rsbs r0, r1, #1", 1, "only 0 can stand here"),
        ("lsrs r0, r1, #0", 1, "0 is not between 1 and 32"),
        ("asrs r0, r1, #33", 1, "33 is not between 1 and 32"),
        (
            "lsls r0, r1, #32",
            1,
            "32 is not one of the multiples of 1 up to 31",
        ),
        (
            "ldr r0, [r1, #6]",
            1,
            "6 is not one of the multiples of 4 up to 124",
        ),
        (
            "ldr r0, [r1, #-4]",
            1,
            "-4 is not one of the multiples of 4 up to 124",
        ),
        ("ldr r0, r1, #4", 1, "`ldr` does not take `r0,r1,#4`"),
        ("ldr r0, r1, #4]", 1, "`ldr` does not take `r0,r1,#4]`"),
        ("ldr r0, [r1, #4", 1, "`ldr` does not take `r0,[r1,#4`"),
        (
            "udf.w #0x10000",
            1,
            "65536 is not one of the multiples of 1 up to 65535",
        ),
        (
            "ldr r0, 0x100",
            1,
            "0x100 is no word up to 1020 bytes behind",
        ),
        (
            "ldr r0, 0x504",
            1,
            "0x504 is no word up to 1020 bytes behind",
        ),
        (
            "ldr r0, 0x106",
            1,
            "0x106 is no word up to 1020 bytes behind",
        ),
        ("push {r0, r8}", 1, "`r8` cannot be in this list"),
        ("push {r3-r1}", 1, "`r3-r1` cannot be in this list"),
        ("push {pc}", 1, "`pc` cannot be in this list"),
        ("pop {lr}", 1, "`lr` cannot be in this list"),
        (
            "ldm r1!, {r1}",
            1,
            "`!` stands where the base is not loaded, and only there",
        ),
        (
            "ldm r1, {r2}",
            1,
            "`!` stands where the base is not loaded, and only there",
        ),
        (
            "stm r1, {r2}",
            1,
            "`!` stands where the base is not loaded, and only there",
        ),
        ("mrs r0, basepri", 1, "no special register `basepri`"),
        ("cpsie f", 1, "`cpsie` does not take `f`"),
        ("a: nop\n\na: nop", 3, "`a` is there twice"),
        (".equ r1, 4", 1, "`r1` is no name"),
        (".equ 1a, 4", 1, "`1a` is no name"),
        (".equ a", 1, "`.equ name, value`"),
        ("bl nowhere", 1, "`nowhere` is no value"),
        (".word 1+", 1, "`` is no value"),
        (".word 'ab'", 1, "`'ab'` is no value"),
        (".byte 256", 1, "0x100 has more than 8 bits"),
        (".byte -129", 1, "0xffffff7f has more than 8 bits"),
        (".long 1", 1, "no directive `.long`"),
        (".balign 3", 1, "`.balign 3` is not possible here"),
        (".balign 4, 1", 1, "`4,1` is no value"),
        ("nop\n.org 1", 2, "`.org 1` is not possible here"),
        (".ascii abc", 1, "a text stands between two quotation marks"),
        (".ascii \"\\q\"", 1, "no such character after `\\`"),
    ] {
        assert_eq!(refusal(text), (line, why.into()), "{text}");
    }
    let shown = assemble(0, "move").expect_err("refused").to_string();
    assert_eq!(shown, "line 1: no instruction `move`");
}

/// Every instruction with 16 bits becomes a text, and the text becomes the same instruction.
#[test]
fn every_halfword_comes_back() {
    let mut without = 0;
    let mut other = Vec::new();
    for half in 0..=0xFFFF_u16 {
        let op = u32::from(half);
        if decode::is_wide(op) {
            continue;
        }
        let Some(text) = text_of(op, 0x1000) else {
            without += 1;
            continue;
        };
        let back = assemble(0x1000, &text).unwrap_or_else(|why| panic!("{half:#x} {text}: {why}"));
        assert_eq!(back.bytes.len(), 2, "{text}");
        if back.halfwords() != [half] {
            other.push((half, text));
        }
    }
    // Without a text: no instruction, a list without a register, or a bit that should be another one.
    let undefined = (0..=0xFFFF_u32).filter(|op| decode::table()[*op as usize] == decode::NONE);
    let empty = 2 + 2 * 8;
    let should = 7 * 16 * 2 + 15 * 2;
    assert_eq!(without, undefined.count() + empty + should);
    // The manual calls these unpredictable, or there is a shorter way to the same: a comparison or an addition of two low
    // registers in the form for high ones, and SP as the second operand.
    for (half, text) in other {
        let is_low_pair = half & 0xFFC0 == 0x4500;
        let is_sp_twice = matches!(half, 0x446D | 0x44ED);
        assert!(is_low_pair || is_sp_twice, "{half:#x} {text}");
    }
}

/// The same for those with 32 bits: all special registers, barriers and numbers, and branches all over their reach.
#[test]
fn the_long_ones_come_back() {
    let comes_back = |op: u32, at: u32| {
        let text = text_of(op, at).unwrap_or_else(|| panic!("{op:#x}"));
        let back = assemble(at, &text).unwrap_or_else(|why| panic!("{op:#x} {text}: {why}"));
        assert_eq!(back.halfwords(), [(op >> 16) as u16, op as u16], "{text}");
    };
    for number in [0, 1, 2, 3, 5, 6, 7, 8, 9, 16, 20] {
        for register in 0..13 {
            comes_back(0xF380_8800 | register << 16 | number, 0);
            comes_back(0xF3EF_8000 | register << 8 | number, 0);
        }
    }
    for option in 0..16 {
        for kind in [0xF3BF_8F40, 0xF3BF_8F50, 0xF3BF_8F60] {
            comes_back(kind | option, 0);
        }
    }
    for number in (0..0x1_0000).step_by(7) {
        comes_back(0xF7F0_A000 | number >> 12 << 16 | number & 0xFFF, 0);
    }
    for at in (0..0x0800_0000).step_by(0x1F_35E4) {
        for bits in [
            0xF000_D000_u32,
            0xF400_D000,
            0xF3FF_FFFF,
            0xF7FF_FFFF,
            0xF123_F923,
        ] {
            // Where the address space ends, a branch goes on at its other end.
            comes_back(bits, 0x0200_0000 + at / 4 * 4);
        }
    }
    // Bits that should be others, a register without a name, and what is no instruction.
    for op in [
        0xF390_8800_u32,
        0xF380_8804,
        0xF3EE_8000,
        0xF3BE_8F4F,
        0xF800_0000,
        0xE800_0000,
        // The first half is a short instruction.
        0x0001_0002,
        0x0001_BF00,
        0xBF00_BF00,
    ] {
        assert_eq!(text_of(op, 0), None, "{op:#x}");
    }
}

#[test]
fn where_an_instruction_points() {
    for (op, at, wanted) in [
        (0xD07F, 0x100, "beq 0x202"),
        (0xE400, 0x1000, "b 0x804"),
        (0x4801, 0x102, "ldr r0, 0x108"),
        (0xA001, 0x100, "adr r0, 0x108"),
        (0xF7FF_FFFE, 0x100, "bl 0x100"),
        (0xB5F0, 0, "push {r4, r5, r6, r7, lr}"),
        (0xCA0E, 0, "ldm r2, {r1, r2, r3}"),
        (0x446B, 0, "add r3, sp, r3"),
        (0xB672, 0, "cpsid i"),
        (0x1011, 0, "asrs r1, r2, #32"),
        (0x0811, 0, "lsrs r1, r2, #32"),
        (0x0851, 0, "lsrs r1, r2, #1"),
        (0xBF00, 0, "nop"),
        (0x4251, 0, "rsbs r1, r2, #0"),
        (0xF7F1_A234, 0, "udf.w #4660"),
    ] {
        assert_eq!(text_of(op, at).as_deref(), Some(wanted));
    }
}
