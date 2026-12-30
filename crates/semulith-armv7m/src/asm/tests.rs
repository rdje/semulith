//! Each form of an operand with the encoding that LLVM's assembler gives it, programs, what is refused, and each row there and back.

use super::*;

/// The halfwords of a text at address 0.
fn made(text: &str) -> Vec<u16> {
    let program = assemble(0, text).unwrap_or_else(|refused| panic!("{refused}\n{text}"));
    program.halfwords()
}

/// One instruction, the first half above the second one.
fn joined(halves: &[u16]) -> u32 {
    halves
        .iter()
        .fold(0, |op, half| op << 16 | u32::from(*half))
}

fn refusal(text: &str) -> (usize, String) {
    let refused = assemble(0x100, text).expect_err(text);
    (refused.line, refused.why)
}

#[test]
fn each_form_of_an_operand() {
    let forms = [
        ("adds r1, r2, #7", 0x1DD1),
        ("adds r1, #200", 0x31C8),
        ("adds r1, r1, #200", 0x31C8),
        ("subs r3, r4, r5", 0x1B63),
        ("sub sp, #8", 0xB082),
        ("sub sp, sp, #16", 0xB084),
        ("add r1, sp, #1020", 0xA9FF),
        ("add r8, r9", 0x44C8),
        ("ands r1, r2", 0x4011),
        ("ands r1, r2, r1", 0x4011),
        ("ands r1, r1, r2", 0x4011),
        ("bics r1, r1, r2", 0x4391),
        ("muls r1, r2, r1", 0x4351),
        ("muls r1, r1, r2", 0x4351),
        ("mov r1, r9", 0x4649),
        ("movs r1, r2", 0x0011),
        ("movs r1, #255", 0x21FF),
        ("mvns r1, r2", 0x43D1),
        ("rsbs r1, r2, #0", 0x4251),
        ("cmp r1, #255", 0x29FF),
        ("cmp r9, r1", 0x4589),
        ("cmn r1, r2", 0x42D1),
        ("lsls r1, r2, #3", 0x00D1),
        ("lsrs r1, r2, #32", 0x0811),
        ("asrs r1, r2, #1", 0x1051),
        ("lsls r1, r2", 0x4091),
        ("sxtb r1, r2", 0xB251),
        ("rev r1, r2", 0xBA11),
        ("ldr r1, [r2]", 0x6811),
        ("ldr r1, [r2, #124]", 0x6FD1),
        ("ldr r1, [r2, r3]", 0x58D1),
        ("ldr r1, [sp, #1020]", 0x99FF),
        ("ldrsh r1, [r2, r3]", 0x5ED1),
        ("ldm r1!, {r2, r3}", 0xC90C),
        ("ldm r1, {r1, r2}", 0xC906),
        ("stm r1!, {r2}", 0xC104),
        ("push {r1-r3, lr}", 0xB50E),
        ("nop", 0xBF00),
        ("wfi", 0xBF30),
        ("svc #171", 0xDFAB),
        ("bkpt #1", 0xBE01),
        ("udf #1", 0xDE01),
        ("bx lr", 0x4770),
        ("blx r3", 0x4798),
        ("cpsie i", 0xB662),
        ("cpsid if", 0xB673),
        ("adds r1, r2, #200", 0xF112_01C8),
        ("add r1, r2, #0xf000", 0xF502_4170),
        ("add r1, r2, #0xabc", 0xF602_21BC),
        ("addw r1, r2, #4095", 0xF602_71FF),
        ("add r1, sp, #1024", 0xF50D_6180),
        ("add r1, r2, r3", 0xEB02_0103),
        ("adds.w r1, r2, r3", 0xEB12_0103),
        ("add r1, r2, r3, lsl #4", 0xEB02_1103),
        ("add r1, r2, r3, lsr #32", 0xEB02_0113),
        ("sub r1, r2, r3, asr #32", 0xEBA2_0123),
        ("eor r1, r2, r3, ror #31", 0xEA82_71F3),
        ("orr r1, r2, r3, rrx", 0xEA42_0133),
        ("orn r1, r2, #1", 0xF062_0101),
        ("bics r1, r2, r1", 0xEA32_0101),
        ("mul r1, r2, r3", 0xFB02_F103),
        ("mla r1, r2, r3, r4", 0xFB02_4103),
        ("mov r1, #255", 0xF04F_01FF),
        ("mov r1, #0x00ab00ab", 0xF04F_11AB),
        ("mov r1, #0xab00ab00", 0xF04F_21AB),
        ("mov r1, #0xabababab", 0xF04F_31AB),
        ("mov r1, #0x3fc00", 0xF44F_317F),
        ("mov r1, #0x1234", 0xF241_2134),
        ("movw r1, #0xabcd", 0xF64A_31CD),
        ("movt r1, #0xabcd", 0xF6CA_31CD),
        ("mvn r1, #0", 0xF06F_0100),
        ("rsb r1, r2, #1", 0xF1C2_0101),
        ("cmp r1, #256", 0xF5B1_7F80),
        ("tst r1, r2, lsl #1", 0xEA11_0F42),
        ("teq r1, #3", 0xF091_0F03),
        ("lsl r1, r2, #3", 0xEA4F_01C2),
        ("asr.w r1, r2, #32", 0xEA4F_0122),
        ("ror r1, r2, #1", 0xEA4F_0172),
        ("rrx r1, r2", 0xEA4F_0132),
        ("lsl r1, r2, r3", 0xFA02_F103),
        ("bfi r1, r2, #3, #7", 0xF362_01C9),
        ("bfc r1, #31, #1", 0xF36F_71DF),
        ("ubfx r1, r2, #3, #7", 0xF3C2_01C6),
        ("sbfx r1, r2, #0, #32", 0xF342_011F),
        ("ssat r1, #1, r2", 0xF302_0100),
        ("ssat r1, #32, r2, lsl #31", 0xF302_71DF),
        ("usat r1, #31, r2, asr #1", 0xF3A2_015F),
        ("ssat16 r1, #16, r2", 0xF322_010F),
        ("usat16 r1, #15, r2", 0xF3A2_010F),
        ("pkhbt r1, r2, r3", 0xEAC2_0103),
        ("pkhbt r1, r2, r3, lsl #1", 0xEAC2_0143),
        ("pkhtb r1, r2, r3, asr #32", 0xEAC2_0123),
        ("sxtb r1, r9, ror #8", 0xFA4F_F199),
        ("uxtah r1, r2, r3, ror #24", 0xFA12_F1B3),
        ("smlabt r1, r2, r3, r4", 0xFB12_4113),
        ("smlatb r1, r2, r3, r4", 0xFB12_4123),
        ("smulbt r1, r2, r3", 0xFB12_F113),
        ("smulwt r1, r2, r3", 0xFB32_F113),
        ("smladx r1, r2, r3, r4", 0xFB22_4113),
        ("smmlsr r1, r2, r3, r4", 0xFB62_4113),
        ("smlaltb r1, r2, r3, r4", 0xFBC3_12A4),
        ("umull r1, r2, r3, r4", 0xFBA3_1204),
        ("clz r1, r2", 0xFAB2_F182),
        ("rbit r1, r2", 0xFA92_F1A2),
        ("rev.w r1, r2", 0xFA92_F182),
        ("ldr r1, [r2, #128]", 0xF8D2_1080),
        ("ldr r1, [r2, #-1]", 0xF852_1C01),
        ("ldr r1, [r2, #4]!", 0xF852_1F04),
        ("ldr r1, [r2], #-255", 0xF852_19FF),
        ("ldr r1, [r2, r3, lsl #3]", 0xF852_1033),
        ("ldr r1, [sp], #4", 0xF85D_1B04),
        ("str r1, [sp, #-4]!", 0xF84D_1D04),
        ("ldrsb r1, [r2, #4095]", 0xF992_1FFF),
        ("ldrht r1, [r2, #4]", 0xF832_1E04),
        ("ldrd r1, r2, [r3]", 0xE9D3_1200),
        ("ldrd r1, r2, [r3, #-1020]", 0xE953_12FF),
        ("strd r1, r2, [r3, #8]!", 0xE9E3_1202),
        ("strd r1, r2, [r3], #-8", 0xE863_1202),
        ("ldrex r1, [r2, #1020]", 0xE852_1FFF),
        ("strex r1, r2, [r3]", 0xE843_2100),
        ("strexb r1, r2, [r3]", 0xE8C3_2F41),
        ("ldm r1, {r2, r3}", 0xE891_000C),
        ("ldmdb r1!, {r2, r9}", 0xE931_0204),
        ("stm r1, {r2, r3}", 0xE881_000C),
        ("stmdb sp!, {r1, r9}", 0xE92D_0202),
        ("push {r9}", 0xF84D_9D04),
        ("pop {r1, r9, pc}", 0xE8BD_8202),
        ("pop {r9}", 0xF85D_9B04),
        ("tbb [r1, r2]", 0xE8D1_F002),
        ("tbh [r1, r2, lsl #1]", 0xE8D1_F012),
        ("pld [r1, #4]", 0xF891_F004),
        ("pli [r1, r2, lsl #2]", 0xF911_F022),
        ("nop.w", 0xF3AF_8000),
        ("sev.w", 0xF3AF_8004),
        ("dsb", 0xF3BF_8F4F),
        ("dsb sy", 0xF3BF_8F4F),
        ("dmb ish", 0xF3BF_8F5B),
        ("isb", 0xF3BF_8F6F),
        ("clrex", 0xF3BF_8F2F),
        ("udf.w #0x1234", 0xF7F1_A234),
        ("mrs r1, basepri", 0xF3EF_8111),
        ("msr basepri_max, r1", 0xF381_8812),
        ("msr apsr_g, r1", 0xF381_8400),
        ("msr apsr_nzcvqg, r1", 0xF381_8C00),
        ("msr control, r1", 0xF381_8814),
        ("vmov.f32 s1, #-0.125", 0xEEFC_0A00),
        ("vmov.f32 s1, #31.0", 0xEEF3_0A0F),
        ("vmov.f32 s1, s2", 0xEEF0_0A41),
        ("vmov s1, r2", 0xEE00_2A90),
        ("vmov r2, s31", 0xEE1F_2A90),
        ("vmov s1, s2, r3, r4", 0xEC44_3A30),
        ("vmov r3, r4, s1, s2", 0xEC54_3A30),
        ("vmov d1, r3, r4", 0xEC44_3B11),
        ("vmov.32 d1[1], r3", 0xEE21_3B10),
        ("vmov.32 r3, d1[0]", 0xEE11_3B10),
        ("vadd.f32 s1, s2, s3", 0xEE71_0A21),
        ("vcmpe.f32 s1, s2", 0xEEF4_0AC1),
        ("vcmp.f32 s1, #0.0", 0xEEF5_0A40),
        ("vcvt.s32.f32 s1, s2", 0xEEFD_0AC1),
        ("vcvtr.s32.f32 s1, s2", 0xEEFD_0A41),
        ("vcvt.f32.u32 s1, s2", 0xEEF8_0A41),
        ("vcvt.s16.f32 s1, s1, #0", 0xEEFE_0A48),
        ("vcvt.u16.f32 s1, s1, #1", 0xEEFF_0A67),
        ("vcvt.f32.s32 s1, s1, #32", 0xEEFA_0AC0),
        ("vcvtb.f32.f16 s1, s2", 0xEEF2_0A41),
        ("vcvtt.f16.f32 s1, s2", 0xEEF3_0AC1),
        ("vldr s1, [r2]", 0xEDD2_0A00),
        ("vldr d1, [r2, #-1020]", 0xED12_1BFF),
        ("vstr s1, [r2, #1020]", 0xEDC2_0AFF),
        ("vldmia r1!, {s1-s4}", 0xECF1_0A04),
        ("vldm r1, {d1, d2}", 0xEC91_1B04),
        ("vstmdb r1!, {s5}", 0xED61_2A01),
        ("vpush {s16-s31}", 0xED2D_8A10),
        ("vpop {d8-d15}", 0xECBD_8B10),
        ("vmrs r1, fpscr", 0xEEF1_1A10),
        ("vmrs apsr_nzcv, fpscr", 0xEEF1_FA10),
        ("vmsr fpscr, r1", 0xEEE1_1A10),
        ("ldmia sp!, {r1, r9}", 0xE8BD_0202),
        ("LDR.W R1, [R2, #4]", 0xF8D2_1004),
        ("cmphs r1, r2", 0x4291),
        ("add r1, r2, r3, lsl #0", 0xEB02_0103),
        ("sub r13, #8", 0xB082),
        ("bhs 0x80", 0xD23E),
        ("blo 0x80", 0xD33E),
    ];
    for (text, wanted) in forms {
        if text.starts_with("cmphs") {
            assert_eq!(made(&format!("it cs; {text}")), [0xBF28, wanted as u16]);
            continue;
        }
        let made = made(text);
        assert_eq!(
            (joined(&made), made.len()),
            (wanted, if wanted > 0xFFFF { 2 } else { 1 }),
            "{text}"
        );
    }
}

