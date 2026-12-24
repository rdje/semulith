//! The internal PHY, reached through the MAC's `MII_ACC` and `MII_DATA` (§5.5).
//!
//! Its link state is the board's declared scene (`D-BOARD-NIC-LINK-SCENE`): the partner can do
//! everything and negotiates, so the link is up at 100BASE-TX full duplex before the guest's
//! first access. The guest can ask for another speed, and loses the link when it powers the PHY
//! down or offers nothing the partner can do.

/// Basic Control bit 15: reset, self-clearing.
const RESET: u16 = 1 << 15;
/// Basic Control bit 14: what the MAC sends comes back to it.
const LOOPBACK: u16 = 1 << 14;
/// Basic Control bit 13: 100 Mb/s, for a link that is not negotiated.
const FAST: u16 = 1 << 13;
/// Basic Control bit 12: negotiate, and disregard bits 13 and 8.
const NEGOTIATE: u16 = 1 << 12;
/// Basic Control bit 11: all but the management interface is off (§3.10.3.1).
const POWER_DOWN: u16 = 1 << 11;
/// Basic Control bit 9: negotiate again, self-clearing.
const RESTART: u16 = 1 << 9;
/// Basic Control bit 8: full duplex, for a link that is not negotiated.
const FULL: u16 = 1 << 8;
/// Basic Control bit 7: every transmission sees a collision.
const COLLISION_TEST: u16 = 1 << 7;
/// Interrupt Source bit 4: the link went down.
const LINK_DOWN: u16 = 1 << 4;
/// Special Modes as the straps leave them: mode 111, all capable, 100 Mb/s with negotiation, at
/// address 1 (`D-BOARD-NIC-STRAPS`, Table 5-9).
const MODES: u16 = 0x00E1;
/// The abilities of the partner in the declared scene, and the field that names IEEE 802.3.
const PARTNER: u16 = 0x01E1;
/// The four abilities, the best first: what Special Indications says of a link that has it.
const ABILITIES: [(u16, u16); 4] = [
    (1 << 8, 0b110),
    (1 << 7, 0b010),
    (1 << 6, 0b101),
    (1 << 5, 0b001),
];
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
    /// What was advertised when the last negotiation began.
    offered: u16,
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
        Self::strapped(MODES)
    }

    /// The PHY after a reset that finds `modes` in Special Modes, whose bits 7 to 5 choose the
    /// values its other registers start from (Table 5-9).
    fn strapped(modes: u16) -> Self {
        let (control, advertised) = match (modes >> 5) & 7 {
            0b000 => (0, PARTNER),
            0b001 => (FULL, PARTNER),
            0b010 => (FAST, PARTNER),
            0b011 => (FAST | FULL, PARTNER),
            0b100 | 0b101 => (FAST | NEGOTIATE, 0x0081),
            // The reserved mode 110 is taken as 111.
            _ => (FAST | NEGOTIATE, PARTNER),
        };
        Self {
            control,
            advertised,
            offered: advertised,
            mode: 0,
            modes,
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

    /// The address it answers at.
    pub fn address(&self) -> u32 {
        u32::from(self.modes) & 31
    }

    /// The link as Special Indications writes it, or `None` when there is none: the one asked
    /// for, or the best that both sides offered. The partner follows a speed forced on it.
    fn link(&self) -> Option<u16> {
        if !self.is_on() {
            return None;
        }
        if self.control & NEGOTIATE == 0 {
            let speed = if self.control & FAST != 0 {
                0b010
            } else {
                0b001
            };
            return Some(speed | u16::from(self.control & FULL != 0) << 2);
        }
        let common = self.offered & PARTNER;
        let best = ABILITIES.iter().find(|(ability, _)| common & ability != 0);
        best.map(|&(_, indication)| indication)
    }

    /// Whether the PHY has a link, and so a wire.
    pub fn is_linked(&self) -> bool {
        self.link().is_some()
    }

    /// Whether the PHY has a link that both sides agreed on.
    fn has_agreed(&self) -> bool {
        self.is_linked() && self.control & NEGOTIATE != 0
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
        let agreed = u16::from(self.has_agreed());
        Some(match index {
            0 => self.control,
            // Every ability; and whether negotiation is complete and the link up.
            1 => 0x7809 | (agreed << 5) | (u16::from(self.is_linked()) << 2),
            2 => 0x0007,
            3 => 0xC0D1,
            4 => self.advertised,
            5 => PARTNER,
            // The partner of the declared scene negotiates.
            6 => 0x0001,
            // ENERGYON, since the line of the declared scene is live.
            17 => self.mode | (on << 1),
            18 => self.modes,
            27 => self.indications | 0b1011,
            29 => std::mem::take(&mut self.interrupts),
            30 => self.interrupt_mask,
            // Whether negotiation is done, and the speed: without a link, the default (Note 5-4).
            31 => self.special | (agreed << 12) | (self.link().unwrap_or(0b010) << 2),
            _ => return None,
        })
    }

    /// Write `value` to register `index`.
    pub fn write(&mut self, index: u32, value: u16) -> Written {
        // The bits a write changes, and the read-only ones a driver may write back.
        let (register, fields, read_only) = match index {
            0 if value & RESET != 0 => {
                *self = Self {
                    indications: self.indications & RECEIVE_LOCK,
                    ..Self::strapped(self.modes)
                };
                return Written::Defined;
            }
            // Powered up again, the PHY resets itself, and nothing else of the write is kept.
            // This is not the reset of bit 15, the only one that spares the bits marked NASR.
            0 if value & POWER_DOWN == 0 && !self.is_on() => {
                *self = Self::new();
                return Written::Defined;
            }
            0 => {
                let fields = LOOPBACK | FAST | NEGOTIATE | POWER_DOWN | FULL | COLLISION_TEST;
                let was_linked = self.is_linked();
                let begins = value & RESTART != 0 || self.control & NEGOTIATE == 0;
                self.control = value & fields;
                // A negotiation completes at once, on what is advertised when it begins. A link
                // that is not negotiated reads no offer.
                if begins {
                    self.offered = self.advertised;
                }
                if was_linked && !self.is_linked() {
                    self.interrupts |= LINK_DOWN;
                }
                (&mut self.control, fields, RESTART)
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
