//! The privileged-state machinery — `P4-SYSTEM.2` slice (d): trap delivery, `xret`, the
//! CSR permission model, and WPRI/WARL/WLRL legalization, as ENGINE code over DATA.
//!
//! OWN-01 at the type level: this module owns the VOCABULARY (what a discipline or a
//! legalization IS, what trap delivery DOES) exactly once; the DATA — which CSRs exist,
//! which fields they carry, what each field legalizes to — derives from the profile's
//! state document through the generated module (`gen_state.py`), which implements
//! [`PrivilegedHart`]. Register storage and field disciplines come from that descriptor.
//! The engine's field-position constants follow the published register diagrams in the
//! pinned Machine-Level ISA; mode codes follow the Privileged ISA introduction. The
//! constants below name those public locators, including the separate menvcfg.STCE
//! field (RVP-CSR §1.1.1 supplies the CSR address conventions).
//!
//! The instruction-level LEGALITY of the privileged instructions (xRET in a
//! less-privileged mode, WFI under TW, SFENCE.VMA under TVM) is the instructions' own
//! semantics data (`definitions/riscv/system.sem.sexp`) — this module performs the
//! mechanisms; it does not adjudicate them. The CSR ACCESS permission model is uniform
//! and lives here, exactly as `schema/semantics.sexp` declares for `csr-read`/`csr-write`.
//!
//! References below: RVP-MACHINE = the pinned Machine-Level ISA chapter (v1.13),
//! RVP-SUPERVISOR = Supervisor-Level ISA (v1.13), RVP-CSR = the CSR listing chapter,
//! RVP-SSTC = the Sstc chapter, RVP-INTRO = the Privileged ISA introduction — the
//! rv64gc-lab-v0 pinned pages.

/// The current privilege mode of a hart. RVP-INTRO Table 1 assigns U/S/M the codes
/// 0/1/3 (binary 00/01/11); the mode is hart state, not a CSR.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PrivilegeMode {
    /// User mode (code 0).
    U = 0,
    /// Supervisor mode (code 1).
    S = 1,
    /// Machine mode (code 3).
    M = 3,
}

impl PrivilegeMode {
    /// The architectural code (the xPP encoding).
    #[must_use]
    pub fn code(self) -> u64 {
        self as u64
    }
}

/// A field's write discipline — RVP-CSR §1.1.3.1–3's vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldDiscipline {
    /// Reserved Writes Preserve Values, Reads Ignore Values (§1.1.3.1).
    Wpri,
    /// Write/Read Only Legal Values (§1.1.3.2).
    Wlrl,
    /// Write Any Values, Reads Legal Values (§1.1.3.3).
    Warl,
}

/// A field's legal-value rule, lowered from the state document's `(legalize …)` data —
/// the engine applies it; it never guesses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Legalize {
    /// `(any)` — every value is legal.
    Any,
    /// `(read-only V)` — the field holds exactly V; writes do not change it.
    ReadOnly(u64),
    /// `(one-of V …)` — the enumerated set; an illegal write retains the old value (the
    /// WARL laboratory choice, recorded in the state document).
    OneOf(&'static [u64]),
    /// What the field holds after each value that can be written to it: an illegal one always becomes the same legal one, as
    /// version 1.10 of the privileged architecture asks (`MCU-FE310.1`).
    Settles(&'static [u64]),
    /// `(computed)` — the engine selects the field value (mstatus.SD, mip.STIP).
    /// Writes retain it except for mip.STIP in the STCE-clear software view.
    Computed,
}

/// One CSR's metadata: its name, its address, and the register it is a view of (a view
/// declares no storage — sstatus restricts mstatus; the counters shadow theirs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsrMeta {
    /// The architectural name.
    pub name: &'static str,
    /// The 12-bit address.
    pub address: u16,
    /// The register whose storage this one restricts, if any.
    pub view_of: Option<&'static str>,
}

/// One CSR field's legalization row, lowered from the state document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldMeta {
    /// The owning CSR's name.
    pub csr: &'static str,
    /// The field's name.
    pub name: &'static str,
    /// The field's top bit.
    pub bit_hi: u8,
    /// The field's bottom bit.
    pub bit_lo: u8,
    /// The field's discipline (RVP-CSR §1.1.3.1–3).
    pub discipline: FieldDiscipline,
    /// The field's legal-value rule. `None` only on WPRI, whose discipline is the rule.
    pub legalize: Option<Legalize>,
    /// The field's reset value (its declared reset — see the descriptor).
    pub reset: u64,
}

/// A CSR access the permission model refuses — the instruction layer converts this into
/// the illegal-instruction trap (cause 2, xtval the instruction word — the semantics
/// data's rule, `definitions/riscv/zicsr.sem.sexp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IllegalCsrAccess {
    /// The address the access named.
    pub address: u16,
    /// Why it refused, for diagnostics — never read by control flow.
    pub why: &'static str,
}

/// A register that has an address and no row in the table of registers (`MCU-FE310.1`): the upper half of a 64-bit
/// register of a 32-bit hart, or a register that is fixed at zero.
#[derive(Clone, Copy, Debug)]
pub struct CsrOther {
    /// The register's name.
    pub name: &'static str,
    /// Its address.
    pub address: u16,
    /// The register whose bits 63 to 32 it is; `None` for one that is fixed at zero.
    pub high_half_of: Option<&'static str>,
}