/// Each name of a register or a barrier, and what stands at a border. LLVM's assembler gives these encodings, and `text_of` writes these texts.
#[test]
fn names_and_borders_there_and_back() {
    for (text, op) in [
        ("mrs r1, apsr", 0xF3EF_8100),
        ("mrs r1, iapsr", 0xF3EF_8101),
        ("mrs r1, eapsr", 0xF3EF_8102),
        ("mrs r1, xpsr", 0xF3EF_8103),
        ("mrs r1, ipsr", 0xF3EF_8105),
        ("mrs r1, epsr", 0xF3EF_8106),
        ("mrs r1, iepsr", 0xF3EF_8107),
        ("mrs r1, msp", 0xF3EF_8108),
        ("mrs r1, psp", 0xF3EF_8109),
        ("mrs r1, primask", 0xF3EF_8110),
        ("mrs r1, basepri", 0xF3EF_8111),
        ("mrs r1, basepri_max", 0xF3EF_8112),
        ("mrs r1, faultmask", 0xF3EF_8113),
        ("mrs r1, control", 0xF3EF_8114),
        ("msr apsr_nzcvq, r1", 0xF381_8800),
        ("msr xpsr_nzcvq, r1", 0xF381_8803),
        ("msr xpsr_nzcvqg, r1", 0xF381_8C03),
        ("dmb sy", 0xF3BF_8F5F),
        ("dmb st", 0xF3BF_8F5E),
        ("dmb ish", 0xF3BF_8F5B),
        ("dmb ishst", 0xF3BF_8F5A),
        ("dmb nsh", 0xF3BF_8F57),
        ("dmb nshst", 0xF3BF_8F56),
        ("dmb osh", 0xF3BF_8F53),
        ("dmb oshst", 0xF3BF_8F52),
        ("dmb #1", 0xF3BF_8F51),
        ("isb sy", 0xF3BF_8F6F),
        ("isb #1", 0xF3BF_8F61),
        ("dbg #15", 0xF3AF_80FF),
        ("smlad r1, r2, r3, r4", 0xFB22_4103),
        ("smladx r1, r2, r3, r4", 0xFB22_4113),
        ("smmla r1, r2, r3, r4", 0xFB52_4103),
        ("smmlar r1, r2, r3, r4", 0xFB52_4113),
        ("add.w r1, r2, r3, ror #1", 0xEB02_0173),
        ("vmov.f32 s1, #2.0", 0xEEF0_0A00),
        ("mul r1, r2, r3", 0xFB02_F103),
        ("ldr r1, [r2, #-1]", 0xF852_1C01),
        ("ldrsb r1, [r2, #4095]", 0xF992_1FFF),
        ("bl 0x104", 0xF000_F880),
        ("ubfx r1, r2, #31, #1", 0xF3C2_71C0),
        ("bfc r1, #31, #1", 0xF36F_71DF),
        ("vpush {s5}", 0xED6D_2A01),
        ("ldmdb r1!, {r2, r9}", 0xE931_0204),
        ("clz r1, r2", 0xFAB2_F182),
        ("ldr r8, [r2]", 0xF8D2_8000),
        ("sxtb.w r1, r9, ror #24", 0xFA4F_F1B9),
    ] {
        assert_eq!(joined(&made(text)), op, "{text}");
        assert_eq!(text_of(op, 0, None).as_deref(), Some(text));
    }
    // Sixteen double registers are there, D0 to D15; this would be D16.
    assert_eq!(text_of(0xEDD2_0B00, 0, None), None);
    // The two fields for the operand of a CLZ hold the same register, or it is no CLZ.
    assert_eq!(text_of(0xFAB3_F182, 0, None), None);
    // A YIELD is among the encodings of IT, and begins no block.
    assert_eq!(Block::default().after(0xBF10), Block::default());
    // A name that no register has can be that of a place.
    assert_eq!(made("r16: nop; s32: nop; d16: nop"), [0xBF00; 3]);
    // With 0, this would be a MOV. The first pass does not know the number, so it does not judge.
    assert_eq!(joined(&made("lsl r8, r2, #behind\nbehind:")), 0xEA4F_1802);
}

