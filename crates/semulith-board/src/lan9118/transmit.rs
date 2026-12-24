//! The transmit data FIFO: what the host writes to it, and the packets that makes (§3.12).
use super::frame;
use std::collections::VecDeque;

/// Command A bit 31: raise `TX_IOC` when this buffer is loaded.
const ON_COMPLETION: u32 = 1 << 31;
/// Command A bit 13: this buffer is the packet's first.
const FIRST: u32 = 1 << 13;
/// Command A bit 12: this buffer is the packet's last.
const LAST: u32 = 1 << 12;
/// Command B bit 13: the MAC adds no check sequence.
const NO_CHECK: u32 = 1 << 13;
/// Command B bit 12: the MAC does not fill a short frame.
const NO_FILL: u32 = 1 << 12;
/// The buffer size in command A, and the packet length in command B.
const LENGTH: u32 = 0x7FF;
/// The bits of command A that Table 3-11 reserves.
const RESERVED_A: u32 = 0x7CE0_C800;
/// The bits of command B that Table 3-12 reserves.
const RESERVED_B: u32 = 0x0000_C800;
/// The most space one packet's data may take in the MAC interface layer (§3.12.3.1).
const LARGEST: u32 = 2036;

/// What one write to the FIFO caused, for the interrupt status and the notes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Loaded {
    /// The FIFO had no room, and the word is lost.
    pub overrun: bool,
    /// The commands of a packet contradict each other or its data (§3.12.7).
    pub contradiction: bool,
    /// A buffer that asked for it is loaded whole.
    pub completion: bool,
    /// A packet that cannot be sent as written is loaded whole.
    pub unsendable: bool,
    /// The word set a bit its table reserves.
    pub reserved: bool,
}

/// One packet in the FIFO, whole or still being written.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Packet {
    /// The command B of its first buffer.
    command: u32,
    bytes: Vec<u8>,
    /// Bytes of the FIFO it takes.
    space: u32,
    /// Bytes of its data alone, in whole words.
    data: u32,
    sendable: bool,
}

/// The buffer the host is writing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Buffer {
    command: u32,
    /// Words of offset, data and end padding the host still owes.
    owed: u32,
    /// The next word's distance from the start of the buffer, in bytes.
    at: u32,
}

impl Buffer {
    /// The payload's first byte and the one after its last, from the start of the buffer.
    fn payload(self) -> (u32, u32) {
        let start = (self.command >> 16) & 31;
        (start, start + (self.command & LENGTH))
    }
}

/// What the next word written to the FIFO is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    CommandA,
    CommandB(u32),
    Data(Buffer),
}

/// The FIFO and the packets it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Queue {
    whole: VecDeque<Packet>,
    open: Option<Packet>,
    next: Next,
}

/// A packet as it leaves the FIFO: what goes on the wire, and the tag its status carries.
pub(super) struct Departure {
    pub tag: u32,
    pub frame: Vec<u8>,
}

impl Queue {
    /// An empty FIFO that expects a command.
    pub fn new() -> Self {
        Self {
            whole: VecDeque::new(),
            open: None,
            next: Next::CommandA,
        }
    }

    /// Bytes of the FIFO in use: every command A, each packet's first command B, and each word
    /// that carries payload (§3.12.5).
    pub fn used(&self) -> u32 {
        self.whole.iter().chain(&self.open).map(|p| p.space).sum()
    }

    /// Whether the next word is a buffer's command A.
    #[cfg(test)]
    pub fn expects_a_buffer(&self) -> bool {
        self.next == Next::CommandA
    }

    /// The host writes `word`, with `free` bytes of the FIFO unused.
    pub fn write(&mut self, word: u32, free: u32) -> Loaded {
        let mut loaded = Loaded::default();
        let stored = match self.next {
            Next::CommandA => true,
            Next::CommandB(first) => first & FIRST != 0,
            Next::Data(buffer) => {
                let (start, end) = buffer.payload();
                buffer.at + 4 > start && buffer.at < end
            }
        };
        if stored && free < 4 {
            loaded.overrun = true;
            return loaded;
        }
        match self.next {
            Next::CommandA => {
                loaded.reserved = word & RESERVED_A != 0 || (word >> 24) & 3 == 3;
                self.command_a(word, &mut loaded);
                self.next = Next::CommandB(word);
            }
            Next::CommandB(first) => {
                loaded.reserved = word & RESERVED_B != 0;
                self.command_b(first, word, &mut loaded);
            }
            Next::Data(buffer) => self.data(buffer, word, stored, &mut loaded),
        }
        loaded
    }

