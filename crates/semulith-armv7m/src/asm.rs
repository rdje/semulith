//! Programs as text: an assembler and its inverse, both from the instruction table.
//!
//! The definition gives each encoding with its syntax and its diagram ([`crate::definition::PATTERNS`]). [`assemble`] looks for the row whose
//! syntax a line has, and puts what stands at the places of the names into the diagram's fields. [`text_of`] goes the other way. So neither
//! knows an instruction that the processor does not have, and a new row is known to both.
//!
//! The text is that of the usual assemblers, in the unified syntax, so that one of them can check this one. The crate `semulith-asm` says what a
//! text can have, and does everything that is the same for all processors. What this one adds:
//!
//! - a comment begins with `@` or `//`, and `;` stands between two statements of a line;
//! - `.word` has four bytes and `.hword` two;
//! - `ldr r0, =value` puts the value into a pool. The pool comes at `.ltorg`, and at the end;
//! - the address of a function is `name+1`, as a branch wants it;
//! - behind `it`, `ite` and their like, each instruction carries its condition, and the assembler checks that it is the right one.
//!
//! An instruction of 16 bits is taken if there is one, unless the line says `.w`. For a label or a name that comes only later, its value is not
//! known yet, so the short form is taken as well; if the value then does not fit, the line is refused, and needs `.w`.

use crate::decode;
use crate::definition::PATTERNS;
use semulith_asm::{Language, Line, Outcome};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub use semulith_asm::{Program, Refused};

/// The conditions, by their number (§A7.3), and other names for two of them. The last one is always true.
const CONDITIONS: [&str; 15] = [
    "eq", "ne", "cs", "cc", "mi", "pl", "vs", "vc", "hi", "ls", "ge", "lt", "gt", "le", "al",
];
const SAME: [(&str, &str); 2] = [("hs", "cs"), ("lo", "cc")];
/// The special registers (§B5.1.1).
const SPECIAL: [(&str, u32); 14] = [
    ("apsr", 0),
    ("iapsr", 1),
    ("eapsr", 2),
    ("xpsr", 3),
    ("ipsr", 5),
    ("epsr", 6),
    ("iepsr", 7),
    ("msp", 8),
    ("psp", 9),
    ("primask", 16),
    ("basepri", 17),
    ("basepri_max", 18),
    ("faultmask", 19),
    ("control", 20),
];
/// Which flags of the APSR a write changes, by the two bits for them.
const PARTS: [(&str, u32); 3] = [("_nzcvq", 2), ("_g", 1), ("_nzcvqg", 3)];
/// What a barrier waits for, if it is not everything (§A7.7.33).
const BARRIERS: [(&str, u32); 8] = [
    ("sy", 15),
    ("st", 14),
    ("ish", 11),
    ("ishst", 10),
    ("nsh", 7),
    ("nshst", 6),
    ("osh", 3),
    ("oshst", 2),
];
/// The registers with a name of their own.
const NAMED: [(&str, u32); 3] = [("sp", 13), ("lr", 14), ("pc", 15)];
const SHIFTS: [&str; 4] = ["lsl", "lsr", "asr", "ror"];
/// Other names for some instructions.
const ALIASES: [(&str, &str); 11] = [
    ("ldmia", "ldm"),
    ("ldmfd", "ldm"),
    ("ldmea", "ldmdb"),
    ("stmia", "stm"),
    ("stmea", "stm"),
    ("stmfd", "stmdb"),
    ("vldm", "vldmia"),
    ("vstm", "vstmia"),
    // Where a constant has no other form, the one with twelve or sixteen plain bits is meant.
    ("add", "addw"),
    ("sub", "subw"),
    ("mov", "movw"),
];
/// What a transfer with the stack pointer is called by the manual, if the pointer moves: a row of its own with the same bits.
const STACK: [(&str, &str); 4] = [
    ("ldm-2", "pop-2"),
    ("stmdb", "push-2"),
    ("ldr-back", "pop-3"),
    ("str-back", "push-3"),
];
/// Rows whose syntax does not say all of their fields: spaces of encodings that are undefined or do nothing.
const WITHOUT_TEXT: [&str; 12] = [
    "control",
    "coprocessor-1",
    "coprocessor-2",
    "coprocessor-none-1",
    "coprocessor-none-2",
    "coprocessor-none-3",
    "coprocessor-none-4",
    "memory-hint-immediate-1",
    "memory-hint-immediate-2",
    "memory-hint-literal",
    "memory-hint-register",
    "store-nowhere",
];

/// Where an instruction may stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum When {
    Always,
    /// It changes the flags, and does that outside of an IT block only.
    Outside,
    /// The same instruction in a block, where it leaves them.
    Inside,
}

/// One way to write the name of a row, and the fields that it says.
#[derive(Debug)]
struct Spelling {
    word: String,
    row: usize,
    says: Vec<(&'static str, u32)>,
    when: When,
}

static SPELLINGS: LazyLock<Vec<Spelling>> = LazyLock::new(|| {
    let rows = (0..PATTERNS.len()).filter(|row| !WITHOUT_TEXT.contains(&PATTERNS[*row].name));
    rows.flat_map(spellings).collect()
});
static BY_WORD: LazyLock<BTreeMap<&str, Vec<&Spelling>>> = LazyLock::new(|| {
    let mut found: BTreeMap<&str, Vec<&Spelling>> = BTreeMap::new();
    for spelling in SPELLINGS.iter() {
        found.entry(&spelling.word).or_default().push(spelling);
    }
    found
});

/// The words that name the instruction of a row.
#[cfg(test)]
pub(crate) fn words(row: usize) -> impl Iterator<Item = &'static str> {
    let of_row = SPELLINGS.iter().filter(move |s| s.row == row);
    of_row.map(|s| s.word.as_str())
}

