;; profile.sexp — the decisions of `sifive-clint-lab-v0` (P5-BOARD.15, 2026-12-24), a core-local interruptor (CLINT).
;; Each statement is its requirement's and its obligation's, word for word (RECORD-SCHEMA rules 4 and 9).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-clint-lab-v0/profile.sexp schema/profile.sexp

(profile (id "sifive-clint-lab-v0") (chapter_version "FU540-C000 Manual v1p5") (spec_revision "v1p5")
  (comment "No architecture, harts or fetch width: the block belongs to a machine, not to a processor. EXPERIMENTAL."
           "virtboard-lab-v0 composes it. The model is crates/semulith-board/src/clint.rs.")
  (sources "SIFIVE-FU540-C000") (sources "RVP-MACHINE")
  (state (authority architecture) (source "FU540-C000 v1p5 §9, Table 37")
         (comment "One counter, and an msip bit and a compare register for each hart; state.sexp has the census."))
  (vehicle (route device-model) (comparison register-expectations) (authority laboratory)
           (source "docs/tasks/P5-BOARD.md, leaf P5-BOARD.15; decision_device-applicability-by-declared-vehicle: the evidence is register reads derived from the manual (expectations/), not a trace of instructions"))
  (scope (count_base 3) (count_total 3) (authority architecture) (source "FU540-C000 v1p5 §9.1, Table 37")
    (comment "The three kinds of register of Table 37, nothing left out. Out of scope: the clock that drives mtime, and the"
             "delegation of its interrupts to supervisor mode (§9.4), which is the processor's.")
    (mmio_registers "msip")
    (mmio_registers "mtimecmp")
    (mmio_registers "mtime"))
  (decision (id "D-CLINT-MAP") (authority architecture) (statement "The registers are at fixed distances from the block's base: msip of hart n at 4 times n, mtimecmp of hart n at 0x4000 plus 8 times n, and mtime at 0xBFF8. msip is 4 bytes wide, mtimecmp and mtime are 8.") (source "FU540-C000 v1p5 §9.1, Table 37"))
  (decision (id "D-CLINT-HARTS") (authority architecture) (statement "The block of the FU540-C000 has an msip and an mtimecmp for each of its five harts, 0 to 4. How many harts the block of another machine serves is that machine's to state.") (source "FU540-C000 v1p5 §9.1, Table 37"))
  (decision (id "D-CLINT-MSIP") (authority architecture) (statement "msip is a 32-bit register of which bit 0 can be written and read; bits 1 to 31 always read 0.") (source "FU540-C000 v1p5 §9.2"))
  (decision (id "D-CLINT-MSIP-PENDING") (authority architecture) (statement "Bit 0 of a hart's msip is the machine software interrupt of that hart: the MSIP bit of its mip shows it.") (source "FU540-C000 v1p5 §9.2"))
  (decision (id "D-CLINT-MSIP-ANY-HART") (authority architecture) (statement "Any hart may write the msip of any other hart.") (source "FU540-C000 v1p5 §9.2"))
  (decision (id "D-CLINT-MSIP-RESET") (authority architecture) (statement "On reset every msip is cleared to 0.") (source "FU540-C000 v1p5 §9.2"))
  (decision (id "D-CLINT-MTIME") (authority architecture) (statement "mtime is a 64-bit register that counts the ticks of the platform's real-time clock. It can be read and written, and counts on from what was written.") (source "FU540-C000 v1p5 §9.3"))
  (decision (id "D-CLINT-MTIME-RESET") (authority architecture) (statement "On reset mtime is cleared to 0.") (source "FU540-C000 v1p5 §9.3"))
  (decision (id "D-CLINT-MTIME-WRAP") (authority architecture) (statement "mtime wraps around when its count overflows.") (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (decision (id "D-CLINT-MTIME-TICK") (authority architecture) (statement "mtime counts at a constant rate. How long one tick is, is the platform's to state.") (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (decision (id "D-CLINT-MTIMECMP") (authority architecture) (statement "mtimecmp is a 64-bit register that can be read and written, one for each hart.") (source "FU540-C000 v1p5 §9.1, Table 37; §9.3"))
  (decision (id "D-CLINT-MTIMECMP-RESET") (authority architecture) (statement "Reset leaves mtimecmp as it is. What it holds after power is applied is not specified.") (source "FU540-C000 v1p5 §9.3"))
  (decision (id "D-CLINT-TIMER-PENDING") (authority architecture) (statement "The timer interrupt of a hart is pending while mtime is greater than or equal to its mtimecmp, compared as unsigned numbers: the MTIP bit of its mip shows it.") (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (decision (id "D-CLINT-MTIP-DELAY") (authority architecture) (statement "A change of the comparison between mtime and mtimecmp reaches MTIP in the end, not necessarily at once.") (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (decision (id "D-CLINT-ACCESS-64") (authority architecture) (statement "On RV64 a naturally aligned 64-bit access of mtime or mtimecmp is supported, and is atomic.") (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (decision (id "D-CLINT-ACCESS-32") (authority architecture) (statement "A naturally aligned 32-bit write of mtimecmp changes one half of the register and leaves the other half.") (source "RISC-V Machine-Level ISA 1.13 §2.1.2.1"))
  (decision (id "D-CLINT-ACCESS-OTHER") (authority architecture) (statement "What any other access of a register does is not specified: a byte or a halfword, a misaligned one, 64 bits at msip, or 32 bits at mtime.") (source "FU540-C000 v1p5 §9.1, Table 37"))
  (decision (id "D-CLINT-RESERVED") (authority architecture) (statement "The other offsets of the block are reserved. What an access to one does is not specified.") (source "FU540-C000 v1p5 §9.1, Table 37")))