/// The state surface the machinery needs. The generated state module implements it; the
/// unit tests exercise the machinery against a fixture hart carrying the same document
/// facts in miniature.
pub trait PrivilegedHart {
    /// The width of an integer register, and of a control register (XLEN and MXLEN, which are the same in every mode here).
    const XLEN: u32 = 64;
    /// The bit of xcause that says "interrupt": the highest one (RVP-MACHINE §2.1.1.15).
    const INTERRUPT: u64 = 1 << (Self::XLEN - 1);
    /// Whether a return to a mode below M clears `mstatus.MPRV`: so since version 1.12 of the privileged architecture
    /// (RVP-PREFACE, changes since 1.11).
    const RETURN_ENDS_MPRV: bool = true;
    /// Whether the hart has regions of protected memory ([`crate::pmp`]).
    const PROTECTS: bool = false;
    /// The granularity of those regions, the architecture's G: the smallest one has 2^(G+2) bytes (RVP-MACHINE §2.1.7.1.1).
    const PMP_GRAIN: u32 = 0;
    /// Whether a region's three rights stand in the order R, W, X from the highest bit, against the architecture's X, W, R:
    /// a fault of one processor (`MCU-RP2350.1`).
    const PMP_RIGHTS_REVERSED: bool = false;
    /// Whether the regions judge the fetch of an instruction as one access. If not, each 16 bits of it are one.
    const PMP_JUDGES_WHOLE_INSTRUCTIONS: bool = false;
    /// Whether `mstatus.MIE` holds interrupts back in the modes below M too. The architecture lets them come there whatever
    /// it holds (RVP-MACHINE §2.1.1.6.1); one processor does not (`MCU-RP2350.1`).
    const MIE_BINDS_EVERY_MODE: bool = false;
    /// Whether `mcountinhibit` can stop the counters. A hart whose bits there are fixed at zero never asks.
    const COUNTERS_STOP: bool = false;
    /// Whether the hart has an interrupt controller of its own ([`crate::xh3irq`]), which [`PrivilegedHart::xh3irq`] gives.
    const HAS_XH3IRQ: bool = false;

    /// The current privilege mode.
    fn mode(&self) -> PrivilegeMode;
    /// Set the current privilege mode (trap delivery and xret).
    fn set_mode(&mut self, mode: PrivilegeMode);
    /// Raw read of CSR storage by index (no permission model, no view resolution).
    fn csr_raw(&self, index: usize) -> u64;
    /// Raw write of CSR storage by index.
    fn csr_write_raw(&mut self, index: usize, value: u64);
    /// The storage index of a csr address, or `None` for an address the profile does
    /// not implement.
    fn csr_index(&self, address: u16) -> Option<usize>;
    /// The profile's CSR metadata table (views included), in descriptor order.
    fn csr_meta(&self) -> &'static [CsrMeta];
    /// The profile's per-field legalization tables.
    fn csr_fields(&self) -> &'static [FieldMeta];
    /// The registers that have an address and no row in [`PrivilegedHart::csr_meta`].
    #[inline]
    fn csr_others(&self) -> &'static [CsrOther] {
        &[]
    }
    /// The registers that keep fewer bits than their storage has: the storage index and the bits kept.
    fn csr_kept(&self) -> &'static [(usize, u64)] {
        &[]
    }
    /// Fields that are zero while another field of their register holds a value: the storage index, the bits of the field
    /// that decides, its value there, and the bits that are zero then.
    fn csr_cleared(&self) -> &'static [(usize, u64, u64, u64)] {
        &[]
    }

    /// The hart's translation lookaside buffer (`P4-SYSTEM.3` decision 2) — hart
    /// state like the mode and the CSR file, owned by the generated state module
    /// because the state document's SEM-08 census declares it (the
    /// `translation-cache` candidate). The cache's own rules live in
    /// `crate::translation`.
    ///
    /// # Panics
    /// On a hart without translation: nothing in its data leads here.
    fn tlb(&mut self) -> &mut crate::translation::Tlb {
        panic!("the hart translates no address, and has no cache of translations")
    }

    /// The interrupt controller that is a part of the hart, where [`PrivilegedHart::HAS_XH3IRQ`] says there is one.
    fn xh3irq(&self) -> &crate::xh3irq::Xh3irq {
        panic!("the hart has no interrupt controller of its own")
    }
    /// The same, to change it.
    fn xh3irq_mut(&mut self) -> &mut crate::xh3irq::Xh3irq {
        panic!("the hart has no interrupt controller of its own")
    }

    /// The hart's LR/SC reservation (`P4-SYSTEM.4` decision 2) — hart state like the
    /// TLB, owned by the generated state module because the state document's SEM-08
    /// census declares it (the `reservation set (LR/SC)` candidate, pre-declared so
    /// the reservation could never be smuggled in silently). The reservation's own
    /// rules live in [`crate::reservation`].
    fn reservation(&mut self) -> &mut crate::reservation::Reservation;

    /// The hart's wait state (`P4-SYSTEM.5` decision 4) — hart state on the same
    /// discipline, owned by the generated state module because the state document's
    /// SEM-08 census declares it (the `hart wait state (ACTIVE/WAITING)` candidate).
    /// The wait's own rules live in [`crate::wait`]; the wake's evaluation lives in
    /// [`crate::interrupts`].
    fn hart_state(&mut self) -> &mut crate::wait::HartState;

    /// What the machine around the hart drives (`P4-SYSTEM.26`): its interrupt lines and its time.
    /// The census's environment-state candidate declares it.
    fn inputs(&self) -> crate::inputs::Inputs;

    /// The hart's floating-point register file (`P4-SYSTEM.7` slice b) — hart state on
    /// the same discipline, owned by the generated state module because the state
    /// document's SEM-08 census declares it (the `floating-point registers f0-f31 and
    /// the fcsr behaviour` candidate). 32 × 64-bit raw storage (FLEN=64, D selected):
    /// NaN-boxing is the instructions' write-side discipline, not the file's, and
    /// observation stays through the x-registers (the leaf's decision 8).
    ///
    /// # Panics
    /// On a hart without floating point: nothing in its data leads here.
    fn fregs(&mut self) -> &mut [u64; 32] {
        panic!("the hart has no floating-point registers")
    }
}

