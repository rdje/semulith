//! With a language that has two instructions: `set R, V` has the number of a register and a byte, and `load R, =V` the distance of a pool's word.
use super::{assemble, numbered, outside, pieces, Language, Line, Outcome};

#[derive(Debug)]
struct Small;

impl Language for Small {
    const COMMENTS: &'static [&'static str] = &["#", "//"];
    const SEPARATOR: char = '|';
    const VALUES: &'static [(&'static str, usize)] = &[("two", 2), ("four", 4)];
    const HAS_POOLS: bool = true;

    fn is_register(&self, name: &str) -> bool {
        numbered(name, 'r', 10).is_some()
    }

    fn length(&self, word: &str, _operands: &str) -> Outcome<usize> {
        let lengths = [("set", 2), ("load", 2), ("long", 6)];
        let found = lengths.iter().find(|(name, _)| *name == word);
        found.map(|l| l.1).ok_or_else(|| format!("no `{word}`"))
    }

    fn encode(&self, line: &Line<'_>) -> Outcome<Vec<u8>> {
        if line.word == "long" {
            return Ok(vec![0xEE; 6]);
        }
        let [register, value] = pieces(line.operands, ',')[..] else {
            return Err("two operands".into());
        };
        let register = numbered(register, 'r', 10).ok_or("no register")? as u8;
        let value = match line.place {
            Some(place) => place - line.at,
            None => line.value(value)?,
        };
        Ok(vec![register, value as u8])
    }

    fn function(&self, name: &str, value: u32) -> Option<u32> {
        (name == "twice").then_some(value.wrapping_mul(2))
    }
}

/// A language without anything of its own.
#[derive(Debug)]
struct Bare;

impl Language for Bare {
    const COMMENTS: &'static [&'static str] = &[];
    const SEPARATOR: char = ';';
    const VALUES: &'static [(&'static str, usize)] = &[];

    fn is_register(&self, _name: &str) -> bool {
        false
    }

    fn length(&self, _word: &str, operands: &str) -> Outcome<usize> {
        Ok(operands.len())
    }

    fn encode(&self, line: &Line<'_>) -> Outcome<Vec<u8>> {
        assert_eq!(line.place, None);
        Ok(line.operands.bytes().collect())
    }
}

fn made(text: &str) -> Vec<u8> {
    assemble(Small, 0x100, text)
        .unwrap_or_else(|refused| panic!("{refused}\n{text}"))
        .bytes
}

fn refusal(text: &str) -> (usize, String) {
    let refused = assemble(Small, 0x100, text).expect_err(text);
    (refused.line, refused.why)
}

#[test]
fn values() {
    for (text, wanted) in [
        ("7", 7_u32),
        ("0x1F", 31),
        ("0b1_01", 5),
        ("1_000", 1000),
        ("-1", u32::MAX),
        ("3 - 1", 2),
        ("1 + 2 - 4", u32::MAX),
        ("1 << 4 + 2", 18),
        ("2 + 1 << 4", 18),
        ("1<<2<<3", 32),
        ("1 << 32", 0),
        ("(1 + 2) << 4", 48),
        ("1 << (2 + 3)", 32),
        ("-(2 + 3)", 5_u32.wrapping_neg()),
        ("((4))", 4),
        ("twice(3)", 6),
        ("twice(1 + 2) - 1", 5),
        ("1 - twice(-(2))", 5),
        ("twice(twice(2))", 8),
        ("'a'", 97),
        ("' '", 32),
        ("'-' - '+'", 2),
        ("'('+1", 41),
        ("'\\n'", 10),
        ("'\\''", 39),
        ("here", 0x100),
        ("Size", 3),
        ("size", 4),
        ("twice(here + Size)", 0x206),
    ] {
        let text = format!(".equ Size, 3 | .equ size, 4\nhere: .four {text}");
        assert_eq!(made(&text), wanted.to_le_bytes(), "{text}");
    }
    for (value, why) in [
        ("", "`` is no value"),
        ("1 +", "`` is no value"),
        ("+1", "`+1` is no value"),
        ("there", "`there` is no value"),
        ("half(2)", "no function `half`"),
        ("(1", "`(1` is no value"),
        ("1)", "`1)` is no value"),
        ("0x", "`0x` is no value"),
        ("0b2", "`0b2` is no value"),
        ("4294967296", "`4294967296` is no value"),
        ("'ab'", "`'ab'` is no value"),
        ("''", "`''` is no value"),
        ("1 < 2", "`1<2` is no value"),
        ("1 <<< 2", "`<2` is no value"),
        ("1 << << 2", "`` is no value"),
    ] {
        assert_eq!(refusal(&format!(".four 0, {value}")), (1, why.into()));
    }
}

