;; state.sexp — the state of `sifive-clint-lab-v0` (P5-BOARD.15, 2026-12-24).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-clint-lab-v0/state.sexp schema/state.sexp

(state (profile_id "sifive-clint-lab-v0")
  (note "The registers of FU540-C000 v1p5 Table 37. A reset value that the manual does not give is recorded as unspecified.")
  (special_registers
    (register (id "mtime") (width_bits 64) (holds "the ticks of the real-time clock since the last reset, or since the value a program wrote") (authority architecture) (source "FU540-C000 v1p5 §9.3") (reset "0x0") (reset_authority architecture)))
  (register_family (id "msip") (count 5) (width_bits 1) (ids "msip[0..4]") (authority architecture) (source "FU540-C000 v1p5 §9.2, Table 37")
    (comment "One for each hart of the FU540-C000; a machine with another number of harts has as many (REQ-D-CLINT-HARTS). Read as 32 bits, 31 of them 0.")
    (reset (value "0") (authority architecture) (source "FU540-C000 v1p5 §9.2") (statement "On reset, each msip register is cleared to zero.")))
  (register_family (id "mtimecmp") (count 5) (width_bits 64) (ids "mtimecmp[0..4]") (authority architecture) (source "FU540-C000 v1p5 §9.3, Table 37")
    (comment "One for each hart, as msip.")
    (reset (value "unspecified") (authority architecture) (source "FU540-C000 v1p5 §9.3") (statement "A reset leaves it as it is, and no power-on value is given (REQ-D-CLINT-MTIMECMP-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block and the two interrupt levels of each hart?")
    (answer "Nothing. Both levels are functions of the registers: bit 0 of msip, and mtime against mtimecmp.")
    (candidates
      (checked (candidate "the timer interrupt as a remembered event") (present false) (why "It is pending while the comparison holds, so it needs no memory: a write to mtimecmp ends it.")))
    (candidates
      (checked (candidate "the part of a tick that has passed") (present false) (why "No register shows it. The board says when a tick is complete (REQ-D-CLINT-MTIME-TICK).")))
    (candidates
      (checked (candidate "a delay between the comparison and MTIP") (present false) (why "It is allowed, and the board decides (REQ-D-CLINT-MTIP-DELAY). A board that wants one holds it itself.")))
    (consequence "The model's state is one counter and two values for each hart.")))