// ---- name-addressed plumbing ----------------------------------------------------------

fn meta_by_name<H: PrivilegedHart>(hart: &H, name: &str) -> Option<&'static CsrMeta> {
    hart.csr_meta().iter().find(|m| m.name == name)
}

/// The storage index a CSR NAME resolves to, through the view relation.
fn index_by_name<H: PrivilegedHart>(hart: &H, name: &str) -> Option<usize> {
    let meta = meta_by_name(hart, name)?;
    let owner = meta.view_of.unwrap_or(name);
    hart.csr_index(meta_by_name(hart, owner)?.address)
}

/// The machine's own read of a CSR's current bits — `csr-state` in the semantics
/// language: no permission model, views resolved, computed fields applied.
#[must_use]
pub fn csr_state<H: PrivilegedHart>(hart: &H, name: &str) -> u64 {
    let Some(meta) = meta_by_name(hart, name) else {
        return 0; // an absent register reads zero — the profile never names it
    };
    // Two registers show what the machine around the hart drives; their tables say what is stored.
    match meta.view_of.unwrap_or(name) {
        _ if name == "time" => return time(hart),
        "mip" => return pending_bits(hart),
        list if list.contains(',') => return compose_view(hart, list),
        _ => {}
    }
    let Some(index) = index_by_name(hart, name) else {
        return 0;
    };
    let mut value = hart.csr_raw(index);
    for f in hart.csr_fields().iter().filter(|f| f.csr == name) {
        if f.legalize == Some(Legalize::Computed) {
            let mask = field_mask(f);
            value = (value & !mask) | (computed(hart, f) & mask);
        }
    }
    value
}

/// The bit mask of one CSR's declared non-WPRI fields — the block a multi-owner view
/// composes from that owner (its WPRI bits are reserved, never view content).
fn owner_block_mask<H: PrivilegedHart>(hart: &H, owner: &str) -> u64 {
    hart.csr_fields()
        .iter()
        .filter(|f| f.csr == owner && f.discipline != FieldDiscipline::Wpri)
        .map(field_mask)
        .fold(0, |a, b| a | b)
}

/// The multi-owner view's read side (P4-SYSTEM.7 slice b, the two-owner fix): the
/// descriptor's comma-separated `view_of` list as the generated mirror carries it,
/// composed as the architecture's concatenation of each owner's field block, low to
/// high in list order — fcsr is fflags[4:0] with frm[2:0] above it (RVI-F §20.1.2's
/// figure). Each owner's block is contiguous in the declarations today; a holed one
/// is descriptor work, not a case to guess.
fn compose_view<H: PrivilegedHart>(hart: &H, list: &str) -> u64 {
    let mut value = 0u64;
    let mut shift = 0u32;
    for owner in list.split(',').map(str::trim) {
        let mask = owner_block_mask(hart, owner);
        let block = (csr_state(hart, owner) & mask) >> mask.trailing_zeros();
        value |= block << shift;
        shift += mask.count_ones();
    }
    value
}

fn field_mask(f: &FieldMeta) -> u64 {
    let width = u64::from(f.bit_hi - f.bit_lo) + 1;
    let bits = if width >= 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    bits << f.bit_lo
}

/// The `(computed)` fields this slice owns. SD is the FS/XS/VS summary (RVP-MACHINE
/// §2.1.1.6.7); STIP selects software mip storage when STCE=0, otherwise the
/// unsigned stimecmp-vs-time comparison (RVP-MACHINE §2.1.1.9/§2.1.1.18).
/// Timer progress is the environment contract's, P4-SYSTEM.5/.9. Any other computed
/// field is generator work: it computes as its stored bits until its owner lands.
fn computed<H: PrivilegedHart>(hart: &H, f: &FieldMeta) -> u64 {
    match (f.csr, f.name) {
        ("mstatus", "SD") | ("sstatus", "SD") => {
            let mstatus = csr_state_raw(hart, "mstatus");
            let fs = (mstatus >> 13) & 0b11; // FS, RVP-MACHINE Figure 7
            let xs = (mstatus >> 15) & 0b11; // XS, RVP-MACHINE Figure 7
            let vs = (mstatus >> 9) & 0b11; // VS, RVP-MACHINE Figure 7
            u64::from(fs == 3 || xs == 3 || vs == 3) << f.bit_lo
        }
        ("mip" | "sip", _) => pending_bits(hart) & field_mask(f),
        _ => hart.csr_raw(index_by_name(hart, f.csr).unwrap_or(0)) & field_mask(f),
    }
}

/// The stored bits of the CSR at `address`; zero where the profile has none. No name is looked up, so
/// the reads that every step makes go through here.
#[inline]
pub(crate) fn stored<H: PrivilegedHart>(hart: &H, address: u16) -> u64 {
    hart.csr_index(address)
        .map_or(0, |index| hart.csr_raw(index))
}

