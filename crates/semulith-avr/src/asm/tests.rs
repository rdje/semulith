use super::{assemble, text_of};
use crate::decode;

/// The words of a text at address 0.
fn made(text: &str) -> Vec<u16> {
    assemble(0, text)
        .unwrap_or_else(|refused| panic!("{refused}\n{text}"))
        .halfwords()
}

/// One line for each form that an operand can have, with its encoding by the diagrams of the manual.
#[test]
fn each_form_of_an_operand() {
    for (text, wanted) in [
        ("add r1, r2", 0x0C12),
        ("ADD R17, R18", 0x0F12),
        ("mul r31, r0", 0x9DF0),
        ("com r1", 0x9410),
        ("neg r1", 0x9411),
        ("swap r1", 0x9412),
        ("inc r1", 0x9413),
        ("asr r1", 0x9415),
        ("lsr r1", 0x9416),
        ("ror r1", 0x9417),
        ("dec r1", 0x941A),
        ("ldi r16, 0xFF", 0xEF0F),
        ("ldi r31, -1", 0xEFFF),
        ("ldi zh, -128", 0xE8F0),
        ("cpi r31, 'a'", 0x36F1),
        ("sbci r16, 2", 0x4002),
        ("subi r16, -5", 0x5F0B),
        ("adiw r24, 63", 0x96CF),
        ("adiw xl, 1", 0x9611),
        ("sbiw r30, 1", 0x9731),
        ("movw r30, r24", 0x01FC),
        ("muls r16, r31", 0x020F),
        ("mulsu r23, r16", 0x0370),
        ("fmul r16, r17", 0x0309),
        ("bld r3, 7", 0xF837),
        ("bst r19, 0", 0xFB30),
        ("sbi 0x1F, 7", 0x9AFF),
        ("cbi 5, 0", 0x9828),
        ("sbic 0, 1", 0x9901),
        ("sbis 3, 2", 0x9B1A),
        ("in r1, 0x3F", 0xB61F),
        ("out 0x25, r20", 0xBD45),
        ("ld r0, X", 0x900C),
        ("ld r31, X+", 0x91FD),
        ("ld r2, -X", 0x902E),
        ("ld r4, Y", 0x8048),
        ("ld r4, y+", 0x9049),
        ("ld r4, - Y", 0x904A),
        ("ld r4, Z", 0x8040),
        ("ld r4, Z+", 0x9041),
        ("ld r4, -Z", 0x9042),
        ("ldd r1, Y+63", 0xAC1F),
        ("ldd r16, z+2+3", 0x8105),
        ("std Y+1, r0", 0x8209),
        ("std Z+32, r31", 0xA3F0),
        ("st X, r1", 0x921C),
        ("st X+, r1", 0x921D),
        ("st -X, r1", 0x921E),
        ("st Y, r1", 0x8218),
        ("st Y+, r1", 0x9219),
        ("st -Y, r1", 0x921A),
        ("st Z, r1", 0x8210),
        ("st Z+, r1", 0x9211),
        ("st -Z, r1", 0x9212),
        ("lpm", 0x95C8),
        ("lpm r0, Z", 0x9004),
        ("lpm r3, Z+", 0x9035),
        ("push r29", 0x93DF),
        ("pop r0", 0x900F),
        ("bset 2", 0x9428),
        ("bclr 3", 0x94B8),
        ("nop", 0x0000),
        ("ret", 0x9508),
        ("icall", 0x9509),
    ] {
        assert_eq!(made(text), [wanted], "{text}");
    }
    for (text, wanted) in [
        ("lds r5, 0x1234", [0x9050, 0x1234]),
        ("sts 0x100, r31", [0x93F0, 0x0100]),
        ("jmp 0x7FFE", [0x940C, 0x3FFF]),
        ("jmp 0x20000", [0x940D, 0x0000]),
        ("call 0x7FFFFE", [0x95FF, 0xFFFF]),
    ] {
        assert_eq!(made(text), wanted, "{text}");
    }
}

/// The other names of the manual, with the encoding of what they mean.
#[test]
fn other_names() {
    for (text, wanted) in [
        ("lsl r5", 0x0C55),
        ("rol r17", 0x1F11),
        ("tst r1", 0x2011),
        ("clr r16", 0x2700),
        ("ser r16", 0xEF0F),
        ("sbr r16, 1", 0x6001),
        ("cbr r17, 0x0F", 0x7F10),
        ("cbr r17, 1+2", 0x7F1C),
        ("sec", 0x9408),
        ("sei", 0x9478),
        ("clt", 0x94E8),
        ("cli", 0x94F8),
        ("mov xl, xh", 0x2FAB),
        ("mov yl, yh", 0x2FCD),
        ("mov zl, zh", 0x2FEF),
        ("ldi r16, pm_hi8(0x1ABCD)", 0xED05),
    ] {
        assert_eq!(made(text), [wanted], "{text}");
    }
    let set = "brcs breq brmi brvs brlt brhs brts brie";
    let clear = "brcc brne brpl brvc brge brhc brtc brid";
    for (names, value) in [(set, 0xF008), (clear, 0xF408)] {
        for (number, name) in (0_u16..).zip(names.split(' ')) {
            assert_eq!(made(&format!("{name} 4")), [value | number], "{name}");
        }
    }
    assert_eq!(made("brlo 4 $ brsh 6"), [0xF008, 0xF408]);
    // There is no register 32, so a program may use the name.
    assert_eq!(made(".equ r32, 5 $ ldi r16, r32"), [0xE005]);
}