/// The first pass gives each statement its place, and the second one every label its value.
#[test]
fn statements_and_labels() {
    let text = "
first:  SET R1, last - first   # a comment | set r2, 2
second: third: set r2, second | set r3, third // two in a line, two at a place
        .byte '#', '|', '/'    # not a comment, and no end
        .ascii \"# | // \\\" , \"
last:   Set r9,'|'";
    let program = assemble(Small, 0x100, text).expect("a program");
    let mut wanted = vec![1, 20, 2, 2, 3, 2];
    wanted.extend(b"#|/# | // \" , ");
    wanted.extend([9, b'|']);
    assert_eq!(program.bytes, wanted);
    assert_eq!(program.base, 0x100);
    for (name, value) in [
        ("first", 0x100),
        ("second", 0x102),
        ("third", 0x102),
        ("last", 0x114),
    ] {
        assert_eq!(program.value(name), Some(value), "{name}");
    }
    assert_eq!(program.value("First"), None);
    assert_eq!(program.halfwords()[..2], [0x1401, 0x0202]);
    assert_eq!(made(".byte 1, 2, 3").len(), 3);
    let odd = assemble(Small, 0, ".byte 1, 2, 3").expect("a program");
    assert_eq!(odd.halfwords(), [0x0201, 3]);
}

#[test]
fn directives() {
    for (text, wanted) in [
        (".two 0x1234, -2", vec![0x34, 0x12, 0xFE, 0xFF]),
        (".two 0xFFFF, -32768", vec![0xFF, 0xFF, 0, 0x80]),
        (".byte 255, -128", vec![255, 128]),
        (".four 1", vec![1, 0, 0, 0]),
        (".space 3 | .byte 1", vec![0, 0, 0, 1]),
        (".space 1+1, 0", vec![0, 0]),
        (
            ".byte 1 | .balign 4 | .byte 2 | .balign 1",
            vec![1, 0, 0, 0, 2],
        ),
        (".balign 8 | .byte 2", vec![2]),
        (".byte 1 | .org 3 | .org 3 | .byte 2", vec![1, 0, 0, 2]),
        (
            ".ascii \"a\\n\\r\\t\\0\\\\\\\"\\'\"",
            b"a\n\r\t\0\\\"'".to_vec(),
        ),
        (".asciz \"\"", vec![0]),
        (".ascii \"\"", vec![]),
        (".byte", vec![]),
    ] {
        assert_eq!(made(text), wanted, "{text}");
    }
    for (text, line, why) in [
        (".two 65536", 1, "0x10000 has more than 16 bits"),
        (".two -32769", 1, "0xffff7fff has more than 16 bits"),
        ("\n.byte 256", 2, "0x100 has more than 8 bits"),
        (".byte -129", 1, "0xffffff7f has more than 8 bits"),
        (".three 1", 1, "no directive `.three`"),
        (".balign 0", 1, "`.balign 0` is not possible here"),
        (".balign 6", 1, "`.balign 6` is not possible here"),
        (".space 2, 1", 1, "`2,1` is no value"),
        (".space later\nlater:", 1, "`later` is no value"),
        (".two 1 | .org 1", 1, "`.org 1` is not possible here"),
        (".equ a", 1, "`.equ name, value`"),
        (".equ r1, 4", 1, "`r1` is no name"),
        (".equ R1, 4", 1, "`R1` is no name"),
        (".equ 1a, 4", 1, "`1a` is no name"),
        (".equ a b, 4", 1, "`a b` is no name"),
        (".equ a, 1\n.equ a, 1", 2, "`a` is there twice"),
        ("a:\nb: a:", 2, "`a` is there twice"),
        (".ascii a", 1, "a text stands between two quotation marks"),
        (".ascii \"a", 1, "a text stands between two quotation marks"),
        (".ascii \"\\x\"", 1, "no such character after `\\`"),
        ("move r1, 1", 1, "no `move`"),
        ("r1: set r1, 1", 1, "no `r1:`"),
        ("set r1", 1, "two operands"),
        ("set r1, (1 # 2)", 1, "`(1` is no value"),
        ("set r1, (1 | set r1, 2)", 1, "`(1` is no value"),
        ("set r10, 1", 1, "no register"),
    ] {
        assert_eq!(refusal(text), (line, why.into()), "{text}");
    }
    let shown = assemble(Small, 0, "\nmove")
        .expect_err("refused")
        .to_string();
    assert_eq!(shown, "line 2: no `move`");
}