/// The addresses of the registers that every step reads.
pub(crate) mod at {
    pub(crate) const MSTATUS: u16 = 0x300;
    pub(crate) const MIDELEG: u16 = 0x303;
    pub(crate) const MIE: u16 = 0x304;
    pub(crate) const MENVCFG: u16 = 0x30A;
    pub(crate) const MIP: u16 = 0x344;
    pub(crate) const STIMECMP: u16 = 0x14D;
    pub(crate) const SATP: u16 = 0x180;
}

/// `mip` as it reads now: software's bits as stored (no write stores one of the machine's three), the
/// lines a machine drives, and STIP from the comparator while STCE is set.
pub(crate) fn pending_bits<H: PrivilegedHart>(hart: &H) -> u64 {
    use crate::interrupts::{MEI, MSI, MTI, SEI, STI};
    let lines = hart.inputs();
    let mut bits = stored(hart, at::MIP);
    let external = if H::HAS_XH3IRQ {
        hart.xh3irq().asserted(lines.external_lines)
    } else {
        lines.machine_external
    };
    bits |= u64::from(lines.machine_software) << MSI
        | u64::from(lines.machine_timer) << MTI
        | u64::from(external) << MEI
        | u64::from(lines.supervisor_external) << SEI;
    if (stored(hart, at::MENVCFG) >> STCE) & 1 == 1 {
        let reached = time(hart) >= stored(hart, at::STIMECMP);
        bits = (bits & !(1 << STI)) | u64::from(reached) << STI;
    }
    bits
}

/// The instruction `word`, one of the six that access a control register, on a register of the hart's own interrupt
/// controller. `None` if `address` is none of its registers. Machine mode alone reaches them.
pub(crate) fn xh3irq_access<H: PrivilegedHart>(
    hart: &mut H,
    address: u16,
    word: u32,
    source: u32,
) -> Option<Result<u32, IllegalCsrAccess>> {
    use crate::xh3irq::{Change, MEICONTEXT, MEIEA};
    if !H::HAS_XH3IRQ || !(MEIEA..=MEICONTEXT).contains(&address) {
        return None;
    }
    if hart.mode() != PrivilegeMode::M {
        let why = "the access is below the address's privilege level";
        return Some(Err(IllegalCsrAccess { address, why }));
    }
    let (rd, funct3, rs1) = (word >> 7 & 31, word >> 12 & 7, word >> 15 & 31);
    // The three with an immediate have it in the place of the register's number.
    let operand = if funct3 & 4 != 0 { rs1 } else { source };
    let change = match funct3 & 3 {
        1 => Change::Write(operand),
        _ if rs1 == 0 => Change::Nothing,
        2 => Change::Set(operand),
        _ => Change::Clear(operand),
    };
    let reads = funct3 & 3 != 1 || rd != 0;
    let lines = hart.inputs().external_lines;
    let mut mie = stored(hart, at::MIE);
    let old = hart
        .xh3irq_mut()
        .access(address, change, reads, lines, &mut mie)?;
    if let Some(index) = hart.csr_index(at::MIE) {
        hart.csr_write_raw(index, mie);
    }
    Some(Ok(old))
}

/// `time`: the machine's where it drives one, else the hart's own cycle count.
fn time<H: PrivilegedHart>(hart: &H) -> u64 {
    hart.inputs()
        .time
        .unwrap_or_else(|| stored(hart, crate::timekeeping::MCYCLE_ADDRESS))
}

/// Raw storage read by NAME (no computed overlay) — the helper `computed` recurses on.
fn csr_state_raw<H: PrivilegedHart>(hart: &H, name: &str) -> u64 {
    index_by_name(hart, name).map_or(0, |i| hart.csr_raw(i))
}

// ---- the floating-point state gate (RVP-MACHINE §2.1.1.6.7) ------------------------------

/// The mstatus.FS field's low bit (RVP-MACHINE Figure 7): the values are 0 Off,
/// 1 Initial, 2 Clean, 3 Dirty (§2.1.1.6.7's status encoding table).
const FS_LO: u8 = 13;

/// The current value of mstatus.FS, read from raw storage.
pub fn fs<H: PrivilegedHart>(hart: &H) -> u64 {
    (stored(hart, at::MSTATUS) >> FS_LO) & 0b11
}

/// May software touch the floating-point state? RVP-MACHINE §2.1.1.6.7 makes any
/// instruction that reads or writes extension state illegal when its status is Off.
/// The unit enforces this for FP CSRs in `permitted` and for the implemented F/D
/// instructions in their evaluator arms, before their own effects.
pub fn fp_enabled<H: PrivilegedHart>(hart: &H) -> bool {
    fs(hart) != 0
}

/// Mark FP state Dirty. Under RVP-MACHINE §2.1.1.6.7's permitted latitude, this
/// laboratory selects Dirty on every legal explicit f-register or FP-CSR write,
/// including unchanged values; flag accrual calls this only when stored bits change.
/// SD is computed from the status fields, so setting FS suffices. The caller is past
/// the Off gate, and 3 is in the field's declared one-of set.
pub fn mark_fp_dirty<H: PrivilegedHart>(hart: &mut H) {
    let Some(index) = index_by_name(hart, "mstatus") else {
        return; // a profile without mstatus carries no FS — nothing to mark
    };
    let value = hart.csr_raw(index) | (0b11 << FS_LO);
    hart.csr_write_raw(index, value);
}