/// Branches in both directions, as far as they reach, and one step further.
#[test]
fn how_far_a_branch_reaches() {
    for (text, wanted) in [
        ("rjmp 0", 0xCFFF),
        ("rcall 4", 0xD001),
        ("rjmp 0x1000", 0xC7FF),
        ("breq 0", 0xF3F9),
        ("brne 4", 0xF409),
        ("brbs 6, 0x80", 0xF1FE),
        // The counter of the program has sixteen bits: before the first word is the last one.
        ("rjmp 0x1FFFE", 0xCFFE),
        ("rjmp 0x1F002", 0xC800),
    ] {
        assert_eq!(made(text), [wanted], "{text}");
    }
    let at = |base, text| assemble(base, text).map(|p| p.halfwords());
    assert_eq!(at(0x2000, "rjmp 0x1002"), Ok(vec![0xC800]));
    assert_eq!(at(0x2000, "brcs 0x1F82"), Ok(vec![0xF200]));
    assert_eq!(at(0x1_FFFC, "nop $ rjmp 2"), Ok(vec![0, 0xC001]));
    for (text, why) in [
        ("rjmp 0x1000", "0x1000 is out of reach"),
        ("rjmp 0x3002", "0x3002 is out of reach"),
        ("brcs 0x1F80", "0x1f80 is out of reach"),
        ("brcs 0x2082", "0x2082 is out of reach"),
        ("rjmp 0x22000", "0x22000 is out of reach"),
        ("rjmp 0x2001", "no instruction can begin at 0x2001"),
        ("jmp 0x2001", "no instruction can begin at 0x2001"),
        ("jmp 0x800000", "0x800000 is out of reach"),
        ("lds r0, 0x10000", "65536 is not between 0 and 65535"),
        ("lds r0, -1", "-1 is not between 0 and 65535"),
    ] {
        assert_eq!(at(0x2000, text).expect_err(text).why, why, "{text}");
    }
}

/// A small program with everything that is the language's own.
#[test]
fn a_program_with_a_table() {
    let program = assemble(
        0x100,
        "
        .equ  COUNT, 0x123456
start:  ldi   zl, lo8(table)      ; an address of the program in bytes, for LPM
        ldi   zh, hi8(table) $ ldi r16, hh8(COUNT) ; two in a line
        ldi   r24, pm_lo8(end) $ ldi r25, pm_hi8(end)
        ldi   r17, lo8(-(COUNT))
        rjmp  end
table:  .word pm(end), end, -2
        .hword 0xFFFE
        .long COUNT
        .byte ';', '$'
end:    ret
",
    );
    let program = program.expect("a program");
    assert_eq!(program.value("table"), Some(0x10E));
    assert_eq!(program.value("end"), Some(0x11C));
    // table = 0x10E, end = 0x11C, or 0x8E in words; -0x123456 ends with 0xAA; from behind the RJMP it is seven words to the end.
    let wanted = [
        0xE0EE, 0xE0F1, 0xE102, 0xE88E, 0xE090, 0xEA1A, 0xC007, 0x008E, 0x011C, 0xFFFE, 0xFFFE,
        0x3456, 0x0012, 0x243B, 0x9508,
    ];
    let shown: Vec<_> = program
        .halfwords()
        .iter()
        .map(|w| format!("{w:04x}"))
        .collect();
    assert_eq!(program.halfwords(), wanted, "{shown:?}");
}

