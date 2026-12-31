;; state.sexp — the state of `rp2350-sys-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-sys-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-sys-lab-v0")
  (note "What a program has written to the five registers of SYSCFG that can be written, and what the processors show there.")
  (register_family (id "bypass") (count 1) (width_bits 56) (ids "PROC_IN_SYNC_BYPASS and PROC_IN_SYNC_BYPASS_HI") (authority architecture) (source "RP2350 data sheet d126e9e Table 1313; Table 1314")
    (comment "The pins without a synchroniser.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 1313; Table 1314") (statement "As the tables say (REQ-D-SYS2-RESET).")))
  (register_family (id "force") (count 1) (width_bits 3) (ids "DBGFORCE") (authority architecture) (source "RP2350 data sheet d126e9e Table 1315")
    (comment "Whether a program has the debug port, and what it drives there.")
    (reset (value "6 in the register") (authority architecture) (source "RP2350 data sheet d126e9e Table 1315") (statement "As the table says (REQ-D-SYS2-RESET).")))
  (register_family (id "down") (count 1) (width_bits 13) (ids "MEMPOWERDOWN") (authority architecture) (source "RP2350 data sheet d126e9e Table 1316")
    (comment "The memories that are powered down.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 1316") (statement "As the table says (REQ-D-SYS2-RESET).")))
  (register_family (id "auxiliary") (count 1) (width_bits 8) (ids "AUXCTRL") (authority architecture) (source "RP2350 data sheet d126e9e Table 1317")
    (comment "The three auxiliary switches.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 1317") (statement "As the table says (REQ-D-SYS2-RESET).")))
  (register_family (id "shown") (count 3) (width_bits 1) (ids "PROC_CONFIG and DBGFORCE") (authority architecture) (source "RP2350 data sheet d126e9e Table 1312; Table 1315")
    (comment "Whether each processor is halted, and the output of the debug port.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 1312; Table 1315") (statement "The chip tells the model.")))
  (register_family (id "package") (count 1) (width_bits 1) (ids "PACKAGE_SEL") (authority architecture) (source "RP2350 data sheet d126e9e Table 1308")
    (comment "The package of the chip.")
    (reset (value "chosen by the board") (authority architecture) (source "RP2350 data sheet d126e9e Table 1308") (statement "It is a property of the part (REQ-D-SYS2-PACKAGE).")))
  (hidden_state_census
    (question "What do these registers show that the block does not know itself?")
    (answer "Three signals and the package.")
    (candidates
      (checked (candidate "whether a processor is halted") (present true) (why "The chip tells the model (REQ-D-SYS2-HALTED).")))
    (candidates
      (checked (candidate "the output of the debug port") (present true) (why "The chip tells the model (REQ-D-SYS2-SWDO).")))
    (candidates
      (checked (candidate "the package") (present true) (why "Whoever composes the chip names it (REQ-D-SYS2-PACKAGE).")))
    (candidates
      (checked (candidate "what the memories hold") (present false) (why "It stays there while they are powered down (REQ-D-SYS2-POWER).")))
    (consequence "The model's state is the registers, three signals and the package.")))