/// A word and the fields that it says.
type Said = (String, Vec<(&'static str, u32)>);

/// Each word with each of these endings, which say more.
fn with(words: &[Said], endings: &[(&str, &[(&'static str, u32)])]) -> Vec<Said> {
    let of_word = |(word, says): &Said| {
        let all = endings.iter();
        let made = all.map(|(more, also)| (format!("{word}{more}"), [says, *also].concat()));
        made.collect::<Vec<_>>()
    };
    words.iter().flat_map(of_word).collect()
}

/// All ways to write the name of a row: `ADD{S}.W` is `add` with S = 0 and `adds` with S = 1.
fn spellings(row: usize) -> Vec<Spelling> {
    let head = syntax_of(row).0;
    let head = head.strip_suffix(".W").unwrap_or(head);
    let has = |name: &&str| field(row, name).is_some();
    let words = if head == "Bcond" {
        let all = (0..14).zip(CONDITIONS).chain(SAME.map(|(name, same)| {
            let number = CONDITIONS.iter().position(|c| *c == same);
            (number.expect("a condition") as u32, name)
        }));
        all.map(|(number, name)| (format!("b{name}"), vec![("cond", number)]))
            .collect()
    } else if head == "IT" {
        // `Reader::block` works out what the letters say, because that depends on the condition.
        let letters = [
            "", "t", "e", "tt", "te", "et", "ee", "ttt", "tte", "tet", "tee", "ett", "ete", "eet",
            "eee",
        ];
        letters
            .map(|letters| (format!("it{letters}"), Vec::new()))
            .into()
    } else if let Some((first, second)) = head.split_once('/') {
        let which = ["im", "op", "H", "tb"].into_iter().find(has);
        let which = which.expect("a field that tells the two apart");
        with(
            &[(String::new(), Vec::new())],
            &[(first, &[(which, 0)]), (second, &[(which, 1)])],
        )
    } else {
        choices(row, head)
    };
    // The short forms change the flags outside of an IT block, and leave them in one. There they are written without the S.
    let sets_flags = !PATTERNS[row].wide && head.ends_with('S');
    let has_inside = sets_flags && PATTERNS[row].name != "mov-register-2";
    let made = words.into_iter().flat_map(|(word, says)| {
        let word = word.to_lowercase();
        let plain = word.strip_suffix('s').filter(|_| has_inside);
        let inside = plain.map(|word| Spelling {
            word: word.into(),
            row,
            says: says.clone(),
            when: When::Inside,
        });
        let when = if sets_flags {
            When::Outside
        } else {
            When::Always
        };
        inside.into_iter().chain([Spelling {
            word,
            row,
            says,
            when,
        }])
    });
    made.collect()
}

/// The words of a name with choices in brackets.
fn choices(row: usize, head: &str) -> Vec<Said> {
    let mut words = vec![(String::new(), Vec::new())];
    let mut rest = head;
    while let Some((before, behind)) = rest.split_once('{') {
        let (choice, behind) = behind.split_once('}').expect("a pair of brackets");
        words = with(&words, &[(before, &[])]);
        // Which half of a register: the one of the first operand comes first.
        let half = match field(row, "T") {
            Some(_) => "T",
            None if behind.starts_with("{B,T}") => "N",
            None => "M",
        };
        let endings: [(&str, &[(&'static str, u32)]); 2] = match choice {
            "S" => [("", &[("S", 0)]), ("s", &[("S", 1)])],
            "E" => [("", &[("E", 0)]), ("e", &[("E", 1)])],
            "X" => [("", &[("M", 0)]), ("x", &[("M", 1)])],
            // Without the letter, the conversion cuts off what is behind the point.
            "R" if field(row, "zero").is_some() => [("", &[("zero", 1)]), ("r", &[("zero", 0)])],
            "R" => [("", &[("R", 0)]), ("r", &[("R", 1)])],
            "B,T" => [("b", &[(half, 0)]), ("t", &[(half, 1)])],
            "S,U" => [("s", &[("U", 0)]), ("u", &[("U", 1)])],
            "16,32" => [("16", &[("word", 0)]), ("32", &[("word", 1)])],
            "S32,U32" => [("s32", &[("signed", 1)]), ("u32", &[("signed", 0)])],
            _ => unreachable!("{choice} of {head}"),
        };
        words = with(&words, &endings);
        rest = behind;
    }
    with(&words, &[(rest, &[])])
}

/// The state of an IT block, as the processor keeps it (§A7.3.3): 0 outside.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Block(u8);

impl Block {
    /// The number of the condition that the next instruction has, if it stands in a block.
    #[must_use]
    pub fn condition(self) -> Option<u8> {
        (self.0 != 0).then_some(self.0 >> 4)
    }

    /// The state behind the instruction `op`.
    #[must_use]
    pub fn after(self, op: u32) -> Self {
        match op {
            _ if op >> 8 == 0xBF && op & 0xF != 0 => Self(op as u8),
            _ if self.0 & 7 == 0 => Self(0),
            _ => Self(self.0 & 0xE0 | self.0 << 1 & 0x1F),
        }
    }
}

/// The instructions of this processor for the shared assembler.
#[derive(Debug, Default)]
struct Thumb {
    block: Cell<Block>,
    /// What the first pass has found for the instruction at an address: how long it is, and its condition.
    found: RefCell<BTreeMap<u32, (usize, Option<u8>)>>,
}

impl Language for Thumb {
    const COMMENTS: &'static [&'static str] = &["@", "//"];
    const SEPARATOR: char = ';';
    const VALUES: &'static [(&'static str, usize)] = &[("word", 4), ("hword", 2)];
    const HAS_POOLS: bool = true;

    fn is_register(&self, name: &str) -> bool {
        register(name).is_some() || single(name).is_some() || double(name).is_some()
    }

    fn length(&self, word: &str, _operands: &str) -> Outcome<usize> {
        Err(format!("the place of `{word}` is not known"))
    }

    fn length_at(&self, line: &Line<'_>) -> Outcome<usize> {
        let block = self.block.get();
        let ask = Ask::of(line, block.condition(), None, true)?;
        let (row, op) = ask.answer(&|text| line.value(text))?;
        let length = length_of(row);
        self.block.set(block.after(op));
        let found = (length, block.condition());
        self.found.borrow_mut().insert(line.at, found);
        Ok(length)
    }

    fn encode(&self, line: &Line<'_>) -> Outcome<Vec<u8>> {
        let (length, condition) = self.found.borrow()[&line.at];
        let ask = Ask::of(line, condition, Some(length), false)?;
        let (_, op) = ask.answer(&|text| line.value(text))?;
        let op = op.to_le_bytes();
        Ok([&op[2..][..length - 2], &op[..2]].concat())
    }
}

/// Assemble `text` for the address `base`, a multiple of 4.
///
/// # Errors
/// The first line that is not understood, or that asks for what an instruction cannot do.
pub fn assemble(base: u32, text: &str) -> Result<Program, Refused> {
    semulith_asm::assemble(Thumb::default(), base, text)
}

type Value<'a> = &'a dyn Fn(&str) -> Outcome<u32>;

/// An instruction that is looked for.
#[derive(Clone, Debug)]
struct Ask<'a> {
    /// Its name without its condition and without `.w`.
    word: String,
    operands: &'a str,
    at: u32,
    place: Option<u32>,
    condition: Option<u8>,
    /// Only one of so many bytes.
    length: Option<usize>,
    /// Whether a name may be unknown, because it comes later.
    is_early: bool,
}

impl<'a> Ask<'a> {
    fn of(
        line: &Line<'a>,
        condition: Option<u8>,
        length: Option<usize>,
        is_early: bool,
    ) -> Outcome<Self> {
        let (word, asked) = match (line.word.strip_suffix(".w"), line.word.strip_suffix(".n")) {
            (Some(word), _) => (word, Some(4)),
            (_, Some(word)) => (word, Some(2)),
            _ => (line.word, None),
        };
        let word = match condition.filter(|_| word != "bkpt") {
            None => word.into(),
            Some(condition) => without_condition(word, condition).ok_or_else(|| {
                let name = CONDITIONS[usize::from(condition)];
                format!("`{word}` stands in an IT block, where its condition is `{name}`")
            })?,
        };
        Ok(Self {
            word,
            operands: line.operands,
            at: line.at,
            place: line.place,
            condition,
            length: length.or(asked),
            is_early,
        })
    }

    /// The row and the bits of the instruction.
    fn answer(&self, value: Value<'_>) -> Outcome<(usize, u32)> {
        let other = ALIASES.iter().filter(|(alias, _)| *alias == self.word);
        let words = std::iter::once(self.word.as_str()).chain(other.map(|(_, word)| *word));
        let known: Vec<_> = words
            .filter_map(|word| BY_WORD.get(word))
            .flatten()
            .filter(|s| match s.when {
                When::Always => true,
                When::Outside => self.condition.is_none(),
                When::Inside => self.condition.is_some(),
            })
            .collect();
        if known.is_empty() {
            return Err(format!("no instruction `{}`", self.word));
        }
        // The reason of the last form that comes near: that is the one with the most room.
        let mut why = String::new();
        for length in [2, 4] {
            if self.length.is_some_and(|wanted| wanted != length) {
                continue;
            }
            // `adds r0, #1` is first looked for as it stands, and then as `adds r0, r0, #1`.
            for is_whole in [false, true] {
                for spelling in known.iter().filter(|s| length_of(s.row) == length) {
                    let mut reader = Reader::new(self, spelling, value);
                    match reader.take(is_whole) {
                        Ok(()) => return Ok((spelling.row, reader.op)),
                        // A form that is not the line's gives no reason. A value that does not fit gives one.
                        Err(reason) if reason.is_empty() => {}
                        Err(reason) => why = reason,
                    }
                }
            }
        }
        if why.is_empty() {
            why = format!("`{}` does not take `{}`", self.word, self.operands);
        }
        Err(why)
    }
}

/// `addeq.f32` is `add.f32` for the condition `eq`.
fn without_condition(word: &str, condition: u8) -> Option<String> {
    let at = word.find('.').unwrap_or(word.len());
    let name = CONDITIONS[usize::from(condition)];
    let other = SAME.iter().find(|(_, same)| *same == name).map(|s| s.0);
    let bare = [Some(name), other].into_iter().flatten();
    let mut bare = bare.filter_map(|name| word[..at].strip_suffix(name));
    bare.next().map(|bare| format!("{bare}{}", &word[at..]))
}

/// Puts what an operand says into the fields of a row.
struct Reader<'a> {
    ask: &'a Ask<'a>,
    row: usize,
    op: u32,
    /// The bits that an operand has said.
    said: u32,
    /// Whether something is not known yet.
    is_open: bool,
    value: Value<'a>,
}

/// A form that is not the row's: no reason, for another row may have it.
fn other<T>() -> Outcome<T> {
    Err(String::new())
}

impl<'a> Reader<'a> {
    fn new(ask: &'a Ask<'a>, spelling: &Spelling, value: Value<'a>) -> Self {
        let row = spelling.row;
        let op = fields(row).fold(0, |op, f| op | f.value << f.low);
        let mut made = Self {
            ask,
            row,
            op,
            said: 0,
            is_open: false,
            value,
        };
        for (name, value) in &spelling.says {
            made.op |= value << field(row, name).expect("a field of the row").low;
        }
        made
    }

    /// Put a value into a field, or into several that hold it together. A register that is named twice has to be the same.
    fn set(&mut self, name: &str, value: u32) -> Outcome<()> {
        let mut left = parts(self.row, name).iter().map(|f| f.bits).sum::<u32>();
        assert!(left > 0, "{} has no {name}", PATTERNS[self.row].name);
        if value >> left != 0 {
            return other();
        }
        for part in parts(self.row, name) {
            left -= part.bits;
            let bits = value >> left & part.mask();
            let place = part.mask() << part.low;
            if self.said & place == place && self.op >> part.low & part.mask() != bits {
                return other();
            }
            self.said |= place;
            self.op = self.op & !place | bits << part.low;
        }
        Ok(())
    }

    fn known(&mut self, text: &str) -> Outcome<Option<u32>> {
        match (self.value)(text) {
            Err(_) if self.ask.is_early => {
                self.is_open = true;
                Ok(None)
            }
            answer => answer.map(Some),
        }
    }

    /// Whether the operands have the form of the row; `is_whole` if a register that is left out is the first one.
    fn take(&mut self, is_whole: bool) -> Outcome<()> {
        let form = syntax_of(self.row).1;
        if PATTERNS[self.row].name == "it" {
            return self.block();
        }
        let (mut these, mut wanted) = (split(self.ask.operands), split(form));
        // What can be left out, and is.
        if matches!(wanted.last(), Some(&("shift" | "ROR #rotate*8")))
            && !these.last().is_some_and(|t| is_shift(t))
        {
            wanted.pop();
            if self.word_is("pkhtb") {
                return other();
            }
        }
        if wanted == ["#option"] && these.is_empty() {
            these.push("sy");
        }
        let joined;
        if let (Some(last), [.., base, by]) = (wanted.last(), these.as_slice()) {
            if last.ends_with("]!")
                && base.ends_with(']')
                && !base.contains(',')
                && by.starts_with('#')
            {
                joined = format!("{},{by}]!", &base[..base.len() - 1]);
                these.truncate(these.len() - 2);
                return self.all(&these, &wanted, Some(&joined));
            }
        }
        if wanted.last().is_some_and(|last| last.ends_with("]!")) {
            self.set("P", 1)?;
        }
        if is_whole {
            if these.len() + 1 == wanted.len()
                && matches!(wanted.get(1), Some(&("Rn" | "SP" | "RdHi")))
            {
                these.insert(1, these[0]);
            } else if these.len() == wanted.len() + 1 && wanted[0] == "Rdn" && these[0] == these[1]
            {
                these.remove(0);
            } else if these.len() == 3
                && self.commutes()
                && these[0] == these[2 - usize::from(wanted.len() == 3)]
            {
                // `ands r0, r1, r0` is `ands r0, r1`, and `muls r0, r0, r1` is `muls r0, r1, r0`.
                these.swap(1, 2);
                these.drain(..3 - wanted.len());
            } else {
                return other();
            }
        }
        self.all(&these, &wanted, None)
    }

    fn all(&mut self, these: &[&str], wanted: &[&'static str], last: Option<&str>) -> Outcome<()> {
        let count = these.len() + usize::from(last.is_some());
        if count != wanted.len() {
            return other();
        }
        for (this, wanted) in these.iter().copied().chain(last).zip(wanted) {
            self.operand(this, wanted)?;
        }
        self.agree()
    }

    /// What no single operand says.
    fn agree(&self) -> Outcome<()> {
        let get = |name| get(self.row, self.op, name);
        let name = PATTERNS[self.row].name;
        let operands = self.ask.operands;
        if matches!(name, "ldm-1" | "stm-1") {
            let is_listed = get("list") >> get("Rn") & 1 != 0;
            let is_back = operands.contains('!');
            if name == "ldm-1" && is_listed == is_back || name == "stm-1" && !is_back {
                return Err("`!` stands where the base is not loaded, and only there".into());
            }
        }
        let found = usize::from(decode::table().row(self.op));
        let is_same = found == self.row
            || STACK.contains(&(name, PATTERNS.get(found).map_or("", |p| p.name)));
        if !self.is_open && !is_same {
            return Err(format!(
                "`{} {operands}` would be another instruction",
                self.ask.word
            ));
        }
        Ok(())
    }

    /// Whether the two operands may change places. Only the short forms ask, in which one of them is the result too.
    fn commutes(&self) -> bool {
        let rows = ["adc", "add", "and", "eor", "mul", "orr"];
        let name = PATTERNS[self.row].name;
        !PATTERNS[self.row].wide && rows.iter().any(|row| name.starts_with(row))
    }

    fn word_is(&self, word: &str) -> bool {
        self.ask.word == word
    }

    /// `it`, `itte` …: the condition, and a mask from the letters.
    fn block(&mut self) -> Outcome<()> {
        if self.ask.condition.is_some() {
            return Err("an IT block stands in no other one".into());
        }
        let name = self.ask.operands;
        let name = SAME.iter().find(|(n, _)| *n == name).map_or(name, |s| s.1);
        let number = CONDITIONS.iter().position(|c| *c == name);
        let number = number.ok_or_else(|| format!("no condition `{name}`"))? as u32;
        let letters = &self.ask.word.as_bytes()[2..];
        if name == "al" && letters.contains(&b'e') {
            return Err("`al` has no opposite".into());
        }
        let bits = letters.iter().fold(0, |bits, letter| {
            bits << 1 | (number ^ u32::from(*letter == b'e')) & 1
        });
        self.set("firstcond", number)?;
        self.set("mask", (bits << 1 | 1) << (3 - letters.len()))
    }

    fn operand(&mut self, this: &str, wanted: &'static str) -> Outcome<()> {
        if let Some(inner) = wanted.strip_prefix('[') {
            return self.memory(this, inner);
        }
        if let Some(inner) = wanted.strip_prefix('{') {
            let inner = inner.trim_end_matches('}');
            let these = this.strip_prefix('{').and_then(|t| t.strip_suffix('}'));
            let these = these.ok_or_else(String::new)?;
            return match inner {
                "Rt" => self.register(these, "Rt"),
                "S list" | "D list" => self.scalars(these, inner),
                _ => self.list(these, inner),
            };
        }
        if let Some(wanted) = wanted.strip_prefix('#') {
            let this = match this.strip_prefix('#') {
                Some(this) => this,
                None if wanted == "option" => {
                    let barrier = BARRIERS.iter().find(|(name, _)| *name == this);
                    let (_, number) = barrier.ok_or_else(String::new)?;
                    return self.set("option", *number);
                }
                None => return other(),
            };
            return self.number(this, wanted);
        }
        match wanted {
            "label" => self.branch(this),
            "shift" | "ROR #rotate*8" => self.shift(this, wanted),
            "SYSm" => self.special(this),
            "if" => {
                let (i, f) = (this.contains('i'), this.contains('f'));
                if this.is_empty() || this.len() != usize::from(i) + usize::from(f) {
                    return other();
                }
                self.set("I", i.into())?;
                self.set("F", f.into())
            }
            "FPSCR" | "APSR_nzcv" => match wanted.eq_ignore_ascii_case(this) {
                true => Ok(()),
                false => other(),
            },
            _ if wanted.starts_with("PC") => self.near(this, &wanted[2..]),
            _ => self.register(this, wanted),
        }
    }

    fn register(&mut self, this: &str, wanted: &'static str) -> Outcome<()> {
        let is_back = this.ends_with('!');
        let this = this.trim_end_matches('!');
        let field = wanted.trim_end_matches("{!}").trim_end_matches('!');
        if wanted.ends_with("{!}") {
            self.set("W", is_back.into())?;
        } else if wanted.ends_with('!') != is_back
            && !matches!(PATTERNS[self.row].name, "ldm-1" | "stm-1")
        {
            return other();
        }
        if let Some(field) = field.strip_suffix("[H]") {
            let (name, half) = this.split_once('[').ok_or_else(String::new)?;
            let half = ["0]", "1]"].iter().position(|h| *h == half);
            let (number, half) = double(name).zip(half).ok_or_else(String::new)?;
            self.set("H", half as u32)?;
            return self.set(field, number);
        }
        let number = match field.as_bytes()[0] {
            b'S' if field != "SP" => single(this),
            b'D' => double(this),
            _ => register(this),
        };
        let number = number.ok_or_else(String::new)?;
        match field {
            "SP" if number == 13 => Ok(()),
            "SP" => other(),
            // Two single registers that follow each other.
            "Sm1" if number == get(self.row, self.op, "Sm") + 1 => Ok(()),
            "Sm1" => Err(format!("`{this}` does not follow the register before it")),
            _ => {
                self.set(field, number)?;
                // Some rows hold the same register twice.
                if field == "Rm" && self::field(self.row, "Rm2").is_some() {
                    self.set("Rm2", number)?;
                }
                Ok(())
            }
        }
    }

    /// `[Rn,Rm,LSL #imm2]` and its like, without its first bracket.
    fn memory(&mut self, this: &str, wanted: &'static str) -> Outcome<()> {
        if wanted.starts_with("PC") {
            return self.near(this, "+imm8*4");
        }
        if PATTERNS[self.row].name.starts_with("vldr") && !this.starts_with('[') {
            // The other loads have a row of their own for what stands near the program.
            self.set("Rn", 15)?;
            return self.near(this, "+/-imm8*4");
        }
        let inner = this.strip_prefix('[').ok_or_else(String::new)?;
        if this.ends_with('!') != wanted.ends_with('!') {
            return other();
        }
        let mut inner = inner
            .trim_end_matches('!')
            .strip_suffix(']')
            .ok_or("`]` is missing")?;
        if self.word_is("tbh") {
            // Its table has halfwords, and the manual writes that as a shift.
            let bare = inner
                .strip_suffix(",lsl#1")
                .or_else(|| inner.strip_suffix(",LSL#1"));
            inner = bare.ok_or("`tbh` has `lsl #1` behind its second register")?;
        }
        let these = split(inner);
        let wanted: Vec<_> = split(wanted.trim_end_matches('!').trim_end_matches(']'));
        if these.is_empty() || these.len() > wanted.len() {
            return other();
        }
        for (n, wanted) in wanted.iter().enumerate() {
            match these.get(n) {
                Some(this) if *wanted == "LSL #imm2" => {
                    let by = this.to_lowercase();
                    let by = by.strip_prefix("lsl#").ok_or_else(String::new)?;
                    let Some(by) = self.known(by)? else { continue };
                    self.set("imm2", by)
                        .map_err(|_| format!("a shift here is by 0 to 3, not {by}"))?;
                }
                Some(this) => self.operand(this, wanted)?,
                None if *wanted == "LSL #imm2" => {}
                None if wanted.starts_with('#') => self.operand("#0", wanted)?,
                None => return other(),
            }
        }
        Ok(())
    }

    /// `{r0-r3,lr}`.
    fn list(&mut self, text: &str, wanted: &str) -> Outcome<()> {
        let mut list = 0_u32;
        for piece in text.split(',') {
            let (first, last) = piece.split_once('-').unwrap_or((piece, piece));
            let ends = register(first).zip(register(last)).filter(|(a, b)| a <= b);
            let (first, last) = ends.ok_or_else(|| format!("`{piece}` cannot be in this list"))?;
            list |= (2 << last) - (1 << first);
        }
        let low = get_bits(self.row, "list");
        let room = (1 << low) - 1;
        let mut left = list & !room;
        for (name, number, field) in [("LR", 14, "M"), ("PC", 15, "P")] {
            if wanted.contains(name) {
                self.set(field, list >> number & 1)?;
                left &= !(1 << number);
            }
        }
        if left != 0 {
            let first = name_of(left.trailing_zeros());
            return Err(format!("`{first}` cannot be in this list"));
        }
        if PATTERNS[self.row].wide && list.count_ones() < 2 {
            return Err("such a list has two registers or more".into());
        }
        self.set("list", list & room)
    }

    /// `{s0-s3}` or `{d8,d9}`: registers of the floating-point unit that follow each other.
    fn scalars(&mut self, text: &str, wanted: &str) -> Outcome<()> {
        let is_double = wanted == "D list";
        let number = |name| {
            if is_double {
                double(name)
            } else {
                single(name)
            }
        };
        let mut all = Vec::new();
        for piece in text.split(',') {
            let (first, last) = piece.split_once('-').unwrap_or((piece, piece));
            let ends = number(first).zip(number(last)).filter(|(a, b)| a <= b);
            let (first, last) = ends.ok_or_else(String::new)?;
            all.extend(first..=last);
        }
        if all.windows(2).any(|pair| pair[0] + 1 != pair[1]) {
            return Err("these registers do not follow each other".into());
        }
        self.set(if is_double { "Dd" } else { "Sd" }, all[0])?;
        self.set("imm8", all.len() as u32 * if is_double { 2 } else { 1 })
    }

    fn special(&mut self, this: &str) -> Outcome<()> {
        let is_write = field(self.row, "mask").is_some();
        let this = this.to_lowercase();
        let parts = PARTS
            .iter()
            .find_map(|(end, bits)| Some((this.strip_suffix(end)?, *bits)));
        let (name, bits) = parts.filter(|_| is_write).unwrap_or((&this, 2));
        let number = SPECIAL.iter().find(|(known, _)| *known == name);
        let number = number.filter(|(_, n)| parts.is_none() || is_write && *n <= 3);
        let (_, number) = number.ok_or_else(|| format!("no special register `{this}`"))?;
        if is_write {
            self.set("mask", bits)?;
        }
        self.set("SYSm", *number)
    }

    /// `lsl #3`, `rrx`, or a rotation by whole bytes.
    fn shift(&mut self, this: &str, wanted: &str) -> Outcome<()> {
        let this = this.to_lowercase();
        if this == "rrx" {
            return if field(self.row, "type").is_some() {
                self.set("type", 3)
            } else {
                other()
            };
        }
        let (kind, by) = this.split_once('#').ok_or_else(String::new)?;
        let kind = SHIFTS
            .iter()
            .position(|name| *name == kind)
            .ok_or_else(String::new)?;
        let Some(by) = self.known(by)? else {
            return Ok(());
        };
        let refused = || Err(format!("no shift `{}` by {by} here", SHIFTS[kind]));
        if wanted != "shift" {
            return if kind == 3 && by % 8 == 0 && by < 32 {
                self.set("rotate", by / 8)
            } else {
                refused()
            };
        }
        let is_right = kind == 1 || kind == 2;
        let fits = if is_right {
            (1..=32).contains(&by)
        } else {
            by < 32 && (kind == 0 || by > 0)
        };
        if !fits {
            return refused();
        }
        if field(self.row, "type").is_some() {
            self.set("type", kind as u32)?;
        } else if field(self.row, "tb").is_some() {
            if kind != [0, 2][get(self.row, self.op, "tb") as usize] {
                return refused();
            }
        } else if kind == 0 || kind == 2 && by < 32 {
            self.set("sh", (kind == 2).into())?;
        } else {
            return refused();
        }
        self.set("imm5", by % 32)
    }

    /// A number. `wanted` says what its field holds: `imm8*4`, `+/-imm8`, `sat+1` …
    fn number(&mut self, this: &str, wanted: &'static str) -> Outcome<()> {
        if wanted == "imm" || wanted == "0.0" {
            return self.fraction(this, wanted);
        }
        let Some(value) = self.known(this)? else {
            return Ok(());
        };
        let shown = value as i32;
        let refused = |what: String| Err(format!("{shown} is not {what}"));
        let get = |name| get(self.row, self.op, name);
        let is_by_32 = self.word_is("lsr")
            || self.word_is("lsrs")
            || self.word_is("asr")
            || self.word_is("asrs");
        match wanted {
            "0" if value == 0 => return Ok(()),
            "0" => return refused("0, the only number that can stand here".into()),
            "const" => {
                let bits = constant(value);
                let bits = bits.ok_or_else(|| {
                    format!("{value:#x} is no constant that this instruction can hold")
                })?;
                return self.set("imm12", bits);
            }
            "imm5" if is_by_32 && !(1..=32).contains(&value) => {
                return refused("between 1 and 32".into())
            }
            "imm5" if is_by_32 => return self.set("imm5", value % 32),
            "sat+1" | "widthm1+1" => {
                let field = &wanted[..wanted.len() - 2];
                let most = 1 << get_bits(self.row, field);
                let room = if field == "sat" {
                    most
                } else {
                    32 - get("lsb")
                };
                if !(1..=room).contains(&value) {
                    return refused(format!("between 1 and {room}"));
                }
                return self.set(field, value - 1);
            }
            "msb-lsb+1" => {
                let room = 32 - get("lsb");
                if !(1..=room).contains(&value) {
                    return refused(format!("between 1 and {room}"));
                }
                return self.set("msb", get("lsb") + value - 1);
            }
            "places" => {
                let most = 16 << get("word");
                let least = get("word");
                if !(least..=most).contains(&value) {
                    return refused(format!("between {least} and {most}"));
                }
                return self.set("places", most - value);
            }
            _ => {}
        }
        let is_below = this.starts_with('-');
        let (field, value) = match (wanted.strip_prefix("+/-"), wanted.strip_prefix('-')) {
            (Some(field), _) => {
                self.set("U", (!is_below).into())?;
                (
                    field,
                    if is_below {
                        value.wrapping_neg()
                    } else {
                        value
                    },
                )
            }
            (_, Some(field)) if is_below => (field, value.wrapping_neg()),
            (_, Some(_)) => return other(),
            // What is written with a minus, `#-0` too, is for the forms that subtract.
            _ if is_below => return other(),
            _ => (wanted, value),
        };
        let (field, step) = field.split_once('*').unwrap_or((field, "1"));
        let step: u32 = step.parse().expect("a step");
        let bits = parts(self.row, field).iter().map(|f| f.bits).sum::<u32>();
        if value % step != 0 || (value / step) >> bits != 0 {
            let most = ((1 << bits) - 1) * step;
            return refused(format!("one of the multiples of {step} up to {most}"));
        }
        self.set(field, value / step)
    }

    /// A constant of the floating-point unit: a sign, four bits behind the 1, and an exponent from -3 to 4.
    fn fraction(&mut self, this: &str, wanted: &str) -> Outcome<()> {
        let value: f32 = this.parse().map_err(|_| format!("`{this}` is no number"))?;
        if wanted == "0.0" {
            return if value.to_bits() == 0 {
                Ok(())
            } else {
                other()
            };
        }
        let bits = (0..256).find(|bits| fraction_of(*bits).to_bits() == value.to_bits());
        self.set(
            "imm",
            bits.ok_or_else(|| format!("{value} is no constant that this instruction can hold"))?,
        )
    }

    /// What is loaded from near the program, or its address: a label, or `[pc, #8]`.
    fn near(&mut self, this: &str, wanted: &str) -> Outcome<()> {
        let pc = self.ask.at.wrapping_add(4) & !3;
        let (sign, field) = wanted.split_at(wanted.find("imm").expect("a field"));
        let (field, step) = field.split_once('*').unwrap_or((field, "1"));
        let step: u32 = step.parse().expect("a step");
        let by = this.strip_prefix("[pc").and_then(|t| t.strip_suffix(']'));
        let (is_below, offset) = if let Some(by) = by {
            let by = if by.is_empty() {
                "0"
            } else {
                by.strip_prefix(",#").ok_or_else(String::new)?
            };
            let Some(value) = self.known(by)? else {
                return Ok(());
            };
            let is_below = by.starts_with('-');
            (
                is_below,
                if is_below {
                    value.wrapping_neg()
                } else {
                    value
                },
            )
        } else if this.starts_with(['[', '#', '{']) {
            return other();
        } else {
            let target = match (this.starts_with('='), self.ask.place) {
                (true, Some(place)) => Some(place),
                _ => self.known(this)?,
            };
            let Some(target) = target else { return Ok(()) };
            let offset = target.wrapping_sub(pc) as i32;
            (offset < 0, offset.unsigned_abs())
        };
        let bits = parts(self.row, field).iter().map(|f| f.bits).sum::<u32>();
        let is_far = offset % step != 0 || (offset / step) >> bits != 0;
        if is_far || is_below && !sign.contains('-') || !is_below && !sign.contains('+') {
            let most = ((1 << bits) - 1) * step;
            return Err(format!(
                "`{this}` is not within {most} bytes, or not at a multiple of {step}"
            ));
        }
        if sign == "+/-" {
            self.set("U", (!is_below).into())?;
        }
        self.set(field, offset / step)
    }

    /// Where a branch goes.
    fn branch(&mut self, this: &str) -> Outcome<()> {
        if this.starts_with(['[', '#', '{']) {
            return other();
        }
        let Some(target) = self.known(this)? else {
            return Ok(());
        };
        let offset = target.wrapping_sub(self.ask.at.wrapping_add(4)) as i32;
        let (field, bits) = reach(self.row);
        let range = if field == "ahead" {
            0..1_i64 << (bits + 1)
        } else {
            -(1_i64 << bits)..1 << bits
        };
        if offset % 2 != 0 || !range.contains(&offset.into()) {
            return Err(format!("{target:#x} is out of reach"));
        }
        self.set(field, (offset >> 1) as u32 & ((1 << bits) - 1))?;
        if field == "far" {
            // Two bits are held as their difference from the sign (§A7.7.12).
            let sign = !get(self.row, self.op, "S") & 1;
            for bit in ["J1", "J2"] {
                self.op ^= sign << self::field(self.row, bit).expect("a field").low;
            }
        }
        Ok(())
    }
}

/// The virtual field that holds the distance of a branch, and how many bits it has.
fn reach(row: usize) -> (&'static str, u32) {
    let name = ["imm6", "imm10", "imm5", "imm11", "imm8"]
        .into_iter()
        .find(|name| field(row, name).is_some());
    match name {
        Some("imm6") => ("wide", 20),
        Some("imm10") => ("far", 24),
        Some("imm5") => ("ahead", 6),
        Some("imm11") => ("imm11", 11),
        _ => ("imm8", 8),
    }
}

/// The instruction `op` at the address `at` as text: 16 bits, or 32 if [`decode::is_wide`] says so of its first half. `condition` is that of the IT
/// block in which it stands ([`Block::condition`]). `None` if there is no such instruction.
#[must_use]
pub fn text_of(op: u32, at: u32, condition: Option<u8>) -> Option<String> {
    let row = usize::from(decode::table().row(op));
    let pattern = PATTERNS.get(row)?;
    if fields(row).any(|f| f.name.is_empty() && op >> f.low & f.mask() != f.value) {
        return None; // a bit is not what the manual says it should be
    }
    let is_said = |s: &&Spelling| {
        s.says
            .iter()
            .all(|(name, value)| get(row, op, name) == *value)
    };
    let when =
        |s: &&Spelling| s.when == When::Always || (s.when == When::Inside) == condition.is_some();
    let spelling = SPELLINGS
        .iter()
        .filter(|s| s.row == row)
        .filter(when)
        .find(is_said)?;
    let mut word = spelling.word.clone();
    if pattern.name == "it" {
        let (first, mask) = (get(row, op, "firstcond"), get(row, op, "mask"));
        let count = 3 - mask.trailing_zeros();
        if first == 14 && mask.count_ones() > 1 {
            return None; // the opposite of `al` is no condition
        }
        let letters = (0..count).map(|n| ["t", "e"][((mask >> (3 - n) ^ first) & 1) as usize]);
        word = format!("it{}", letters.collect::<String>());
        return Some(format!("{word} {}", CONDITIONS.get(first as usize)?));
    }
    let mut said = Vec::new();
    for wanted in split(syntax_of(row).1) {
        said.extend(operand_text(row, op, at, wanted)?);
    }
    let operands = said.join(", ");
    let place = word.find('.').unwrap_or(word.len());
    let name = match condition {
        None => "",
        Some(condition) => CONDITIONS.get(usize::from(condition))?,
    };
    if pattern.name != "bkpt" {
        word.insert_str(place, name);
    }
    // `.w` says that the long form is meant. The manual writes it where there is a short one too, and it is needed where the text alone would
    // give another form.
    let compact: String = operands.chars().filter(|c| *c != ' ').collect();
    let ask = Ask {
        word: spelling.word.clone(),
        operands: &compact,
        at,
        place: None,
        condition,
        length: None,
        is_early: false,
    };
    let is_long = || syntax_of(row).0.ends_with(".W") || ask.answer(&plain).map(|a| a.1) != Ok(op);
    if pattern.wide && !word.contains('.') && is_long() {
        word += ".w";
    }
    Some(format!("{word} {operands}").trim_end().into())
}

/// A number as [`text_of`] writes it.
fn plain(text: &str) -> Outcome<u32> {
    let (text, is_below) = text.strip_prefix('-').map_or((text, false), |t| (t, true));
    let value = match text.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16),
        None => text.parse(),
    };
    let value = value.map_err(|_| format!("`{text}` is no number"))?;
    Ok(if is_below {
        value.wrapping_neg()
    } else {
        value
    })
}

/// What an operand is, or nothing if it is left out.
fn operand_text(row: usize, op: u32, at: u32, wanted: &'static str) -> Option<Option<String>> {
    let get = |name| get(row, op, name);
    let pc = at.wrapping_add(4);
    let sign = |is_below: bool| if is_below { "-" } else { "" };
    let text = match wanted {
        "label" => {
            let (field, bits) = reach(row);
            let mut half = get(field);
            if field == "far" && get("S") == 0 {
                half ^= 3 << 21;
            }
            if field != "ahead" {
                half = ((half << (32 - bits)) as i32 >> (32 - bits)) as u32;
            }
            format!("{:#x}", pc.wrapping_add(half << 1))
        }
        "shift" => {
            let by = get("imm5");
            let kind = if self::field(row, "type").is_some() {
                get("type")
            } else {
                2 * if self::field(row, "tb").is_some() {
                    get("tb")
                } else {
                    get("sh")
                }
            };
            match (kind, by) {
                (0, 0) => return Some(None),
                (3, 0) => "rrx".into(),
                (_, 0) => format!("{} #32", SHIFTS[kind as usize]),
                _ => format!("{} #{by}", SHIFTS[kind as usize]),
            }
        }
        "ROR #rotate*8" if get("rotate") == 0 => return Some(None),
        "ROR #rotate*8" => format!("ror #{}", 8 * get("rotate")),
        "SYSm" => {
            let name = SPECIAL.iter().find(|(_, n)| *n == get("SYSm"))?.0;
            let end = match self::field(row, "mask") {
                Some(_) if get("SYSm") <= 3 => {
                    PARTS.iter().find(|(_, bits)| *bits == get("mask"))?.0
                }
                Some(_) if get("mask") != 2 => return None,
                _ => "",
            };
            format!("{name}{end}")
        }
        "if" => match (get("I"), get("F")) {
            (0, 0) => return None,
            (i, f) => format!("{}{}", &"i"[..i as usize], &"f"[..f as usize]),
        },
        "FPSCR" | "APSR_nzcv" | "SP" => wanted.to_lowercase(),
        "#option" => match BARRIERS.iter().find(|(_, n)| *n == get("option")) {
            Some((name, _)) if !matches!(PATTERNS[row].name, "dbg" | "isb") => (*name).into(),
            Some((name, 15)) if PATTERNS[row].name == "isb" => (*name).into(),
            _ => format!("#{}", get("option")),
        },
        "#const" => format!("#{}", expanded(get("imm12"))?),
        "#imm" => format!("#{:?}", fraction_of(get("imm"))),
        "#0" | "#0.0" => wanted.into(),
        "#sat+1" => format!("#{}", get("sat") + 1),
        "#widthm1+1" if get("lsb") + get("widthm1") > 31 => return None,
        "#widthm1+1" => format!("#{}", get("widthm1") + 1),
        "#msb-lsb+1" => format!(
            "#{}",
            (get("msb") + 1)
                .checked_sub(get("lsb"))
                .filter(|n| *n > 0)?
        ),
        "#places" => format!("#{}", (16_u32 << get("word")).checked_sub(get("places"))?),
        "#imm5"
            if get("imm5") == 0
                && ["LSR", "ASR"]
                    .iter()
                    .any(|w| PATTERNS[row].syntax.starts_with(w)) =>
        {
            "#32".into()
        }
        _ if wanted.starts_with('[') => return memory_text(row, op, at, wanted).map(Some),
        "{S list}" | "{D list}" => {
            let (letter, first, count) = match wanted {
                "{S list}" => ("s", get("Sd"), get("imm8")),
                _ if get("imm8") % 2 != 0 => return None,
                _ => ("d", get("Dd"), get("imm8") / 2),
            };
            let room = if letter == "s" { 32 } else { 16 };
            let last = (first + count)
                .checked_sub(1)
                .filter(|last| (first..room).contains(last))?;
            match count {
                1 => format!("{{{letter}{first}}}"),
                _ => format!("{{{letter}{first}-{letter}{last}}}"),
            }
        }
        "{Rt}" => format!("{{{}}}", name_of(get("Rt"))),
        _ if wanted.starts_with('{') => {
            let has = |name, number: u32| self::field(row, name).map_or(0, |_| get(name) << number);
            let list = get("list") | has("M", 14) | has("P", 15);
            let names: Vec<_> = (0..16)
                .filter(|n| list >> n & 1 != 0)
                .map(name_of)
                .collect();
            if names.is_empty() || PATTERNS[row].wide && names.len() < 2 {
                return None;
            }
            format!("{{{}}}", names.join(", "))
        }
        _ if wanted.starts_with("PC") => {
            let (field, step) = wanted[wanted.find("imm")?..]
                .split_once('*')
                .unwrap_or((&wanted[wanted.find("imm")?..], "1"));
            let by = get(field) * step.parse::<u32>().ok()?;
            let is_below =
                wanted.starts_with("PC-") || wanted.starts_with("PC+/-") && get("U") == 0;
            match (is_below, by) {
                (true, 0) => "[pc, #-0]".into(),
                (true, _) => format!("{:#x}", (pc & !3).wrapping_sub(by)),
                (false, _) => format!("{:#x}", (pc & !3).wrapping_add(by)),
            }
        }
        _ if wanted.starts_with('#') => {
            let inner = &wanted[1..];
            let is_below = inner.starts_with('-') || inner.starts_with("+/-") && get("U") == 0;
            let inner = inner.trim_start_matches(['+', '/', '-']);
            let (field, step) = inner.split_once('*').unwrap_or((inner, "1"));
            format!(
                "#{}{}",
                sign(is_below),
                get(field) * step.parse::<u32>().ok()?
            )
        }
        _ => {
            let field = wanted.trim_end_matches("{!}").trim_end_matches('!');
            let is_back = match PATTERNS[row].name {
                "ldm-1" => get("list") >> get("Rn") & 1 == 0,
                _ if wanted.ends_with("{!}") => get("W") == 1,
                _ => wanted.ends_with('!'),
            };
            let name = match (field.strip_suffix("[H]"), field.as_bytes()[0]) {
                (Some(field), _) => format!("d{}[{}]", get(field), get("H")),
                (_, b'S') if field == "Sm1" => {
                    format!("s{}", Some(get("Sm") + 1).filter(|n| *n < 32)?)
                }
                (_, b'S') => format!("s{}", get(field)),
                (_, b'D') => format!("d{}", get(field)),
                _ => name_of(get(field)),
            };
            if self::field(row, "Rm2").is_some() && get("Rm2") != get("Rm") {
                return None;
            }
            format!("{name}{}", if is_back { "!" } else { "" })
        }
    };
    Some(Some(text))
}

fn memory_text(row: usize, op: u32, at: u32, wanted: &'static str) -> Option<String> {
    let inner = wanted.trim_end_matches('!').trim_matches(['[', ']']);
    if inner.starts_with("PC") {
        return operand_text(row, op, at, "PC+imm8*4")?;
    }
    let mut pieces = Vec::new();
    for wanted in split(inner) {
        pieces.push(match wanted {
            "LSL #imm2" if get(row, op, "imm2") == 0 => continue,
            "LSL #imm2" => format!("lsl #{}", get(row, op, "imm2")),
            _ => operand_text(row, op, at, wanted)??,
        });
    }
    if PATTERNS[row].name == "tbb" && get(row, op, "H") == 1 {
        pieces.push("lsl #1".into());
    }
    if wanted.contains("imm") && pieces.last().is_some_and(|last| last == "#0") {
        pieces.pop();
    }
    if !wanted.ends_with('!') {
        return Some(format!("[{}]", pieces.join(", ")));
    }
    pieces.resize(2, "#0".into());
    match get(row, op, "P") {
        0 => Some(format!("[{}], {}", pieces[0], pieces[1])),
        _ => Some(format!("[{}]!", pieces.join(", "))),
    }
}

/// The number that twelve bits of a constant mean (`ThumbExpandImm`, §A5.3.2), if they mean one.
fn expanded(bits: u32) -> Option<u32> {
    let low = bits & 0xFF;
    match bits >> 8 {
        0 => Some(low),
        _ if bits >> 10 != 0 => Some((0x80 | bits & 0x7F).rotate_right(bits >> 7)),
        _ if low == 0 => None,
        1 => Some(low * 0x0001_0001),
        2 => Some(low * 0x0100_0100),
        _ => Some(low * 0x0101_0101),
    }
}

/// The twelve bits for a number.
fn constant(value: u32) -> Option<u32> {
    let low = value & 0xFF;
    let high = value >> 8 & 0xFF;
    let plain = [low, 1 << 8 | low, 2 << 8 | high, 3 << 8 | low];
    let turned = (8..32).map(|by| by << 7 | value.rotate_left(by) & 0x7F);
    let mut all = plain.into_iter().chain(turned);
    all.find(|bits| expanded(*bits) == Some(value))
}

/// The number that eight bits mean in the floating-point unit (`VFPExpandImm`, §A6.4.1).
fn fraction_of(bits: u32) -> f32 {
    let exponent = if bits & 0x40 == 0 {
        0x4000_0000
    } else {
        0x3E00_0000
    };
    f32::from_bits(bits >> 7 << 31 | exponent | (bits & 0x3F) << 19)
}

fn is_shift(text: &str) -> bool {
    let text = text.to_lowercase();
    text == "rrx"
        || SHIFTS
            .iter()
            .any(|name| text.strip_prefix(name).is_some_and(|t| t.starts_with('#')))
}

fn name_of(register: u32) -> String {
    let named = NAMED.iter().find(|(_, n)| *n == register);
    named.map_or_else(|| format!("r{register}"), |(name, _)| (*name).into())
}

/// The number of a register, by its name in small letters.
fn register(name: &str) -> Option<u32> {
    let named = NAMED.iter().find(|(n, _)| *n == name).map(|(_, n)| *n);
    named.or_else(|| semulith_asm::numbered(name, 'r', 16))
}

fn single(name: &str) -> Option<u32> {
    semulith_asm::numbered(name, 's', 32)
}

fn double(name: &str) -> Option<u32> {
    semulith_asm::numbered(name, 'd', 16)
}

/// The mnemonic of a row, and the form of its operands.
fn syntax_of(row: usize) -> (&'static str, &'static str) {
    let syntax = PATTERNS[row].syntax;
    syntax.split_once(' ').unwrap_or((syntax, ""))
}

/// In bytes.
fn length_of(row: usize) -> usize {
    if PATTERNS[row].wide {
        4
    } else {
        2
    }
}

/// A part of a diagram: a field, or bits without a name and their value.
#[derive(Clone, Copy, Debug)]
struct Field {
    name: &'static str,
    low: u32,
    bits: u32,
    value: u32,
}

impl Field {
    fn mask(self) -> u32 {
        (1 << self.bits) - 1
    }
}

/// The parts of a row's diagram, from the highest bit down.
fn fields(row: usize) -> impl Iterator<Item = Field> {
    let mut low = 8 * length_of(row) as u32;
    let parts = PATTERNS[row].diagram.split_whitespace();
    parts.filter(|part| *part != "/").map(move |part| {
        let (name, bits, value) = match part.split_once(':') {
            Some((name, bits)) => (name, bits.parse().expect("a width"), 0),
            None => {
                let bits = part.bytes().filter(|c| matches!(c, b'0' | b'1'));
                let (bits, value) = bits.fold((0, 0), |(n, value), c| {
                    (n + 1, value << 1 | u32::from(c == b'1'))
                });
                ("", bits, value)
            }
        };
        low -= bits;
        Field {
            name,
            low,
            bits,
            value,
        }
    })
}

fn field(row: usize, name: &str) -> Option<Field> {
    fields(row).find(|f| f.name == name)
}

/// The fields that hold a value together, the highest bits first. Most are one field; the others stand in several places of the diagram.
fn parts(row: usize, name: &str) -> Vec<Field> {
    let names: &[&str] = match name {
        "Sd" => &["Vd", "D"],
        "Sn" => &["Vn", "N"],
        "Sm" => &["Vm", "M"],
        "Dd" => &["D", "Vd"],
        "Dn" => &["Vn"],
        "Dm" => &["Vm"],
        "imm" => &["imm4H", "imm4L"],
        "places" => &["imm4", "i"],
        "wide" => &["S", "J2", "J1", "imm6", "imm11"],
        "far" => &["S", "J1", "J2", "imm10", "imm11"],
        "ahead" => &["i", "imm5"],
        "imm16" if field(row, "imm12").is_some() => &["imm4", "imm12"],
        "imm16" => &["imm4", "i", "imm3", "imm8"],
        "imm12" if field(row, "imm12").is_none() => &["i", "imm3", "imm8"],
        "imm5" | "lsb" if field(row, "imm3").is_some() => &["imm3", "imm2"],
        // A register whose highest bit stands apart.
        "Rdn" => &["DN", "Rdn"],
        "Rdm" => &["DM", "Rdm"],
        "Rn" if !PATTERNS[row].wide => &["N", "Rn"],
        "Rd" if !PATTERNS[row].wide => &["D", "Rd"],
        _ => return field(row, name).into_iter().collect(),
    };
    names.iter().filter_map(|name| field(row, name)).collect()
}

fn get_bits(row: usize, name: &str) -> u32 {
    parts(row, name).iter().map(|f| f.bits).sum()
}

/// What a field of the instruction holds.
fn get(row: usize, op: u32, name: &str) -> u32 {
    let all = parts(row, name);
    all.iter()
        .fold(0, |value, f| value << f.bits | op >> f.low & f.mask())
}

/// The operands, between the commas that stand in no brackets.
fn split(operands: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let (mut start, mut depth) = (0, 0);
    for (at, c) in operands.char_indices() {
        match c {
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                found.push(&operands[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    found.extend((!operands.is_empty()).then(|| &operands[start..]));
    found
}

#[cfg(test)]
mod tests;