/// `.w` asks for the long form and `.n` for the short one.
#[test]
fn the_length_can_be_asked_for() {
    for (text, wanted) in [
        ("adds r1, r2, r3", 0x18D1),
        ("adds.n r1, r2, r3", 0x18D1),
        ("adds.w r1, r2, r3", 0xEB12_0103),
        ("b 0x100", 0xE07E),
        ("b.w 0x100", 0xF000_B87E),
        ("beq 0x100", 0xD07E),
        ("beq.w 0x100", 0xF000_807E),
        ("movs r1, #255", 0x21FF),
        ("movs.w r1, #255", 0xF05F_01FF),
    ] {
        assert_eq!(joined(&made(text)), wanted, "{text}");
    }
    assert_eq!(
        refusal("add.n r1, r2, #256").1,
        "`add` does not take `r1,r2,#256`"
    );
}

/// Behind an IT, each instruction has its condition, and the short ones leave the flags alone.
#[test]
fn a_block_gives_its_instructions_their_conditions() {
    let text = "
        itett ne
        addne r1, r2, r3
        moveq r1, #1
        addsne r1, r2, r3
        bne 0x100
        adds r1, r2, r3
        it al
        lslal r1, r2
        ittt lo
        mullo r1, r1, r2
        vaddcc.f32 s1, s2, s3
        addlo.w r1, r2, r3
        itee hi
        nophi
        bkpt #1
        popls {r1, pc}";
    let wanted = [
        0xBF17, 0x18D1, 0x2101, 0xEB12, 0x0103, 0xE079, 0x18D1, 0xBFE8, 0x4091, 0xBF3E, 0x4351,
        0xEE71, 0x0A21, 0xEB02, 0x0103, 0xBF8E, 0xBF00, 0xBE01, 0xBD02,
    ];
    assert_eq!(made(text), wanted, "{:x?}", made(text));
    // Each condition and each mask, with the block that follows from it: so many instructions, and whether each has the condition.
    for (first, name) in (0..).zip(CONDITIONS) {
        for mask in 1..16_u8 {
            let op = 0xBF00 | u32::from(first) << 4 | u32::from(mask);
            let count = 4 - mask.trailing_zeros();
            let mut block = Block::default().after(op);
            for n in 0..count {
                let is_same = n == 0 || (mask >> (4 - n) ^ first) & 1 == 0;
                let condition = if is_same { first } else { first ^ 1 };
                assert_eq!(block.condition(), Some(condition), "{name} {mask:#x} {n}");
                block = block.after(0xBF00);
            }
            assert_eq!(block, Block::default());
            let text = text_of(op, 0, None);
            assert_eq!(text.is_none(), first == 14 && mask.count_ones() > 1);
            if let Some(text) = text {
                let all: String = (0..count)
                    .map(|n| {
                        if n == 0 || (mask >> (4 - n) ^ first) & 1 == 0 {
                            first
                        } else {
                            first ^ 1
                        }
                    })
                    .map(|c| format!("; nop{}", CONDITIONS[usize::from(c)]))
                    .collect();
                assert_eq!(made(&format!("{text}{all}"))[0], op as u16, "{text}");
            }
        }
    }
}

