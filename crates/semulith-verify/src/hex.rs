//! Programs as Intel HEX: lines of hexadecimal digits, as the tools for small microcontrollers write them (`MCU-AVR.4`).
//!
//! A line is `:`, the number of its bytes, an address of 16 bits, a type, the bytes, and a checksum that makes the sum of all bytes 0. A line of
//! type 4 has the upper half of the following addresses, and one of type 2 has what is added to them, in sixteenths. The types 3 and 5 say where
//! a program begins, which nobody here asks for. The line of type 1 is the last one.
//!
//! A file for more than one version of the micro:bit has a section for each ("Universal Hex Format Specification", version 0.4.0, of the maker). A
//! line of type 0A begins a section and names the board, and one of type 0B ends it. The bytes for the first version stand in lines of type 0,
//! which every tool knows, and those for another board in lines of type 0D. Lines of the types 0C and 0E are there for other tools.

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
    read(file, None)
}

/// The same for a file that may have sections for several boards: what is there for the board with this number.
///
/// # Errors
/// Those of [`parse`], and [`Refused`] for a file that has sections, and none for this board.
pub fn parse_for(board: u16, file: &[u8]) -> Result<Vec<(u32, Vec<u8>)>, Refused> {
    read(file, Some(board))
}

fn read(file: &[u8], board: Option<u16>) -> Result<Vec<(u32, Vec<u8>)>, Refused> {
    let mut parts: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut base = 0;
    let mut count = 0;
    // The board whose section this is, and whether there were some, and one of them for ours.
    let mut section = None;
    let (mut has_sections, mut has_ours) = (false, false);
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
            // What is there for another board.
            (0 | 0x0D, _) if section.is_some() && section != board => {}
            (0x0D, _) if section.is_none() => {
                return Err(refused("this is for one board, and no section has begun"));
            }
            (0 | 0x0D, _) => {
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
            (1, []) if has_sections && !has_ours => {
                return Err(refused("the file has sections for other boards only"));
            }
            (1, []) => return Ok(parts),
            (0x0A, [high, low, ..]) if board.is_some() => {
                section = Some(u16::from_be_bytes([*high, *low]));
                has_sections = true;
                has_ours |= section == board;
            }
            (0x0B, _) if has_sections => section = None,
            (0x0C | 0x0E, _) if has_sections => {}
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

    /// A line of this type with these bytes and the right checksum.
    fn line(kind: u8, at: u16, data: &[u8]) -> String {
        let mut bytes = vec![data.len() as u8];
        bytes.extend(at.to_be_bytes());
        bytes.push(kind);
        bytes.extend(data);
        let sum = bytes.iter().fold(0_u8, |sum, byte| sum.wrapping_add(*byte));
        bytes.push(sum.wrapping_neg());
        let digits: String = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
        format!(":{digits}\n")
    }

    /// The example of the format's description, in short: a section for each version of the board.
    fn for_both() -> String {
        let begins = |board: [u8; 2]| {
            line(4, 0, &[0, 0]) + &line(0x0A, 0, &[board[0], board[1], 0xC0, 0xDE])
        };
        let first = begins([0x99, 0])
            + &line(0, 0, &[1, 2])
            + &line(4, 0, &[0x10, 0])
            + &line(0, 0x10C0, &[3]);
        let second = begins([0x99, 3])
            + &line(0x0D, 0, &[4, 5])
            + &line(0x0D, 2, &[6])
            + &line(4, 0, &[0, 3])
            + &line(0x0D, 0x20, &[7]);
        let end = line(0x0C, 0, &[0xFF; 32]) + &line(0x0B, 0, &[0xFF, 0xFF]);
        first + &end + &second + &line(0x0E, 0, &[9]) + &end + LAST
    }

    #[test]
    fn a_file_for_two_boards() {
        assert_eq!(
            line(0x0A, 0, &[0x99, 0, 0xC0, 0xDE]),
            ":0400000A9900C0DEBB\n",
            "as the description has it"
        );
        let file = for_both();
        let of = |board| parse_for(board, file.as_bytes());
        assert_eq!(
            of(0x9900),
            Ok(vec![(0, vec![1, 2]), (0x1000_10C0, vec![3])])
        );
        assert_eq!(
            of(0x9903),
            Ok(vec![(0, vec![4, 5, 6]), (0x3_0020, vec![7])])
        );
        let last = file.lines().count();
        let why = "the file has sections for other boards only";
        assert_eq!(of(0x9904), Err(Refused { line: last, why }));
        // A tool that knows of no boards refuses the first line that is not for it.
        let why = "a line of this type and length is not known";
        assert_eq!(parse(file.as_bytes()), Err(Refused { line: 2, why }));
    }

    /// Sections can be short and take turns, and what stands outside of them is for all.
    #[test]
    fn many_sections() {
        let section = |board: u8, kind: u8, at: u16, byte: u8| {
            line(0x0A, 0, &[0x99, board]) + &line(kind, at, &[byte]) + &line(0x0B, 0, &[])
        };
        let file = section(3, 0x0D, 0, 1)
            + &section(0, 0, 0, 2)
            + &section(3, 0, 1, 3)
            + &section(0, 0x0D, 1, 4)
            + &line(0, 2, &[5])
            + LAST;
        assert_eq!(
            parse_for(0x9903, file.as_bytes()),
            Ok(vec![(0, vec![1, 3, 5])])
        );
        assert_eq!(
            parse_for(0x9900, file.as_bytes()),
            Ok(vec![(0, vec![2, 4, 5])])
        );
    }

    #[test]
    fn what_is_refused_with_sections() {
        let unknown = "a line of this type and length is not known";
        let outside = "this is for one board, and no section has begun";
        let begins = line(0x0A, 0, &[0x99, 3]);
        for (file, line, why) in [
            (line(0x0D, 0, &[1]), 1, outside),
            (
                begins.clone() + &line(0x0B, 0, &[]) + &line(0x0D, 0, &[1]),
                3,
                outside,
            ),
            (line(0x0A, 0, &[0x99]), 1, unknown),
            (line(0x0B, 0, &[]), 1, unknown),
            (line(0x0C, 0, &[]), 1, unknown),
            (line(0x0E, 0, &[]), 1, unknown),
            (begins.clone() + &line(0x0F, 0, &[]), 2, unknown),
            (
                begins + &line(0x0D, 0xFFFF, &[1, 2]),
                2,
                "the line goes over the end of its 64 KiB",
            ),
        ] {
            assert_eq!(
                parse_for(0x9903, file.as_bytes()),
                Err(Refused { line, why }),
                "{file}"
            );
        }
        // A file without sections is for every board.
        let plain = line(0, 0, &[1, 2]) + LAST;
        assert_eq!(
            parse_for(0x9903, plain.as_bytes()),
            Ok(vec![(0, vec![1, 2])])
        );
    }
}
