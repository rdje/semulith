//! What is on the wire: Ethernet frames, their check sequence, and the bytes the transmitter adds.

/// The shortest frame, check sequence included.
pub(super) const SHORTEST: usize = 64;
/// Bytes of the check sequence that ends every frame.
pub(super) const CHECK: usize = 4;

/// How a PAUSE frame begins, but for its source at bytes 6 to 11: the reserved group address, the
/// type of a control frame, and the opcode (§3.2.1).
const PAUSE_GROUP: [u8; 6] = [0x01, 0x80, 0xC2, 0x00, 0x00, 0x01];
const PAUSE_KIND: [u8; 4] = [0x88, 0x08, 0x00, 0x01];

/// The whole PAUSE frame by which the station `source` asks for `time` slot times of silence.
pub(super) fn pause(source: [u8; 6], time: u16) -> Vec<u8> {
    let bytes = [&PAUSE_GROUP[..], &source, &PAUSE_KIND, &time.to_be_bytes()].concat();
    sent(bytes, true, true)
}

/// The time a PAUSE frame asks for, or `None` when `frame` is not a valid one.
pub(super) fn pause_time(frame: &[u8]) -> Option<u16> {
    let known =
        frame.get(..6) == Some(&PAUSE_GROUP[..]) && frame.get(12..16) == Some(&PAUSE_KIND[..]);
    let &[high, low] = frame.get(16..18)? else {
        return None;
    };
    (known && frame.len() >= SHORTEST && is_intact(frame)).then(|| u16::from_be_bytes([high, low]))
}

/// The CRC-32 of IEEE 802.3 over `bytes`, as the register holds it before it is complemented.
/// Bit 0 of each byte goes first, and the register shifts towards its low end.
fn remainder(bytes: &[u8]) -> u32 {
    bytes.iter().fold(u32::MAX, |register, &byte| {
        (0..8).fold(register ^ u32::from(byte), |r, _| {
            (r >> 1) ^ (0xEDB8_8320 & (r & 1).wrapping_neg())
        })
    })
}

/// The check sequence of a frame made of `bytes`, in the order it is sent.
pub(super) fn check_sequence(bytes: &[u8]) -> [u8; CHECK] {
    (!remainder(bytes)).to_le_bytes()
}

/// Whether `frame` ends with its own check sequence.
pub(super) fn is_intact(frame: &[u8]) -> bool {
    frame
        .split_last_chunk::<CHECK>()
        .is_some_and(|(bytes, check)| check_sequence(bytes) == *check)
}

/// Where the hash table is indexed for a destination `address`: the upper six bits of the CRC
/// register (§3.4.2). The register is read with the first bit of the division at its top, so
/// that its upper end here is the low end of [`remainder`].
pub(super) fn hash_index(address: &[u8]) -> u32 {
    remainder(address).reverse_bits() >> 26
}

/// The frame a packet of `bytes` becomes on the wire (Table 3-12). A short one is filled with
/// zeros up to 64 bytes and always gets a check sequence, unless `fill` is off. Any other
/// gets one when `check` is on.
pub(super) fn sent(mut bytes: Vec<u8>, fill: bool, check: bool) -> Vec<u8> {
    let whole = bytes.len() + if check { CHECK } else { 0 };
    let short = fill && whole < SHORTEST;
    if short {
        let filled = bytes.len().max(SHORTEST - CHECK);
        bytes.resize(filled, 0);
    }
    if short || check {
        let sequence = check_sequence(&bytes);
        bytes.extend(sequence);
    }
    bytes
}