/// Branches in both directions, as far as they reach, and one step further.
#[test]
fn how_far_a_branch_reaches() {
    let at = |base, text: &str| assemble(base, text).map(|p| joined(&p.halfwords()));
    for (base, text, wanted) in [
        (0x1000, "beq 0xF04", 0xD080),
        (0x1000, "beq 0x1102", 0xD07F),
        (0x1000, "beq 0x1104", 0xF000_8080),
        (0x1000, "beq 0xF02", 0xF43F_AF7F),
        (0x10_0000, "beq 0x4", 0xF400_8000),
        (0, "beq 0x100002", 0xF03F_AFFF),
        (0x1000, "b 0x804", 0xE400),
        (0x1000, "b 0x1802", 0xE3FF),
        (0x1000, "b 0x1804", 0xF000_BC00),
        (0x1000, "b 0x802", 0xF7FF_BBFF),
        (0x0100_0000, "b.w 4", 0xF400_9000),
        (0, "b.w 0x1000002", 0xF3FF_97FF),
        (0x0100_0000, "bl 4", 0xF400_D000),
        (0, "bl 0x400004", 0xF000_F000),
        (0, "bl 0x800004", 0xF000_D800),
        (0x1000, "cbz r1, 0x1004", 0xB101),
        (0x1000, "cbnz r7, 0x1082", 0xBBFF),
    ] {
        assert_eq!(at(base, text), Ok(wanted), "{base:#x} {text}");
    }
    for (base, text) in [
        (0x10_0002, "beq 0x4"),
        (0, "beq 0x100004"),
        (0x0100_0004, "b 4"),
        (0, "b 0x1000004"),
        (0, "bl 0x1000004"),
        (0x1000, "bl 0x1001"),
        (0x1000, "cbz r1, 0x1002"),
        (0x1000, "cbz r1, 0x1084"),
        (0x1000, "b.n 0x1804"),
    ] {
        let why = at(base, text).expect_err(text).why;
        assert!(why.ends_with("is out of reach"), "{text}: {why}");
    }
}

