//! The internal PHY, reached through the MAC's `MII_ACC` and `MII_DATA` (§5.5).
//!
//! Its link state is the board's declared scene (`D-BOARD-NIC-LINK-SCENE`): up, at 100BASE-TX
//! full duplex, with negotiation complete from before the guest's first access. Only a guest
//! that powers the PHY down loses the link, and it is back when the PHY is.

/// Basic Control bit 15: reset, self-clearing.
const RESET: u16 = 1 << 15;
/// Basic Control bit 14: what the MAC sends comes back to it.
const LOOPBACK: u16 = 1 << 14;
/// Basic Control bit 11: all but the management interface is off (§3.10.3.1).
const POWER_DOWN: u16 = 1 << 11;
/// Basic Control bit 7: every transmission sees a collision.
const COLLISION_TEST: u16 = 1 << 7;
/// Interrupt Source bit 4: the link went down.
const LINK_DOWN: u16 = 1 << 4;
/// Basic Control as the straps leave it: 100 Mb/s, negotiation on (`D-BOARD-NIC-STRAPS`).
const CONTROL: u16 = 0x3000;
/// The abilities advertised under the same straps.
const ADVERTISED: u16 = 0x01E1;
/// Special Modes under the same straps: mode 111, all capable, at address 1 (Table 5-9).
const MODES: u16 = 0x00E1;
/// Mode Control bit 13: switch off while the line is silent (§3.10.3.2). The line of the declared
/// scene never is.
const ENERGY_DETECT: u16 = 1 << 13;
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
    interrupts: u16,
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
            interrupts: 0,
            interrupt_mask: 0,
            special: 1 << 6,
        }
    }

    /// Whether the PHY returns what the MAC sends instead of sending it.
    pub fn is_looped(&self) -> bool {
        self.control & LOOPBACK != 0
    }

    /// Whether the PHY runs, and with it the clocks the MAC sends and receives by.
    pub fn is_on(&self) -> bool {
        self.control & POWER_DOWN == 0
    }

    /// Whether the PHY watches the line for a signal, and so finds the one of the declared scene.
    pub fn detects_energy(&self) -> bool {
        self.is_on() && self.mode & ENERGY_DETECT != 0
    }

    /// Whether the PHY reports a collision for every packet the MAC sends.
    pub fn collides(&self) -> bool {
        self.control & COLLISION_TEST != 0
    }

    /// Whether an interrupt source is set that its mask lets through.
    pub fn interrupts(&self) -> bool {
        self.interrupts & self.interrupt_mask != 0
    }

    /// Register `index`, or `None` when the manual names none there. A read of the interrupt
    /// sources clears them.
    pub fn read(&mut self, index: u32) -> Option<u16> {
        let on = u16::from(self.is_on());
        Some(match index {
            0 => self.control,
            // Every ability; and while the PHY runs, negotiation complete and link up.
            1 => 0x7809 | (on << 5) | (on << 2),
            2 => 0x0007,
            3 => 0xC0D1,
            4 => self.advertised,
            5 => 0x01E1,
            // The partner of the declared scene negotiates.
            6 => 0x0001,
            // ENERGYON, since the line of the declared scene is live.
            17 => self.mode | (on << 1),
            18 => self.modes,
            27 => self.indications | 0b1011,
            29 => std::mem::take(&mut self.interrupts),
            30 => self.interrupt_mask,
            // Negotiation done, at 100BASE-TX full duplex.
            31 => self.special | (on << 12) | (0b110 << 2),
            _ => return None,
        })
    }

    /// Write `value` to register `index`.
    pub fn write(&mut self, index: u32, value: u16) -> Written {
        // The bits a write changes, and the read-only ones a driver may write back.
        let (register, fields, read_only) = match index {
            0 if value & RESET != 0 => {
                *self = Self {
                    modes: self.modes,
                    indications: self.indications & RECEIVE_LOCK,
                    ..Self::new()
                };
                return Written::Defined;
            }
            // Powered up again, the PHY resets itself, and nothing else of the write is kept.
            // This is not the reset of bit 15, the only one that spares the bits marked NASR.
            0 if value & POWER_DOWN == 0 && !self.is_on() => {
                *self = Self::new();
                return Written::Defined;
            }
            // A restart of the negotiation (bit 9) completes at once, in the same scene.
            0 => {
                if value & POWER_DOWN != 0 && self.is_on() {
                    self.interrupts |= LINK_DOWN;
                }
                let fields = LOOPBACK | 0x3100 | POWER_DOWN | COLLISION_TEST;
                (&mut self.control, fields, 1 << 9)
            }
            4 => (&mut self.advertised, 0x2DFF, 0),
            17 => (&mut self.mode, ENERGY_DETECT, 1 << 1),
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
