;; state.sexp — the state of `rp2040-xosc-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-xosc-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-xosc-lab-v0")
  (note "What a program has written, and how often the crystal has swung since the start.")
  (register_family (id "settings") (count 2) (width_bits 32) (ids "CTRL, STARTUP") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 259 and 262")
    (comment "The switch and the delay.")
    (reset (value "0x00d1eaa0, 0x000000c4") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 259 and 262") (statement "Off, and a delay of 50,176 swings (REQ-D-XOSC-RESET).")))
  (register_family (id "flags") (count 3) (width_bits 1) (ids "STATUS, DORMANT") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 260 and 261")
    (comment "A bad write, the pause, and a stable clock.")
    (reset (value "0, 0, 0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 260 and 261") (statement "None of them (REQ-D-XOSC-RESET).")))
  (register_family (id "swings") (count 1) (width_bits 64) (ids "STATUS") (authority architecture) (source "RP2040 data sheet 3184e62 §2.16.3")
    (comment "The swings since the start, until the clock is stable.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §2.16.3") (statement "It has not started.")))
  (register_family (id "count") (count 1) (width_bits 8) (ids "COUNT") (authority architecture) (source "RP2040 data sheet 3184e62 Table 263")
    (comment "The counter.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 263") (statement "It stands (REQ-D-XOSC-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block, and to say when the clock can be used?")
    (answer "The swings since the start, until there have been enough.")
    (candidates
      (checked (candidate "the swings since the start") (present true) (why "STABLE depends on them (REQ-D-XOSC-DELAY).")))
    (candidates
      (checked (candidate "the frequency of the crystal") (present false) (why "The block counts swings. Whoever composes the chip knows how much time has passed and how many that are.")))
    (consequence "The model's state is what the registers hold, and one count of swings.")))