/// Each pool has the values that were asked for since the last one, each once, at a multiple of 4.
#[test]
fn pools() {
    let program = made("load r1, =5 | load r2, =end | load r3, =5 | .ltorg | load r4, =5 | .ltorg | .ltorg | long | load r5, = 6\nend:");
    let wanted = [
        1, 8, 2, 10, 3, 4, 0, 0, 5, 0, 0, 0, 0x20, 1, 0, 0, // the first pool, from 8 on
        4, 4, 0, 0, 5, 0, 0, 0, // the second one, from 0x14 on
        0xEE, 0xEE, 0xEE, 0xEE, 0xEE, 0xEE, 5, 2, 6, 0, 0, 0, // and what is left at the end
    ];
    assert_eq!(program, wanted, "{program:?}");
    assert_eq!(
        refusal("load r1, =nothing | .ltorg").1,
        "`nothing` is no value"
    );
    // Without pools it is an operand as any other one.
    let bare = |text| assemble(Bare, 0, text).map(|program| program.bytes);
    assert_eq!(bare("any = 1; any # 2"), Ok(b"=1#2".to_vec()));
    assert_eq!(
        bare(".ltorg").expect_err("refused").why,
        "no directive `.ltorg`"
    );
    assert_eq!(
        bare(".byte f(1)").expect_err("refused").why,
        "no function `f`"
    );
}

/// A language that says another length than it gives.
#[derive(Debug)]
struct Wrong;

impl Language for Wrong {
    const COMMENTS: &'static [&'static str] = &[];
    const SEPARATOR: char = ';';
    const VALUES: &'static [(&'static str, usize)] = &[];

    fn is_register(&self, _name: &str) -> bool {
        false
    }

    fn length(&self, _word: &str, _operands: &str) -> Outcome<usize> {
        Ok(2)
    }

    fn encode(&self, _line: &Line<'_>) -> Outcome<Vec<u8>> {
        Ok(vec![0])
    }
}

#[test]
#[should_panic(expected = "some thing")]
fn a_wrong_length() {
    let _ = assemble(Wrong, 0, "some thing");
}

#[test]
fn pieces_and_numbers() {
    assert_eq!(
        pieces("a,b(c,d),{e,f},',',g", ','),
        ["a", "b(c,d)", "{e,f}", "','", "g"]
    );
    assert_eq!(pieces("a,,b,", ','), ["a", "", "b", ""]);
    assert_eq!(pieces("", ','), [""; 0]);
    let found: String = outside("a(b)c'd'e\"f'\"g'\\''h").map(|(_, c)| c).collect();
    assert_eq!(found, "acegh");
    for (name, wanted) in [
        ("r0", Some(0)),
        ("r7", Some(7)),
        ("r11", Some(11)),
        ("r12", None),
        ("r01", None),
        ("r+1", None),
        ("r", None),
        ("x1", None),
        ("r1a", None),
    ] {
        assert_eq!(numbered(name, 'r', 12), wanted, "{name}");
    }
}