/// What stands near the program: the distance counts from the address of the instruction, rounded down to a multiple of 4, plus 4.
#[test]
fn what_stands_near_the_program() {
    let at = |base, text: &str| assemble(base, text).map(|p| joined(&p.halfwords()));
    for (base, text, wanted) in [
        (0x1000, "ldr r1, 0x1400", 0x49FF),
        (0x1000, "ldr r1, 0x1404", 0xF8DF_1400),
        (0x1000, "ldr r9, 0x1004", 0xF8DF_9000),
        (0x1000, "ldr r1, 0x1000", 0xF85F_1004),
        (0x1000, "ldr r1, 0x2003", 0xF8DF_1FFF),
        (0x1000, "ldr r1, 5", 0xF85F_1FFF),
        (0x1000, "ldrb r1, [pc, #-3]", 0xF81F_1003),
        (0x1000, "ldrd r1, r2, 0x1008", 0xE9DF_1201),
        (0x1000, "adr r1, 0x1400", 0xA1FF),
        (0x1000, "adr r1, 0x1006", 0xF20F_0102),
        (0x1000, "adr r1, 0x1003", 0xF2AF_0101),
        (0x1000, "vldr s1, 0x1010", 0xEDDF_0A03),
        (0x1000, "vldr d1, 0xFF0", 0xED1F_1B05),
        (0x1000, "pld 0x1010", 0xF89F_F00C),
    ] {
        assert_eq!(at(base, text), Ok(wanted), "{base:#x} {text}");
    }
    // The second instruction stands in the middle of a word.
    assert_eq!(made("nop; ldr r1, 8"), [0xBF00, 0x4901]);
    for text in [
        "ldr r1, 0x2104",
        "ldr r1, 0xFFFFF104",
        "vldr s1, 0x106",
        "ldrd r1, r2, 0x506",
        "adr r1, 0x1200",
    ] {
        let why = at(0x100, text).expect_err(text).why;
        assert!(why.contains("is not within"), "{text}: {why}");
    }
}

