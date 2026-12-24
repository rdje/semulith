//! The internal PHY, reached through the MAC's `MII_ACC` and `MII_DATA` (§5.5).
//!
//! Its link state is the board's declared scene (`D-BOARD-NIC-LINK-SCENE`): up, at 100BASE-TX
//! full duplex, with negotiation complete from before the guest's first access. Nothing the
//! guest does changes the scene, so no status bit latches and no PHY interrupt is raised.

/// Basic Control bit 15: reset, self-clearing.
const RESET: u16 = 1 << 15;
/// Basic Control bit 14: what the MAC sends comes back to it.
const LOOPBACK: u16 = 1 << 14;
/// Basic Control bits that need a function this model lacks: power down and the collision test.
const NOT_MODELLED: u16 = (1 << 11) | (1 << 7);
/// Basic Control as the straps leave it: 100 Mb/s, negotiation on (`D-BOARD-NIC-STRAPS`).
const CONTROL: u16 = 0x3000;
/// The abilities advertised under the same straps.
const ADVERTISED: u16 = 0x01E1;
/// Special Modes under the same straps: mode 111, all capable, at address 1 (Table 5-9).
const MODES: u16 = 0x00E1;
/// Special Indications bit 10, which a reset through Basic Control keeps.
const RECEIVE_LOCK: u16 = 1 << 10;

/// The registers a guest can change. The others are constants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Phy {
    control: u16,
    advertised: u16,
    mode: u16,
    modes: u16,
    indications: u16,
    interrupt_mask: u16,
    special: u16,
}

/// How the PHY took a write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Written {
    /// Every bit set was one its table defines.
    Defined,
    /// A bit no table defines was set, and ignored; or the index names no register.
    Undefined,
    /// The write asks for a function this model does not have. Nothing changed.
    NotModelled,
}

impl Phy {
    /// The PHY after a hardware reset, or one through `PMT_CTRL`.
    pub fn new() -> Self {
        Self {
            control: CONTROL,
            advertised: ADVERTISED,
            mode: 0,
            modes: MODES,
            indications: 0,
            interrupt_mask: 0,
            special: 1 << 6,
        }
    }

    /// Whether the PHY returns what the MAC sends instead of sending it.
    pub fn is_looped(&self) -> bool {
        self.control & LOOPBACK != 0
    }

    /// Register `index`, or `None` when the manual names none there.
    pub fn read(&self, index: u32) -> Option<u16> {
        Some(match index {
            0 => self.control,
            // Every ability, negotiation complete, link up.
            1 => 0x782D,
            2 => 0x0007,
            3 => 0xC0D1,
            4 => self.advertised,
            5 => 0x01E1,
            // The partner of the declared scene negotiates.
            6 => 0x0001,
            // ENERGYON, since the line of the declared scene is live.
            17 => self.mode | (1 << 1),
            18 => self.modes,
            27 => self.indications | 0b1011,
            29 => 0,
            30 => self.interrupt_mask,
            // Negotiation done, at 100BASE-TX full duplex.
            31 => self.special | (1 << 12) | (0b110 << 2),
            _ => return None,
        })
    }

    /// Write `value` to register `index`.
    pub fn write(&mut self, index: u32, value: u16) -> Written {
        // The bits a write changes, and the read-only ones a driver may write back.
        let (register, fields, read_only) = match index {
            0 if value & NOT_MODELLED != 0 => return Written::NotModelled,
            0 if value & RESET != 0 => {
                *self = Self {
                    modes: self.modes,
                    indications: self.indications & RECEIVE_LOCK,
                    ..Self::new()
                };
                return Written::Defined;
            }
            // A restart of the negotiation (bit 9) completes at once, in the same scene.
            0 => (&mut self.control, LOOPBACK | 0x3100, 1 << 9),
            4 => (&mut self.advertised, 0x2DFF, 0),
            17 => (&mut self.mode, 1 << 13, 1 << 1),
            18 => (&mut self.modes, 0x00FF, 0),
            27 => (&mut self.indications, RECEIVE_LOCK, 0x001F),
            30 => (&mut self.interrupt_mask, 0x00FF, 0),
            31 => (&mut self.special, 0x0FE0, 0x101C),
            1..=3 | 5 | 6 | 29 => return Written::Defined,
            _ => return Written::Undefined,
        };
        *register = value & fields;
        if value & !(fields | read_only) == 0 {
            Written::Defined
        } else {
            Written::Undefined
        }
    }
}
