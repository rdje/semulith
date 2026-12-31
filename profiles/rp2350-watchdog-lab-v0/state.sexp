;; state.sexp — the state of `rp2350-watchdog-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-watchdog-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-watchdog-lab-v0")
  (note "The counter, the reason for the last reset, the scratch registers, and what pauses the counter.")
  (register_family (id "counter") (count 1) (width_bits 24) (ids "CTRL.TIME") (authority architecture) (source "RP2350 data sheet d126e9e §12.9.3")
    (comment "The number of ticks that remain.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e §12.9.3") (statement "As the table says (REQ-D-WATCHDOG2-RESET).")))
  (register_family (id "controls") (count 1) (width_bits 4) (ids "CTRL") (authority architecture) (source "RP2350 data sheet d126e9e Table 1248")
    (comment "Whether the watchdog is enabled, and what pauses it.")
    (reset (value "the three pauses set") (authority architecture) (source "RP2350 data sheet d126e9e Table 1248") (statement "As the table says (REQ-D-WATCHDOG2-RESET).")))
  (register_family (id "reason") (count 1) (width_bits 2) (ids "REASON") (authority architecture) (source "RP2350 data sheet d126e9e Table 1250")
    (comment "Which of the two causes the last reset had.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 1250") (statement "A power-up has neither (REQ-D-WATCHDOG2-REASON).")))
  (register_family (id "scratch") (count 8) (width_bits 32) (ids "SCRATCH0 to SCRATCH7") (authority architecture) (source "RP2350 data sheet d126e9e §12.9.5")
    (comment "What a program keeps over a reset.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e §12.9.5") (statement "As the table says (REQ-D-WATCHDOG2-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to make every reset?")
    (answer "How many ticks have come, which processor is in debug mode, and whether JTAG accesses the bus.")
    (candidates
      (checked (candidate "whether a reset is asked for") (present true) (why "The chip asks the model after some time has passed (REQ-D-WATCHDOG2-FIRE).")))
    (candidates
      (checked (candidate "how far a reset reaches") (present false) (why "Three other blocks hold it.")))
    (candidates
      (checked (candidate "the time until the next tick") (present false) (why "Another block counts it, and gives a tick (REQ-D-WATCHDOG2-COUNT).")))
    (consequence "The model's state is what the registers hold, and whether a reset is asked for.")))