#[test]
fn labels_values_and_the_pool() {
    let program = assemble(
        0x2000_0100,
        "
        .equ  STEP, 1<<4 + 2      @ a name
start:  ldr   r0, =0x12345678     // from the pool
        ldr   r9, =start+1 ; ldr r2, =0x12345678
        adds  r3, #STEP
        add   r3, #later
        b     start
        b     last
        .equ  later, 4
        .ltorg
        .hword 1, 2
last:   .word last - start
",
    );
    let program = program.expect("a program");
    assert_eq!(
        (program.base, program.value("last")),
        (0x2000_0100, Some(0x2000_0120))
    );
    let wanted = [
        0x4804, 0xF8DF, 0x9014, 0x4A03, 0x3312, 0xF103, 0x0304, 0xE7F7, 0xE006, 0, 0x5678, 0x1234,
        0x0101, 0x2000, 1, 2, 0x20, 0,
    ];
    let made = program.halfwords();
    assert_eq!(made, wanted, "{made:x?}");
}

#[test]
fn what_is_refused_and_where() {
    for (text, line, why) in [
        ("nop\nmove r0, r1", 2, "no instruction `move`"),
        ("muls.w r0, r1, r0", 1, "`muls` does not take `r0,r1,r0`"),
        ("adds r0", 1, "`adds` does not take `r0`"),
        ("mov r16, r1", 1, "`mov` does not take `r16,r1`"),
        (
            "movs r1, #257",
            1,
            "0x101 is no constant that this instruction can hold",
        ),
        (
            "mov r1, #65537+2",
            1,
            "65539 is not one of the multiples of 1 up to 65535",
        ),
        ("addeq r1, r2", 1, "no instruction `addeq`"),
        (
            "it eq; add r1, r2",
            1,
            "`add` stands in an IT block, where its condition is `eq`",
        ),
        (
            "ite eq; nopeq; nopeq",
            1,
            "`nopeq` stands in an IT block, where its condition is `ne`",
        ),
        (
            "it eq; it eq",
            1,
            "`it` stands in an IT block, where its condition is `eq`",
        ),
        ("ite al", 1, "`al` has no opposite"),
        ("it xx", 1, "no condition `xx`"),
        (
            "it eq; movseq r1, r2, r3",
            1,
            "`movs` does not take `r1,r2,r3`",
        ),
        (
            "lsl r1, r2, #32",
            1,
            "32 is not one of the multiples of 1 up to 31",
        ),
        ("lsr r1, r2, #0", 1, "0 is not between 1 and 32"),
        ("asrs r1, r2, #33", 1, "33 is not between 1 and 32"),
        ("add r1, r2, r3, lsl #32", 1, "no shift `lsl` by 32 here"),
        ("add r1, r2, r3, ror #0", 1, "no shift `ror` by 0 here"),
        ("add r1, r2, r3, asr #33", 1, "no shift `asr` by 33 here"),
        (
            "add r1, r2, r3, asl #1",
            1,
            "`add` does not take `r1,r2,r3,asl#1`",
        ),
        ("pkhbt r1, r2, r3, asr #1", 1, "no shift `asr` by 1 here"),
        ("pkhtb r1, r2, r3", 1, "`pkhtb` does not take `r1,r2,r3`"),
        ("ssat r1, #8, r2, lsr #1", 1, "no shift `lsr` by 1 here"),
        ("ssat r1, #8, r2, asr #32", 1, "no shift `asr` by 32 here"),
        ("sxtb r1, r2, ror #4", 1, "no shift `ror` by 4 here"),
        ("sxtb r1, r2, lsl #8", 1, "no shift `lsl` by 8 here"),
        ("sxtb r1, r2, ror #32", 1, "no shift `ror` by 32 here"),
        ("add r1, r2, r3, lsr #0", 1, "no shift `lsr` by 0 here"),
        ("ssat r1, #33, r2", 1, "33 is not between 1 and 32"),
        ("ssat r1, #0, r2", 1, "0 is not between 1 and 32"),
        ("push.n {r9}", 1, "`r9` cannot be in this list"),
        (
            "adr r1, 0x2000",
            1,
            "`0x2000` is not within 4095 bytes, or not at a multiple of 1",
        ),
        ("ssat16 r1, #0, r2", 1, "0 is not between 1 and 16"),
        (
            "usat r1, #32, r2",
            1,
            "32 is not one of the multiples of 1 up to 31",
        ),
        ("bfi r1, r2, #30, #3", 1, "3 is not between 1 and 2"),
        ("bfc r1, #3, #0", 1, "0 is not between 1 and 29"),
        ("ubfx r1, r2, #30, #3", 1, "3 is not between 1 and 2"),
        (
            "rsbs.n r1, r2, #1",
            1,
            "1 is not 0, the only number that can stand here",
        ),
        (
            "ldr r1, [r2, #4096]",
            1,
            "4096 is not one of the multiples of 1 up to 4095",
        ),
        (
            "ldr r1, [r2, #-256]",
            1,
            "-256 is not one of the multiples of 1 up to 255",
        ),
        (
            "ldr r1, [r2, r3, lsl #4]",
            1,
            "a shift here is by 0 to 3, not 4",
        ),
        ("ldr r1, [r2, #4", 1, "`]` is missing"),
        (
            "ldrd r1, r2, [r3, #6]",
            1,
            "6 is not one of the multiples of 4 up to 1020",
        ),
        (
            "tbh [r1, r2]",
            1,
            "`tbh` has `lsl #1` behind its second register",
        ),
        (
            "tbb [r1, r2, lsl #1]",
            1,
            "`tbb` does not take `[r1,r2,lsl#1]`",
        ),
        ("push {r1, sp}", 1, "`sp` cannot be in this list"),
        ("push {r1, pc}", 1, "`pc` cannot be in this list"),
        ("push {r3-r1}", 1, "`r3-r1` cannot be in this list"),
        ("ldmdb r1, {r2}", 1, "such a list has two registers or more"),
        (
            "ldm.n r1!, {r1}",
            1,
            "`!` stands where the base is not loaded, and only there",
        ),
        (
            "ldm.n r1, {r2}",
            1,
            "`!` stands where the base is not loaded, and only there",
        ),
        (
            "stm.n r1, {r2}",
            1,
            "`!` stands where the base is not loaded, and only there",
        ),
        (
            "vpush {s1, s3}",
            1,
            "these registers do not follow each other",
        ),
        (
            "vmov s1, s3, r1, r2",
            1,
            "`s3` does not follow the register before it",
        ),
        (
            "vmov.f32 s1, #0.1",
            1,
            "0.1 is no constant that this instruction can hold",
        ),
        ("vmov.f32 s1, #x", 1, "`x` is no number"),
        ("vcmp.f32 s1, #1.0", 1, "`vcmp.f32` does not take `s1,#1.0`"),
        ("vcvt.s16.f32 s1, s1, #17", 1, "17 is not between 0 and 16"),
        ("vcvt.s32.f32 s1, s1, #0", 1, "0 is not between 1 and 32"),
        (
            "vcvt.s32.f32 s1, s2, #1",
            1,
            "`vcvt.s32.f32` does not take `s1,s2,#1`",
        ),
        ("vldr d16, [r1]", 1, "`vldr` does not take `d16,[r1]`"),
        ("mrs r0, nothing", 1, "no special register `nothing`"),
        ("mrs r0, apsr_g", 1, "no special register `apsr_g`"),
        ("msr basepri_g, r0", 1, "no special register `basepri_g`"),
        ("cpsie x", 1, "`cpsie` does not take `x`"),
        ("cpsie", 1, "`cpsie` does not take ``"),
        ("dmb all", 1, "`dmb` does not take `all`"),
        (
            "mla r1, r2, r3, pc",
            1,
            "`mla r1,r2,r3,pc` would be another instruction",
        ),
        (
            "ands.w pc, r1, r2",
            1,
            "`ands pc,r1,r2` would be another instruction",
        ),
        ("bl nowhere", 1, "`nowhere` is no value"),
        ("add r1, #nowhere", 1, "`nowhere` is no value"),
        ("r1: nop", 1, "no instruction `r1:`"),
        ("s1: nop", 1, "no instruction `s1:`"),
    ] {
        assert_eq!(refusal(text), (line, why.into()), "{text}");
    }
    // The first pass did not know how far this is, so it took the short form.
    let far = format!("b far\n{}far: nop", ".space 2050\n");
    assert_eq!(refusal(&far), (1, "0x904 is out of reach".into()));
    assert_eq!(
        made(&far.replace("b far", "b.w far"))[..2],
        [0xF000, 0xBC01]
    );
}

