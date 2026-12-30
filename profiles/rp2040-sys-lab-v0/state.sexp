;; state.sexp — the state of `rp2040-sys-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-sys-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-sys-lab-v0")
  (note "What a program has written to the seven registers of SYSCFG, and what the processors show there.")
  (register_family (id "masks") (count 2) (width_bits 32) (ids "PROC0_NMI_MASK and PROC1_NMI_MASK") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 354 and 355")
    (comment "The interrupts that become the NMI of each processor.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 354 and 355") (statement "As the tables say (REQ-D-SYS-RESET).")))
  (register_family (id "config") (count 1) (width_bits 8) (ids "PROC_CONFIG") (authority architecture) (source "RP2040 data sheet 3184e62 Table 356")
    (comment "The numbers of the debug ports.")
    (reset (value "0x10") (authority architecture) (source "RP2040 data sheet 3184e62 Table 356") (statement "As the table says (REQ-D-SYS-RESET).")))
  (register_family (id "bypass") (count 1) (width_bits 36) (ids "PROC_IN_SYNC_BYPASS and PROC_IN_SYNC_BYPASS_HI") (authority architecture) (source "RP2040 data sheet 3184e62 Table 357; Table 358")
    (comment "The pins without a synchroniser.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 357; Table 358") (statement "As the tables say (REQ-D-SYS-RESET).")))
  (register_family (id "force") (count 1) (width_bits 6) (ids "DBGFORCE") (authority architecture) (source "RP2040 data sheet 3184e62 Table 359")
    (comment "Whether a program has the debug ports, and what it drives there.")
    (reset (value "0x66 in the register") (authority architecture) (source "RP2040 data sheet 3184e62 Table 359") (statement "As the table says (REQ-D-SYS-RESET).")))
  (register_family (id "down") (count 1) (width_bits 8) (ids "MEMPOWERDOWN") (authority architecture) (source "RP2040 data sheet 3184e62 Table 360")
    (comment "The memories that are powered down.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 360") (statement "As the table says (REQ-D-SYS-RESET).")))
  (register_family (id "shown") (count 4) (width_bits 1) (ids "PROC_CONFIG and DBGFORCE") (authority architecture) (source "RP2040 data sheet 3184e62 Table 356; Table 359")
    (comment "Whether each processor is halted, and the output of each debug port.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 356; Table 359") (statement "The chip tells the model.")))
  (hidden_state_census
    (question "What do these registers show that the block does not know itself?")
    (answer "Four signals of the processors.")
    (candidates
      (checked (candidate "whether a processor is halted") (present true) (why "The chip tells the model (REQ-D-SYS-HALTED).")))
    (candidates
      (checked (candidate "the output of a debug port") (present true) (why "The chip tells the model (REQ-D-SYS-SWDO).")))
    (candidates
      (checked (candidate "what the memories hold") (present false) (why "It stays there while they are powered down (REQ-D-SYS-POWER).")))
    (consequence "The model's state is the registers and four signals.")))
