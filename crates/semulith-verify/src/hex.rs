//! Programs as Intel HEX: lines of hexadecimal digits, as the tools for small microcontrollers write them (`MCU-AVR.4`).
//!
//! A line is `:`, the number of its bytes, an address of 16 bits, a type, the bytes, and a checksum that makes the sum of all bytes 0. A line of
//! type 4 has the upper half of the following addresses, and one of type 2 has what is added to them, in sixteenths. The types 3 and 5 say where
//! a program begins, which nobody here asks for. The line of type 1 is the last one.

/// Why a file was refused, and in which line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The line, counted from 1.
    pub line: usize,
    /// Why.
    pub why: &'static str,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.why)
    }
}

/// Whether a file looks like one of this kind.
#[must_use]
pub fn is_hex(file: &[u8]) -> bool {
    file.first() == Some(&b':')
}

/// The bytes of a line, without the checksum.
fn bytes_of(line: &[u8]) -> Result<Vec<u8>, &'static str> {
    let digits = line
        .strip_prefix(b":")
        .ok_or("a line begins with a colon")?;
    let (pairs, []) = digits.as_chunks::<2>() else {
        return Err("a byte has two digits");
    };
    let digit = |c: u8| char::from(c).to_digit(16);
    let mut bytes = Vec::with_capacity(pairs.len());
    for [high, low] in pairs {
        let (Some(high), Some(low)) = (digit(*high), digit(*low)) else {
            return Err("this is no hexadecimal digit");
        };
        bytes.push((high << 4 | low) as u8);
    }
    if bytes
        .first()
        .is_none_or(|count| bytes.len() != usize::from(*count) + 5)
    {
        return Err("the line has another length than it says");
    }
    if bytes.iter().fold(0_u8, |sum, byte| sum.wrapping_add(*byte)) != 0 {
        return Err("the checksum is wrong");
    }
    bytes.pop();
    Ok(bytes)
}

/// The parts of a file, each with its address, in their order.
///
/// # Errors
/// [`Refused`], for a line that is not in its form, and for a file without its last line.
pub fn parse(file: &[u8]) -> Result<Vec<(u32, Vec<u8>)>, Refused> {
    let mut parts: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut base = 0;
    let mut count = 0;
    for (n, line) in file.split(|byte| *byte == b'\n').enumerate() {
        count = n + 1;
        let line = line.trim_ascii();
        if line.is_empty() {
            continue;
        }
        let refused = |why| Refused { line: n + 1, why };
        let bytes = bytes_of(line).map_err(refused)?;
        let at = u32::from(u16::from_be_bytes([bytes[1], bytes[2]]));
        let data = &bytes[4..];
        match (bytes[3], data) {
            (0, _) => {
                if at as usize + data.len() > 1 << 16 {
                    return Err(refused("the line goes over the end of its 64 KiB"));
                }
                let at = base + at;
                match parts.last_mut() {
                    Some((from, part)) if *from as usize + part.len() == at as usize => {
                        part.extend(data)
                    }
                    _ => parts.push((at, data.to_vec())),
                }
            }
            (1, []) => return Ok(parts),
            (2, [high, low]) => base = u32::from(u16::from_be_bytes([*high, *low])) << 4,
            (4, [high, low]) => base = u32::from(u16::from_be_bytes([*high, *low])) << 16,
            (3 | 5, [_, _, _, _]) => {}
            _ => return Err(refused("a line of this type and length is not known")),
        }
    }
    Err(Refused {
        line: count,
        why: "the file ends without its last line, :00000001FF",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAST: &str = ":00000001FF\n";

    #[test]
    fn parts_with_their_addresses() {
        let file = format!(
            ":0400000001020304F2\r\n:02000400AABB95\r\n:01001000CC23\r\n:02000004008179\n{LAST}"
        );
        assert_eq!(
            parse(file.as_bytes()),
            Ok(vec![(0, vec![1, 2, 3, 4, 0xAA, 0xBB]), (0x10, vec![0xCC]),])
        );
        // The upper half of an address, one in sixteenths, and where the program begins.
        let file = format!(":02000004008179\n:0100050011E9\n:020000021000EC\n:0100050022D8\n:0400000500000100F6\n:0400000300000100F8\n{LAST}rubbish behind it");
        assert_eq!(
            parse(file.as_bytes()),
            Ok(vec![(0x81_0005, vec![0x11]), (0x1_0005, vec![0x22])])
        );
        assert!(is_hex(file.as_bytes()) && !is_hex(b"\x7fELF") && !is_hex(b""));
    }

    #[test]
    fn a_line_up_to_the_end_of_its_64_kib() {
        let file = format!(":02FFFE00AABB9C\n{LAST}");
        assert_eq!(parse(file.as_bytes()), Ok(vec![(0xFFFE, vec![0xAA, 0xBB])]));
    }

    #[test]
    fn what_is_refused() {
        for (file, line, why) in [
            (":0400000001020304F3\n", 1, "the checksum is wrong"),
            (":0400000001020304F4\n", 1, "the checksum is wrong"),
            (":\n", 1, "the line has another length than it says"),
            (
                "\n:04000000010203F6\n",
                2,
                "the line has another length than it says",
            ),
            (":0400000001020304F\n", 1, "a byte has two digits"),
            (":04000000010203G4F2\n", 1, "this is no hexadecimal digit"),
            ("0400000001020304F2\n", 1, "a line begins with a colon"),
            (":00\n", 1, "the line has another length than it says"),
            (
                ":00000006FA\n",
                1,
                "a line of this type and length is not known",
            ),
            (
                ":0100000400FB\n",
                1,
                "a line of this type and length is not known",
            ),
            (
                ":02FFFF00AABB9B\n",
                1,
                "the line goes over the end of its 64 KiB",
            ),
            (
                ":0400000001020304F2\n",
                2,
                "the file ends without its last line, :00000001FF",
            ),
        ] {
            assert_eq!(parse(file.as_bytes()), Err(Refused { line, why }), "{file}");
        }
        assert_eq!(Refused { line: 3, why: "x" }.to_string(), "line 3: x");
    }
}