/// Accrue an FP instruction's exception flags into fflags (NV DZ OF UF NX at bits 4..0):
/// sticky — OR'd in, never cleared by an instruction (RVI-F §20.1.2) — and FS turns Dirty
/// exactly when fflags CHANGES. RVP-MACHINE §2.1.1.6.7 leaves Dirty transitions on
/// unchanged FP contents implementation-defined when FS is Initial or Clean. This
/// laboratory selects unchanged status for unchanged flag accrual; explicit f-register
/// and FP-CSR writes use the conservative policy documented by `mark_fp_dirty`.
/// The caller is past the Off gate.
pub fn accrue_fflags<H: PrivilegedHart>(hart: &mut H, flags: u64) {
    let Some(index) = index_by_name(hart, "fflags") else {
        return; // a profile without fflags accrues nothing
    };
    let old = hart.csr_raw(index);
    let new = old | (flags & 0x1f);
    if new != old {
        hart.csr_write_raw(index, new);
        mark_fp_dirty(hart);
    }
}

// ---- the permission model (RVP-CSR §1.1.1 + the enable gates) --------------------------

/// May an instruction at the current mode perform this access? The uniform model of
/// `schema/semantics.sexp`'s `csr-read`/`csr-write`: the address-map mode bits and the
/// read-only bits (RVP-CSR §1.1.1), the counter-enable gates (RVP-MACHINE §2.1.1.11,
/// RVP-SUPERVISOR §11.1.1.5), TM/STCE on stimecmp (§2.1.1.18, RVP-SSTC 12.1), and TVM on
/// satp in S (§2.1.1.6.6). A refused access is the illegal-instruction case.
pub fn permitted<H: PrivilegedHart>(
    hart: &H,
    address: u16,
    write: bool,
) -> Result<(), IllegalCsrAccess> {
    let refuse = |why: &'static str| Err(IllegalCsrAccess { address, why });
    let named = named(hart, address);
    if named.is_none() {
        return refuse("an address the profile does not implement");
    }
    // The address-map conventions (RVP-CSR §1.1.1): csr[9:8] is the lowest privilege that
    // may access (00 U, 01 S, 11 M; 10 is the hypervisor level — not selected, D-NO-H),
    // and csr[11:10]=0b11 marks read-only.
    let lowest = (address >> 8) & 0b11;
    let required = match lowest {
        0b00 => PrivilegeMode::U,
        0b01 => PrivilegeMode::S,
        _ => PrivilegeMode::M, // 10 (hypervisor/VS) is unimplemented state: refuse below M
    };
    if hart.mode() < required {
        return refuse("the access is below the address's privilege level");
    }
    if write && (address >> 10) & 0b11 == 0b11 {
        return refuse("a write to a read-only address (csr[11:10] = 0b11)");
    }
    // The counters as a lower mode reads them, and their upper halves on a 32-bit hart: the enable bit has the number of
    // the address's low five bits (RVP-MACHINE §2.1.1.11, Figure 17).
    if address & !0x9F == USER_COUNTERS && hart.mode() < PrivilegeMode::M {
        let bit = address & 0x1F;
        if (csr_state_raw(hart, "mcounteren") >> bit) & 1 == 0 {
            return refuse("the counter is gated off by mcounteren below M");
        }
        if hart.mode() == PrivilegeMode::U
            && index_by_name(hart, "scounteren").is_some()
            && (csr_state_raw(hart, "scounteren") >> bit) & 1 == 0
        {
            return refuse("the counter is gated off by scounteren in U");
        }
    }
    let name = match named {
        Some(Named::Row(meta)) => Some(meta.name),
        _ => None,
    };
    match name {
        // mstatus.FS gates the floating-point CSRs in every mode under the
        // Off-state rule, RVP-MACHINE §2.1.1.6.7.
        // P4-SYSTEM.7 slice (b): the pre-slice absence of this arm measured at the
        // probe (all six permitted() calls Ok at FS=Off).
        Some("fflags" | "frm" | "fcsr") if !fp_enabled(hart) => {
            return refuse("mstatus.FS is Off: the FP CSRs are inaccessible");
        }
        // stimecmp: below M, mcounteren.TM gates it and menvcfg.STCE must be set
        // (RVP-SSTC 12.1: "an attempt to access stimecmp in a mode other than M-mode
        // raises an illegal-instruction exception" when STCE=0).
        Some("stimecmp")
            if hart.mode() < PrivilegeMode::M
                && (csr_state_raw(hart, "mcounteren") >> COUNTEREN_TM) & 1 == 0 =>
        {
            return refuse("stimecmp is gated off by mcounteren.TM below M");
        }
        Some("stimecmp")
            if hart.mode() < PrivilegeMode::M
                && (csr_state_raw(hart, "menvcfg") >> STCE) & 1 == 0 =>
        {
            return refuse("stimecmp is disabled by menvcfg.STCE below M");
        }
        // satp in S under TVM=1 (RVP-MACHINE §2.1.1.6.6; M is never gated).
        Some("satp")
            if hart.mode() == PrivilegeMode::S
                && (csr_state_raw(hart, "mstatus") >> TVM) & 1 == 1 =>
        {
            return refuse("satp access is trapped by mstatus.TVM in S");
        }
        _ => {}
    }
    Ok(())
}

fn meta_by_name_addr<H: PrivilegedHart>(hart: &H, address: u16) -> Option<&'static CsrMeta> {
    hart.csr_meta().iter().find(|m| m.address == address)
}