    /// The next whole packet leaves. `None` when there is none, `Some(None)` when it leaves
    /// nothing on the wire because it could not be sent as written.
    pub fn depart(&mut self) -> Option<Option<Departure>> {
        let packet = self.whole.pop_front()?;
        Some(packet.sendable.then(|| Departure {
            tag: packet.command >> 16,
            frame: frame::sent(
                packet.bytes,
                packet.command & NO_FILL == 0,
                packet.command & NO_CHECK == 0,
            ),
        }))
    }

    /// Command A starts a packet or continues the open one, and takes its word of space.
    fn command_a(&mut self, word: u32, loaded: &mut Loaded) {
        let first = word & FIRST != 0;
        if first && self.open.is_some() {
            // The open packet never got its last buffer, so its length cannot be right.
            self.close(true, loaded);
        }
        let packet = self.open.get_or_insert(Packet {
            command: 0,
            bytes: Vec::new(),
            space: 0,
            data: 0,
            sendable: first,
        });
        packet.space += 4;
    }

    /// Command B is kept from the first buffer, and compared in every other one.
    fn command_b(&mut self, first: u32, word: u32, loaded: &mut Loaded) {
        if let Some(packet) = &mut self.open {
            if first & FIRST != 0 {
                packet.command = word;
                packet.space += 4;
            } else if packet.command != word {
                packet.sendable = false;
                loaded.contradiction = true;
            }
            let middle = first & (FIRST | LAST) == 0;
            packet.sendable &= !(middle && first & LENGTH < 4);
        }
        let mut buffer = Buffer {
            command: first,
            owed: 0,
            at: 0,
        };
        // The host's last transfer ends on a 4, 16 or 32-byte boundary counted from the
        // buffer's first word (§3.12.3, and the end padding of Example 1).
        let boundary = match (first >> 24) & 3 {
            1 => 4,
            2 => 8,
            _ => 1,
        };
        buffer.owed = buffer.payload().1.div_ceil(4).next_multiple_of(boundary);
        self.advance(buffer, loaded);
    }

    /// One word of a buffer: its payload bytes join the packet, the rest is dropped.
    fn data(&mut self, buffer: Buffer, word: u32, stored: bool, loaded: &mut Loaded) {
        let (start, end) = buffer.payload();
        if let Some(packet) = self.open.as_mut().filter(|_| stored) {
            packet.space += 4;
            packet.data += 4;
            let inside = |at: &u32| (start..end).contains(at);
            let bytes = (buffer.at..).zip(word.to_le_bytes());
            packet
                .bytes
                .extend(bytes.filter(|(at, _)| inside(at)).map(|(_, byte)| byte));
        }
        self.advance(
            Buffer {
                owed: buffer.owed - 1,
                at: buffer.at + 4,
                ..buffer
            },
            loaded,
        );
    }

    /// Expect the rest of `buffer`, or end it, and with it the packet when it is the last.
    fn advance(&mut self, buffer: Buffer, loaded: &mut Loaded) {
        if buffer.owed > 0 {
            self.next = Next::Data(buffer);
            return;
        }
        self.next = Next::CommandA;
        loaded.completion = buffer.command & ON_COMPLETION != 0;
        if buffer.command & LAST != 0 {
            self.close(false, loaded);
        }
    }

    /// The open packet is whole. It can be sent if its data is as long as its command says and
    /// fits the MAC interface layer.
    fn close(&mut self, cut_short: bool, loaded: &mut Loaded) {
        if let Some(mut packet) = self.open.take() {
            let length = packet.bytes.len() as u32;
            if cut_short || length != packet.command & LENGTH {
                packet.sendable = false;
                loaded.contradiction = true;
            }
            packet.sendable &= packet.data <= LARGEST;
            loaded.unsendable = !packet.sendable;
            self.whole.push_back(packet);
        }
    }
}
