;; state.sexp — the state of `rp2350-xosc-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-xosc-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-xosc-lab-v0")
  (note "What a program has written, what of it counts, and how often the crystal has swung since the start.")
  (register_family (id "settings") (count 2) (width_bits 32) (ids "CTRL, STARTUP") (authority architecture) (source "RP2350 data sheet d126e9e Tables 599 and 602")
    (comment "The switch, the range and the delay, as they were written.")
    (reset (value "0x00d1eaa0, 0x000000c4") (authority architecture) (source "RP2350 data sheet d126e9e Tables 599 and 602") (statement "Off, and a delay of 50,176 swings (REQ-D-XOSC2-RESET). The range is a choice of the laboratory (REQ-D-XOSC2-RANGE-START).")))
  (register_family (id "effect") (count 1) (width_bits 3) (ids "STATUS") (authority architecture) (source "RP2350 data sheet d126e9e Table 600")
    (comment "Whether it is switched on, and in which range. A write that is not valid changes CTRL alone.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 600") (statement "Off, in the first range.")))
  (register_family (id "flags") (count 3) (width_bits 1) (ids "STATUS, DORMANT") (authority architecture) (source "RP2350 data sheet d126e9e Tables 600 and 601")
    (comment "A bad write, the pause, and a stable clock.")
    (reset (value "0, 0, 0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 600 and 601") (statement "None of them (REQ-D-XOSC2-RESET).")))
  (register_family (id "swings") (count 1) (width_bits 64) (ids "STATUS") (authority architecture) (source "RP2350 data sheet d126e9e §8.2.4")
    (comment "The swings since the start, until the clock is stable.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e §8.2.4") (statement "It has not started.")))
  (register_family (id "count") (count 1) (width_bits 16) (ids "COUNT") (authority architecture) (source "RP2350 data sheet d126e9e Table 603")
    (comment "What remains of the counter.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 603") (statement "It stands (REQ-D-XOSC2-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block, and to say when the clock can be used?")
    (answer "The swings since the start, what of CTRL counts, and what remains of the counter.")
    (candidates
      (checked (candidate "the swings since the start") (present true) (why "STABLE depends on them (REQ-D-XOSC2-DELAY).")))
    (candidates
      (checked (candidate "the switch and the range that count") (present true) (why "After an invalid write they are not what CTRL reads (REQ-D-XOSC2-ENABLE-INVALID, REQ-D-XOSC2-CTRL-READ).")))
    (candidates
      (checked (candidate "what remains of the counter") (present true) (why "COUNT reads only whether it runs (REQ-D-XOSC2-COUNT-READ).")))
    (candidates
      (checked (candidate "the frequency of the crystal") (present false) (why "The block counts swings. Whoever composes the chip knows how much time has passed and how many that are.")))
    (consequence "The model's state is what the registers hold, what of it counts, and two counts of swings.")))