#[test]
fn what_is_refused_and_where() {
    for (text, line, why) in [
        ("nop\neijmp", 2, "no instruction `eijmp`"),
        ("add r1", 1, "`add` does not take `r1`"),
        ("add r1, 2", 1, "`add` does not take `r1,2`"),
        ("add r1, r32", 1, "`add` does not take `r1,r32`"),
        ("ldi r15, 1", 1, "`ldi` does not take `r15,1`"),
        ("ldi r16, r17", 1, "`ldi` does not take `r16,r17`"),
        ("ldi r16, 256", 1, "256 is not between -128 and 255"),
        ("ldi r16, -129", 1, "-129 is not between -128 and 255"),
        ("ldi r16, up8(1)", 1, "no function `up8`"),
        ("adiw r25, 1", 1, "`adiw` does not take `r25,1`"),
        ("adiw r24, 64", 1, "64 is not between 0 and 63"),
        ("movw r1, r2", 1, "`movw` does not take `r1,r2`"),
        ("fmul r24, r16", 1, "`fmul` does not take `r24,r16`"),
        ("sbi 32, 0", 1, "32 is not between 0 and 31"),
        ("sbi 0, 8", 1, "8 is not between 0 and 7"),
        ("ld r0, W", 1, "`ld` does not take `r0,W`"),
        ("ld r0, X-", 1, "`ld` does not take `r0,x-`"),
        ("ldd r0, X+1", 1, "`ldd` does not take `r0,x+1`"),
        ("ldd r0, Y+64", 1, "64 is not between 0 and 63"),
        ("ldd r0, Y-1", 1, "`ldd` does not take `r0,y-1`"),
        ("ldd r0, 1", 1, "`ldd` does not take `r0,1`"),
        ("lsl 1", 1, "`lsl` does not take `1`"),
        ("lsl r1, r2", 1, "`lsl` does not take `r1,r2`"),
        ("sbr r16, r17", 1, "`sbr` does not take `r16,r17`"),
        ("sei 1", 1, "`sei` does not take `1`"),
        ("rjmp r1", 1, "`rjmp` does not take `r1`"),
        ("rjmp 0x20000", 1, "0x20000 is out of reach"),
        ("z: nop", 1, "no instruction `z:`"),
        (".equ xl, 1", 1, "`xl` is no name"),
        ("ldr r0, =1", 1, "no instruction `ldr`"),
        (".ltorg", 1, "no directive `.ltorg`"),
    ] {
        let refused = assemble(0, text).expect_err(text);
        assert_eq!((refused.line, refused.why), (line, why.into()), "{text}");
    }
}

/// Every instruction becomes a text, and the text becomes the same instruction.
#[test]
fn every_instruction_comes_back() {
    let table = decode::table();
    let mut without = 0;
    for first in 0..=0xFFFF_u16 {
        let seconds: &[u32] = if decode::is_wide(table, first) {
            &[0, 1, 0x1234, 0x7FFF, 0x8000, 0xFFFF]
        } else {
            &[]
        };
        let long = seconds.iter().map(|second| u32::from(first) << 16 | second);
        let short = seconds.is_empty().then_some(first.into());
        for op in long.chain(short) {
            for at in [0, 0x1000, 0x1_FFFE] {
                let Some(text) = text_of(op, at) else {
                    without += 1;
                    continue;
                };
                let back = assemble(
                    at & !3,
                    &format!("{} {text}", if at % 4 == 0 { "" } else { "nop $" }),
                );
                let back = back.unwrap_or_else(|why| panic!("{op:#x} {text}: {why}"));
                let words: Vec<_> = back.halfwords().split_off(usize::from(at % 4 != 0));
                let back = words.iter().fold(0, |op, word| op << 16 | u32::from(*word));
                assert_eq!(
                    (back, words.len()),
                    (op, 1 + usize::from(!seconds.is_empty())),
                    "{text}"
                );
            }
        }
    }
    // The word 0x0001 is no instruction, so nothing begins with it.
    assert_eq!(text_of(0x1_0000, 0), None);
    let undefined = table.iter().filter(|row| **row == decode::NONE).count();
    assert_eq!(without, 3 * undefined);
}

#[test]
fn how_an_instruction_is_written() {
    for (op, at, wanted) in [
        (0xCFFF, 0x100, "rjmp 0x100"),
        (0xF3F9, 0x100, "breq 0x100"),
        (0xF408, 0, "brcc 0x4"),
        (0xF008, 0, "brcs 0x4"),
        (0x9478, 0, "sei"),
        (0x94B8, 0, "clv"),
        (0x0C55, 0, "add r5, r5"),
        (0xAC1F, 0, "ldd r1, Y+63"),
        (0x8048, 0, "ldd r4, Y+0"),
        (0x904A, 0, "ld r4, -Y"),
        (0x9049, 0, "ld r4, Y+"),
        (0x01FC, 0, "movw r30, r24"),
        (0x9731, 0, "sbiw r30, 0x1"),
        (0xBD45, 0, "out 0x25, r20"),
        (0xF837, 0, "bld r3, 7"),
        (0x9050_1234, 0, "lds r5, 0x1234"),
        (0x940C_3FFF, 0, "jmp 0x7ffe"),
        (0x9508, 0, "ret"),
    ] {
        assert_eq!(text_of(op, at).as_deref(), Some(wanted));
    }
    // No instruction, half of one, and one that has only one word.
    for op in [0xFFFF, 0x9050, 0x0C55_0001] {
        assert_eq!(text_of(op, 0), None, "{op:#x}");
    }
}