/// The instruction that `text` is: alone, or behind the IT for its condition.
fn again(text: &str, at: u32, condition: Option<u8>) -> Result<u32, String> {
    let (it, base) = match condition {
        None => (String::new(), at),
        Some(condition) => (
            format!(".space 2; it {}\n", CONDITIONS[usize::from(condition)]),
            at - 4,
        ),
    };
    let program = assemble(base, &format!("{it}{text}")).map_err(|why| why.to_string())?;
    let halves = program.halfwords();
    Ok(joined(&halves[(at - base) as usize / 2..]))
}

/// Every instruction with 16 bits becomes a text, alone and in an IT block, and the text becomes the same instruction.
#[test]
fn every_halfword_comes_back() {
    let mut without = std::collections::BTreeMap::new();
    for op in (0..=0xFFFF).filter(|op| !decode::is_wide(*op)) {
        let row = PATTERNS
            .get(usize::from(decode::table().row(op)))
            .map_or("none", |p| p.name);
        let condition = Some((op % 14) as u8).filter(|_| !matches!(row, "it" | "b-1" | "cbz"));
        for condition in [None, condition] {
            let Some(text) = text_of(op, 0x1000, condition) else {
                *without.entry(row).or_insert(0) += 1;
                continue;
            };
            let back = again(&text, 0x1000, condition);
            // The manual calls a comparison of two low registers in the form for high ones unpredictable; the text is that of the other form.
            // An addition of them has a second form too, of which the short one is taken in a block.
            let is_low = op & 0xC0 == 0;
            let is_twin = is_low
                && (row == "cmp-register-2" || row == "add-register-2" && condition.is_some());
            assert!(back == Ok(op) || is_twin, "{op:#x} {text}: {back:x?}");
        }
    }
    // No instruction; a bit that should be another one; a list without a register; `al` with an opposite, and the condition behind it; MOVS in a block; CPS for nothing.
    let count = |row| without.get(row).copied().unwrap_or(0);
    assert_eq!(["bx", "blx-register"].map(count), [2 * 7 * 16; 2]);
    assert_eq!(
        ["push-1", "pop-1", "ldm-1", "stm-1"].map(count),
        [2, 2, 16, 16]
    );
    assert_eq!(
        ["it", "mov-register-2", "cps"].map(count),
        [2 * (11 + 15), 64, 2 * (2 * 4 * 4 - 2 * 3)]
    );
    without.retain(|row, _| {
        ![
            "none",
            "bx",
            "blx-register",
            "push-1",
            "pop-1",
            "ldm-1",
            "stm-1",
            "it",
            "mov-register-2",
            "cps",
        ]
        .contains(row)
    });
    assert_eq!(without, std::collections::BTreeMap::new());
}