/// What an address names.
#[derive(Clone, Copy)]
enum Named {
    /// A register with a row of its own; a view has one too.
    Row(&'static CsrMeta),
    /// The upper half of this register.
    High(&'static CsrMeta),
    /// A register that is fixed at zero.
    Zero,
}

#[inline]
fn named<H: PrivilegedHart>(hart: &H, address: u16) -> Option<Named> {
    if let Some(meta) = meta_by_name_addr(hart, address) {
        return Some(Named::Row(meta));
    }
    let other = hart.csr_others().iter().find(|o| o.address == address)?;
    match other.high_half_of {
        Some(name) => meta_by_name(hart, name).map(Named::High),
        None => Some(Named::Zero),
    }
}

/// The low half of a value on a 32-bit hart: what a register of it can hold.
#[inline]
const fn low_half<H: PrivilegedHart>(value: u64) -> u64 {
    if H::XLEN == 64 {
        value
    } else {
        value & 0xFFFF_FFFF
    }
}

// ---- reads and writes through the model ------------------------------------------------

/// RVP-MACHINE §2.1.1.9: only delegated interrupts appear in the supervisor
/// pending/enable views; every other bit is read-only zero. This dynamic mask
/// applies after computed fields on reads and preserves hidden owner bits on writes.
fn interrupt_view_mask<H: PrivilegedHart>(hart: &H, name: &str) -> u64 {
    match name {
        "sip" | "sie" => csr_state_raw(hart, "mideleg"),
        _ => u64::MAX,
    }
}

/// An architectural CSR READ (`csr-read`): the permission model, then the value — views
/// resolve to their underlying storage under the view's field mask, and computed fields
/// compute. The address a CSR instruction supplies is 12 bits by construction.
pub fn csr_read<H: PrivilegedHart>(hart: &H, address: u16) -> Result<u64, IllegalCsrAccess> {
    permitted(hart, address, false)?;
    match named(hart, address) {
        Some(Named::Row(meta)) => {
            let value = read_row(hart, meta).map(low_half::<H>)?;
            Ok(if H::PMP_GRAIN > 0 {
                crate::pmp::shown(hart, address, value)
            } else {
                value
            })
        }
        Some(Named::High(meta)) => read_row(hart, meta).map(|v| v >> 32),
        Some(Named::Zero) => Ok(0),
        None => Err(IllegalCsrAccess {
            address,
            why: "unimplemented",
        }),
    }
}

/// The whole register of a row, up to 64 bits, whatever the hart's width.
fn read_row<H: PrivilegedHart>(hart: &H, meta: &'static CsrMeta) -> Result<u64, IllegalCsrAccess> {
    if let Some(list) = meta.view_of {
        if list.contains(',') {
            // The composed view IS the whole register's readable content: the owners'
            // field blocks, concatenated; every other bit is WPRI and reads zero.
            return Ok(compose_view(hart, list));
        }
    }
    if meta.name == "time" {
        return Ok(time(hart));
    }
    let owner = meta.view_of.unwrap_or(meta.name);
    let value = csr_state(hart, owner);
    if meta.view_of.is_some() {
        // A view exposes exactly its own named (non-WPRI) fields; the rest reads zero
        // (RVP-SUPERVISOR §11.1.1.1: the view is the subset). A view declaring NO
        // fields is a full-width shadow of its owner (the counter views' own
        // statements: "a read-only shadow of mcycle" — the subset rule cannot mean
        // "reads zero", or the shadow would never shadow; measured at P4-SYSTEM.5
        // slice a: the mask computed 0 and the counters would have read 0 forever).
        let mask: u64 = {
            let declared: u64 = hart
                .csr_fields()
                .iter()
                .filter(|f| f.csr == meta.name && f.discipline != FieldDiscipline::Wpri)
                .map(field_mask)
                .fold(0, |a, b| a | b);
            if declared == 0 {
                u64::MAX
            } else {
                declared
            }
        };
        let mut viewed = value & mask;
        for f in hart.csr_fields().iter().filter(|f| f.csr == meta.name) {
            if f.legalize == Some(Legalize::Computed) {
                viewed = (viewed & !field_mask(f)) | (computed(hart, f) & field_mask(f));
            }
        }
        Ok(viewed & interrupt_view_mask(hart, meta.name))
    } else {
        Ok(value)
    }
}

/// The value a read-modify-write modifies. It is what [`csr_read`] returns, except for `mip.SEIP`:
/// "only the software-writable SEIP bit participates in the read-modify-write sequence of a CSRRS or
/// CSRRC instruction" (RVP-MACHINE §2.1.1.9), so the controller's signal never becomes software's bit.
pub(crate) fn csr_read_to_modify<H: PrivilegedHart>(
    hart: &H,
    address: u16,
) -> Result<u64, IllegalCsrAccess> {
    let value = csr_read(hart, address)?;
    let external = u64::from(hart.inputs().supervisor_external) << crate::interrupts::SEI;
    Ok(match meta_by_name_addr(hart, address) {
        Some(meta) if meta.name == "mip" => {
            (value & !external) | (stored(hart, at::MIP) & external)
        }
        _ => value,
    })
}

/// An architectural CSR WRITE (`csr-write`): the permission model, then the per-field
/// legalization from the descriptor's tables — WPRI preserves, WARL/WLRL apply their
/// `(legalize …)` rule, computed fields ignore the write. Views write through to the
/// underlying register under the view's fields.
pub fn csr_write<H: PrivilegedHart>(
    hart: &mut H,
    address: u16,
    value: u64,
) -> Result<(), IllegalCsrAccess> {
    permitted(hart, address, true)?;
    let refused = IllegalCsrAccess {
        address,
        why: "unimplemented",
    };
    let (meta, value) = match named(hart, address).ok_or(refused)? {
        Named::Zero => return Ok(()),
        Named::Row(meta) if H::XLEN == 64 => (meta, value),
        // A write of one half leaves the other as it is (RVP-MACHINE §2.1.1.10).
        Named::Row(meta) => {
            let old = csr_state_raw(hart, meta.name);
            (meta, old & !0xFFFF_FFFF | low_half::<H>(value))
        }
        Named::High(meta) => {
            let old = csr_state_raw(hart, meta.name);
            (meta, old & 0xFFFF_FFFF | value << 32)
        }
    };
    let value = if H::PROTECTS {
        let open = crate::pmp::open(hart, meta.address);
        value & open | csr_state_raw(hart, meta.name) & !open
    } else {
        value
    };
    // RVP-SUPERVISOR 11.1.1.11: unsupported satp.MODE ignores the ENTIRE
    // write, including ASID/PPN. Permission checks still precede this rule.
    // The descriptor owns the supported set; field-by-field legalization alone
    // would retain MODE while incorrectly accepting the other fields.
    if meta.name == "satp" {
        for field in hart
            .csr_fields()
            .iter()
            .filter(|f| f.csr == "satp" && f.name == "MODE")
        {
            if let Some(Legalize::OneOf(supported)) = field.legalize {
                let incoming = (value & field_mask(field)) >> field.bit_lo;
                if !supported.contains(&incoming) {
                    return Ok(());
                }
            }
        }
    }
    if let Some(list) = meta.view_of {
        if list.contains(',') {
            // The multi-owner write (P4-SYSTEM.7 slice b) — the composition's inverse:
            // each owner's block of the incoming word legalizes into the owner's own
            // storage under its own table; bits no owner covers are dropped (fcsr's
            // 63:8 are WPRI).
            let mut shift = 0u32;
            for owner in list.split(',').map(str::trim) {
                let mask = owner_block_mask(hart, owner);
                let lo = mask.trailing_zeros();
                let slice = ((value >> shift) & (mask >> lo)) << lo;
                let index = index_by_name(hart, owner).ok_or(IllegalCsrAccess {
                    address,
                    why: "a view whose owner has no storage",
                })?;
                write_legalized(hart, index, owner, slice);
                shift += mask.count_ones();
            }
        } else {
            let owner = list.trim();
            let index = index_by_name(hart, owner).ok_or(IllegalCsrAccess {
                address,
                why: "a view whose owner has no storage",
            })?;
            // A view writes through under the view's OWN table (sstatus's fields judge
            // the write into mstatus's storage).
            write_legalized(hart, index, meta.name, value);
        }
    } else {
        let index = index_by_name(hart, meta.name).ok_or(IllegalCsrAccess {
            address,
            why: "a view whose owner has no storage",
        })?;
        write_legalized(hart, index, meta.name, value);
    }
    // RVP-MACHINE §2.1.1.6.7 permits conservative dirtiness tracking, including
    // unchanged fcsr writes. The laboratory marks every legal FP-CSR write Dirty;
    // SD follows the selected FS state.
    if matches!(meta.name, "fflags" | "frm" | "fcsr") {
        mark_fp_dirty(hart);
    }
    Ok(())
}

/// The per-field legalization write into one CSR's storage — `csr-write`'s lowering:
/// WPRI preserves, WARL/WLRL apply their `(legalize …)` rule. Computed fields retain
/// storage, except mip.STIP when STCE=0 selects its writable software view. A register
/// with NO field table is atomic (a scratch, a tval) — the whole word
/// is writable storage.
fn write_legalized<H: PrivilegedHart>(hart: &mut H, index: usize, table_name: &str, value: u64) {
    let old = hart.csr_raw(index);
    let mut table = hart
        .csr_fields()
        .iter()
        .filter(|f| f.csr == table_name)
        .peekable();
    if table.peek().is_none() {
        let kept = hart.csr_kept().iter().find(|(i, _)| *i == index);
        hart.csr_write_raw(index, value & kept.map_or(u64::MAX, |(_, bits)| *bits));
        return;
    }
    let mut new = old;
    let mut covered = 0u64;
    for f in table {
        let mask = field_mask(f);
        covered |= mask;
        let incoming = (value & mask) >> f.bit_lo;
        let kept = (new & mask) >> f.bit_lo;
        let legal = match f.discipline {
            FieldDiscipline::Wpri => kept, // preserve
            FieldDiscipline::Warl | FieldDiscipline::Wlrl => match f.legalize {
                Some(Legalize::Computed)
                    if (f.csr, f.name) == ("mip", "STIP")
                        && (csr_state_raw(hart, "menvcfg") >> STCE) & 1 == 0 =>
                {
                    incoming
                }
                None | Some(Legalize::Computed) => kept,
                Some(Legalize::Any) => incoming,
                Some(Legalize::ReadOnly(_)) => kept,
                Some(Legalize::Settles(to)) => to[incoming as usize],
                Some(Legalize::OneOf(set)) => {
                    if set.contains(&incoming) {
                        incoming
                    } else {
                        kept // an illegal value retains the old one (the laboratory's WARL)
                    }
                }
            },
        };
        new = (new & !mask) | (legal << f.bit_lo);
    }
    for (at, decides, held, bits) in hart.csr_cleared() {
        if *at == index && new & decides == *held {
            new &= !bits;
        }
    }
    // Bits no field covers: a complete table accounts for every bit (the generator
    // refuses a holed one); anything uncovered is preserved rather than guessed.
    let writable = covered & interrupt_view_mask(hart, table_name);
    hart.csr_write_raw(index, (new & writable) | (old & !writable));
}

// ---- trap delivery and xret -------------------------------------------------------------

/// The mstatus field positions (RVP-MACHINE Figure 7), including xIE/xPIE/xPP
/// per privilege level, MPRV and TVM.
const SIE: u8 = 1;
const SPIE: u8 = 5;
const SPP: u8 = 8;
const MIE: u8 = 3;
const MPIE: u8 = 7;
const MPP_LO: u8 = 11;
const MPRV: u8 = 17;
const TVM: u8 = 20;
/// menvcfg.STCE is bit 63 (RVP-MACHINE Figure 24; RVP-SSTC §12.1).
const STCE: u8 = 63;
/// The counter-enable bit positions (RVP-MACHINE Figure 17).
const COUNTEREN_TM: u8 = 1;
/// The counters as the modes below M read them: 0xC00 to 0xC1F, and 0xC80 to 0xC9F for the upper halves.
const USER_COUNTERS: u16 = 0xC00;

fn take(value: u64, bit: u8) -> u64 {
    (value >> bit) & 1
}

fn put(value: u64, bit: u8, v: u64) -> u64 {
    (value & !(1u64 << bit)) | ((v & 1) << bit)
}

/// Deliver a SYNCHRONOUS trap (`trap-deliver cause tval`; interrupt-caused delivery is
/// P4-SYSTEM.5's): the delegation selection (RVP-MACHINE §2.1.1.8 — medeleg bit `cause`
/// and an origin below M route to the S handler), then for the chosen x: xepc ← the
/// trapping instruction's own address, xcause ← cause, xtval ← tval, the xPIE/xIE/xPP
/// stack update (xPIE ← xIE; xIE ← 0; xPP ← the originating mode — §2.1.1.6.1), and
/// pc ← xtvec (§2.1.1.7, §11.1.1.2 — synchronous delivery uses BASE; the vectored mode
/// is the interrupt case's). Returns the handler's address.
pub fn trap_deliver<H: PrivilegedHart>(hart: &mut H, cause: u64, tval: u64, pc: u64) -> u64 {
    if H::HAS_XH3IRQ {
        hart.xh3irq_mut().other_trap();
    }
    let origin = hart.mode();
    let delegated = origin < PrivilegeMode::M
        && cause < 64
        && (csr_state_raw(hart, "medeleg") >> cause) & 1 == 1;
    let to_s = delegated;
    let (epc, cause_r, tval_r, vec) = if to_s {
        ("sepc", "scause", "stval", "stvec")
    } else {
        ("mepc", "mcause", "mtval", "mtvec")
    };
    for (name, value) in [(epc, pc), (cause_r, cause), (tval_r, tval)] {
        if let Some(index) = index_by_name(hart, name) {
            hart.csr_write_raw(index, value);
        }
    }
    // The xIE/xPIE/xPP stack update — the machine's own writes (architected, never
    // legalization-gated), composed over mstatus's current bits.
    let mut mstatus = csr_state_raw(hart, "mstatus");
    if to_s {
        mstatus = put(mstatus, SPIE, take(mstatus, SIE));
        mstatus = put(mstatus, SIE, 0);
        mstatus = put(mstatus, SPP, u64::from(origin == PrivilegeMode::S));
    } else {
        mstatus = put(mstatus, MPIE, take(mstatus, MIE));
        mstatus = put(mstatus, MIE, 0);
        mstatus = (mstatus & !(0b11u64 << MPP_LO)) | (origin.code() << MPP_LO);
    }
    if let Some(index) = index_by_name(hart, "mstatus") {
        hart.csr_write_raw(index, mstatus);
    }
    hart.set_mode(if to_s {
        PrivilegeMode::S
    } else {
        PrivilegeMode::M
    });
    csr_state_raw(hart, vec) & !0b11 // xtvec.BASE (the low two bits are MODE)
}

/// The trap return (`xret x`; x is the level's architectural code — 3=M, 1=S): supposing
/// xPP holds y, xIE ← xPIE; the privilege mode ← y; xPIE ← 1; xPP ← the least-privileged
/// supported mode (U here); if y ≠ M then MPRV ← 0; and pc ← xepc (RVP-MACHINE
/// §2.1.1.6.1, §2.1.3.2). Legality was the instruction's own rule — this performs the
/// return. Returns the resume address.
pub fn xret<H: PrivilegedHart>(hart: &mut H, x: PrivilegeMode) -> u64 {
    if H::HAS_XH3IRQ {
        hart.xh3irq_mut().leave();
    }
    let mut mstatus = csr_state_raw(hart, "mstatus");
    let (y, ie, pie) = if x == PrivilegeMode::M {
        ((mstatus >> MPP_LO) & 0b11, MIE, MPIE)
    } else {
        (take(mstatus, SPP), SIE, SPIE)
    };
    mstatus = put(mstatus, ie, take(mstatus, pie));
    mstatus = put(mstatus, pie, 1);
    if x == PrivilegeMode::M {
        mstatus &= !(0b11u64 << MPP_LO); // xPP <- U (the least-privileged supported mode)
    } else {
        mstatus = put(mstatus, SPP, 0);
    }
    let target = if y == 3 {
        PrivilegeMode::M
    } else if y == 1 {
        PrivilegeMode::S
    } else {
        PrivilegeMode::U
    };
    if H::RETURN_ENDS_MPRV && target != PrivilegeMode::M {
        mstatus = put(mstatus, MPRV, 0);
    }
    if let Some(index) = index_by_name(hart, "mstatus") {
        hart.csr_write_raw(index, mstatus);
    }
    hart.set_mode(target);
    csr_state_raw(
        hart,
        if x == PrivilegeMode::M {
            "mepc"
        } else {
            "sepc"
        },
    )
}

#[cfg(test)]
mod tests;
