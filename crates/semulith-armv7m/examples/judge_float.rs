//! The floating-point arithmetic of the model beside that of the computer's own Arm processor: `judge_float SEED THOUSANDS`.
//!
//! An Armv8-A processor has the same rules for numbers of single precision, and FPCR has the bits of FPSCR that say how to work. So the same
//! operands have to give the same result and the same flags. Each operation gets so many thousand cases; the first ones that differ are
//! printed, and then a fingerprint of what the computer's processor gave. With seed 0 and 10 thousand cases these are the constants of
//! `src/float/tests.rs`.

#[cfg(target_arch = "aarch64")]
use semulith_armv7m::float;

#[cfg(target_arch = "aarch64")]
#[path = "../src/float/tests/cases.rs"]
mod cases;

#[cfg(target_arch = "aarch64")]
mod arm {
    use std::arch::asm;

    const TO_NEAREST: u32 = !(3 << 22);
    const INVALID: u32 = 1;
    const INEXACT: u32 = 1 << 4;

    /// One or two instructions on S0, S1, S2 and W0, with these bits in FPCR: the result, and the flags of FPSR.
    macro_rules! run {
        ($how:expr, $code:literal, $case:expr) => {{
            let [a, b, c]: [u32; 3] = $case;
            let (result, flags): (u32, u64);
            // SAFETY: the instructions use only the registers that are named here, and FPCR gets its old value back.
            unsafe {
                asm!(
                    "mrs {old}, fpcr",
                    "msr fpcr, {how}",
                    "msr fpsr, xzr",
                    "fmov s0, {a:w}",
                    "fmov s1, {b:w}",
                    "fmov s2, {c:w}",
                    $code,
                    "mrs {flags}, fpsr",
                    "msr fpcr, {old}",
                    "msr fpsr, xzr",
                    old = out(reg) _,
                    how = in(reg) u64::from($how),
                    a = in(reg) a,
                    b = in(reg) b,
                    c = in(reg) c,
                    result = lateout(reg) result,
                    flags = lateout(reg) flags,
                    out("v0") _,
                    out("v1") _,
                    out("v2") _,
                    out("v3") _,
                );
            }
            (result, flags as u32 & 0x9F)
        }};
    }

    /// The instruction that has no other flag than this one if there is no result, but was made of two.
    fn alone((result, flags): (u32, u32)) -> (u32, u32) {
        (
            result,
            if flags & INVALID != 0 {
                flags & !INEXACT
            } else {
                flags
            },
        )
    }

    /// A result of 32 bits as one of 16: this processor has no such instruction.
    fn short((result, flags): (u32, u32), is_unsigned: bool) -> (u32, u32) {
        let (value, least, most) = if is_unsigned {
            (i64::from(result), 0, 0xFFFF)
        } else {
            (i64::from(result as i32), -0x8000, 0x7FFF)
        };
        if (least..=most).contains(&value) {
            return (result, flags);
        }
        (value.clamp(least, most) as u32, flags & !INEXACT | INVALID)
    }

    /// What this computer's processor gives for operation `which` of the list.
    pub fn answer(which: usize, how: u32, case: [u32; 3]) -> (u32, u32) {
        let near = how & TO_NEAREST;
        let [a, ..] = case;
        let low = |value: u32| [value, 0, 0];
        match which {
            0 => run!(how, "fadd s3, s0, s1\nfmov {result:w}, s3", case),
            1 => run!(how, "fsub s3, s0, s1\nfmov {result:w}, s3", case),
            2 => run!(how, "fmul s3, s0, s1\nfmov {result:w}, s3", case),
            3 => run!(how, "fdiv s3, s0, s1\nfmov {result:w}, s3", case),
            4 => run!(how, "fsqrt s3, s0\nfmov {result:w}, s3", case),
            5 => run!(how, "fmadd s3, s0, s1, s2\nfmov {result:w}, s3", case),
            6 => run!(how, "fcmp s0, s1\nmrs {result:x}, nzcv", case),
            7 => run!(how, "fcmpe s0, s1\nmrs {result:x}, nzcv", case),
            8 => run!(how, "fcvtzs {result:w}, s0", case),
            9 => run!(how, "fcvtzu {result:w}, s0", case),
            10 => alone(run!(how, "frintx s3, s0\nfcvtzs {result:w}, s3", case)),
            11 => alone(run!(how, "frintx s3, s0\nfcvtzu {result:w}, s3", case)),
            12 => run!(how, "fcvtzs {result:w}, s0, #7", case),
            13 => run!(how, "fcvtzu {result:w}, s0, #32", case),
            14 => short(run!(how, "fcvtzs {result:w}, s0, #9", case), false),
            15 => short(run!(how, "fcvtzu {result:w}, s0, #16", case), true),
            16 => run!(how, "scvtf s3, {a:w}\nfmov {result:w}, s3", case),
            17 => run!(how, "ucvtf s3, {a:w}\nfmov {result:w}, s3", case),
            18 => run!(near, "scvtf s3, {a:w}, #32\nfmov {result:w}, s3", case),
            19 => run!(near, "ucvtf s3, {a:w}, #5\nfmov {result:w}, s3", case),
            20 => run!(
                near,
                "scvtf s3, {a:w}, #3\nfmov {result:w}, s3",
                low(a as i16 as u32)
            ),
            21 => run!(
                near,
                "ucvtf s3, {a:w}, #16\nfmov {result:w}, s3",
                low(a & 0xFFFF)
            ),
            22 => run!(how, "fcvt s3, h0\nfmov {result:w}, s3", case),
            23 => run!(how, "fcvt h3, s0\nfmov {result:w}, s3", case),
            _ => run!(
                how,
                "fmul s3, s0, s1\nfadd s3, s2, s3\nfmov {result:w}, s3",
                case
            ),
        }
    }
}

#[cfg(target_arch = "aarch64")]
fn main() {
    let number = |at| std::env::args().nth(at).and_then(|text| text.parse().ok());
    let (Some(seed), Some(thousands)) = (number(1), number(2)) else {
        eprintln!("usage: judge_float SEED THOUSANDS");
        std::process::exit(2);
    };
    let mut all = 0;
    for (which, (name, ours)) in cases::OPERATIONS.into_iter().enumerate() {
        let (mut differ, mut print, mut seen) = (0, 0, 0);
        for (how, case) in cases::Cases::new(which, seed).take(1000 * thousands as usize) {
            let mut status = how;
            let result = ours(case[0], case[1], case[2], &mut status);
            let theirs = arm::answer(which, how, case);
            print = cases::mix(print, theirs.0, theirs.1);
            seen |= theirs.1;
            if (result, status) != (theirs.0, how | theirs.1) {
                differ += 1;
                if differ <= 3 {
                    println!("{name}: {how:08x} {case:08x?}: ours {result:08x} {status:08x}, theirs {theirs:08x?}");
                }
            }
        }
        println!("{name:>20}: {thousands} thousand cases, {differ} differ, flags {seen:02x}, {print:#018x}");
        all += differ;
    }
    std::process::exit(i32::from(all != 0));
}

#[cfg(not(target_arch = "aarch64"))]
fn main() {
    eprintln!("judge_float: this computer has no Arm processor of 64 bits, so there is no judge");
    std::process::exit(2);
}