/// The same for each row with 32 bits, with many values for its fields. Those of all zeros and all ones are the usual exceptions.
#[test]
fn every_long_row_comes_back() {
    let mut state = 1_u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let mut wrong = Vec::new();
    for (row, pattern) in PATTERNS.iter().enumerate().filter(|(_, p)| p.wide) {
        let (mut said, at) = (0, 0x0800_1000);
        for _ in 0..6_000 {
            let mut op = fields(row).fold(0, |op, f| op | f.value << f.low);
            for f in fields(row).filter(|f| !f.name.is_empty()) {
                let bits = match next() % 8 {
                    0 => 0,
                    1 => u32::MAX,
                    _ => next() >> 7,
                };
                op |= (bits & f.mask()) << f.low;
            }
            let is_free = !matches!(pattern.name, "b-3" | "control");
            let condition = Some((next() % 14) as u8).filter(|_| is_free && said % 2 == 1);
            if usize::from(decode::table().row(op)) != row {
                continue;
            }
            let Some(text) = text_of(op, at, condition) else {
                continue;
            };
            said += 1;
            let back = again(&text, at, condition);
            if back != Ok(op) {
                wrong.push(format!("{} {op:#010x} {text}: {back:x?}", pattern.name));
                break;
            }
            if said == 60 {
                break;
            }
        }
        assert_eq!(
            said == 0,
            WITHOUT_TEXT.contains(&pattern.name),
            "{}",
            pattern.name
        );
    }
    assert!(
        wrong.is_empty(),
        "{} rows:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn what_has_no_text() {
    for (op, what) in [
        (0xF7F0_8000, "a number that is no instruction"),
        (0xF36F_01C2, "a field that ends before it begins"),
        (0xF342_7C1F, "a field that ends behind the register"),
        (0xF3EF_8104, "a special register that is none"),
        (0xF381_8C14, "a control register with a mask of two bits"),
        (0xFAB1_F282, "a register that should be there twice"),
        (0xECFD_0B02, "a double register above the fifteenth"),
        (0xEEBA_0A6F, "a number of places below none"),
        (0xE8BD_0002, "a list of one register"),
        (0xEC51_0A3F, "a register behind the last one"),
        (0xF04F_0100 | 0x1000, "a constant that means nothing"),
    ] {
        assert_eq!(text_of(op, 0, None), None, "{what}");
    }
    assert_eq!(text_of(0xBF00, 0, Some(15)), None);
    assert_eq!(text_of(0xBF00, 0, Some(14)), Some("nopal".into()));
}

/// Constants: each of the 4096 fields that means a number gives one, and the number gives back a field that means the same.
#[test]
fn a_constant_is_twelve_bits() {
    for bits in 0..0x1000 {
        let is_none = bits & 0xFF == 0 && matches!(bits >> 8, 1..=3);
        assert_eq!(expanded(bits).is_none(), is_none, "{bits:#x}");
        if let Some(value) = expanded(bits) {
            assert_eq!(constant(value).and_then(expanded), Some(value), "{bits:#x}");
        }
    }
    assert_eq!(
        [0x101, 0x1FE, 0xFF00_FF01, 0x8000_0001].map(constant),
        [None, Some(0xFFF), None, None]
    );
}
