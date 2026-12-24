//! Reading a dossier's expectation files, for the device tests. Their values were derived from
//! the datasheets before any model existed. Only the stimulus, prose there, is written in Rust.

/// A register an expectation names, and what it says of the value.
pub(crate) type Pinned<'a> = (&'a str, &'a str);

/// Every step of `file` in order, each with the registers it pins. A step that pins nothing
/// does so on purpose.
pub(crate) fn steps(file: &str) -> Vec<Vec<Pinned<'_>>> {
    let mut steps = Vec::new();
    for text in file.split("(step (n ").skip(1) {
        let number = steps.len() + 1;
        assert!(
            text.starts_with(&format!("{number})")),
            "steps count from 1"
        );
        steps.push(text.split("(write (reg \"").skip(1).map(pinned).collect());
    }
    steps
}

/// The register and the value at the start of `text`, which follows a `(write (reg "`.
fn pinned(text: &str) -> Pinned<'_> {
    let mut parts = text.split('"');
    let register = parts.next().unwrap();
    assert_eq!(parts.next(), Some(") (value "));
    (register, parts.next().unwrap())
}

/// The mask and bits a value pins: a whole word (`0x...`), or a list of `bitN=V` and
/// `bits [H:L] = V`. A field's `V` is printed as the word that holds it.
pub(crate) fn pins(value: &str) -> (u32, u32) {
    let number = |text: &str| match text.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).unwrap(),
        None => text.parse().unwrap(),
    };
    if value.starts_with("0x") {
        return (u32::MAX, number(value));
    }
    let (mut mask, mut bits) = (0, 0);
    for part in value.split("; ") {
        if let Some((range, value)) = part
            .strip_prefix("bits [")
            .and_then(|rest| rest.split_once("] = "))
        {
            let (high, low) = range.split_once(':').unwrap();
            let (high, low): (u32, u32) = (high.parse().unwrap(), low.parse().unwrap());
            let field = (u32::MAX >> (31 - high)) & (u32::MAX << low);
            mask |= field;
            bits |= number(value) & field;
        } else if let Some((bit, value)) = part
            .strip_prefix("bit")
            .and_then(|rest| rest.split_once('='))
        {
            let bit: u32 = bit.parse().unwrap();
            mask |= 1 << bit;
            bits |= number(&value[..1]) << bit;
        }
    }
    assert_ne!(mask, 0, "a named register with no pinned bit: {value}");
    (mask, bits)
}
