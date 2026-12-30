;; state.sexp — the state of `rp2040-watchdog-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-watchdog-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-watchdog-lab-v0")
  (note "The counter, the tick generator, the reason for the last reset, the scratch registers, and what pauses the counter.")
  (register_family (id "counter") (count 1) (width_bits 24) (ids "CTRL.TIME") (authority architecture) (source "RP2040 data sheet 3184e62 §4.7.3")
    (comment "Twice the number of ticks that remain.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §4.7.3") (statement "As the table says (REQ-D-WATCHDOG-RESET).")))
  (register_family (id "controls") (count 1) (width_bits 4) (ids "CTRL") (authority architecture) (source "RP2040 data sheet 3184e62 Table 546")
    (comment "Whether the watchdog is enabled, and what pauses it.")
    (reset (value "the three pauses set") (authority architecture) (source "RP2040 data sheet 3184e62 Table 546") (statement "As the table says (REQ-D-WATCHDOG-RESET).")))
  (register_family (id "tick") (count 1) (width_bits 19) (ids "TICK") (authority architecture) (source "RP2040 data sheet 3184e62 Table 550")
    (comment "Whether ticks are made, how many cycles each takes, and how many of these remain.")
    (reset (value "enabled, with 0 cycles") (authority architecture) (source "RP2040 data sheet 3184e62 Table 550") (statement "As the table says (REQ-D-WATCHDOG-RESET). No tick comes until a program writes a number (REQ-D-WATCHDOG-TICK-ZERO).")))
  (register_family (id "reason") (count 1) (width_bits 2) (ids "REASON") (authority architecture) (source "RP2040 data sheet 3184e62 Table 548")
    (comment "Which of the two causes the last reset had.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 548") (statement "A power-up has neither (REQ-D-WATCHDOG-REASON).")))
  (register_family (id "scratch") (count 8) (width_bits 32) (ids "SCRATCH0 to SCRATCH7") (authority architecture) (source "RP2040 data sheet 3184e62 §4.7.4")
    (comment "What a program keeps over a reset.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §4.7.4") (statement "As the table says (REQ-D-WATCHDOG-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to make every tick and every reset?")
    (answer "Which processor is in debug mode, and whether JTAG accesses the bus.")
    (candidates
      (checked (candidate "the cycles that remain until the next tick") (present true) (why "COUNT reads them (REQ-D-WATCHDOG-TICK-COUNT).")))
    (candidates
      (checked (candidate "whether the chip is to be reset") (present true) (why "The chip asks the model after each cycle.")))
    (candidates
      (checked (candidate "the parts that a reset reaches") (present false) (why "Two other blocks hold them.")))
    (consequence "The model's state is what the registers hold, and whether the chip is to be reset.")))
