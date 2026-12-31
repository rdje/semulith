;; state.sexp — the state of `rp2350-rosc-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-rosc-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-rosc-lab-v0")
  (note "What a program has written, and where the sequence of random bits is.")
  (register_family (id "settings") (count 6) (width_bits 32) (ids "CTRL, FREQA, FREQB, RANDOM, DIV, PHASE") (authority architecture) (source "RP2350 data sheet d126e9e Tables 606 to 612")
    (comment "The switch, the stages, their drive, the beginning of the random drives, the divider and the second output.")
    (reset (value "0x00fabaa0, 0x00000088, 0x00000000, 0x3f04b16d, 0x0000aa08, 0x00000008") (authority architecture) (source "RP2350 data sheet d126e9e Tables 606 to 612") (statement "On, with eight stages, two of them of a random drive (REQ-D-ROSC-RESET), and a divider of 8 (REQ-D-ROSC-DIV-START).")))
  (register_family (id "flags") (count 2) (width_bits 1) (ids "STATUS, DORMANT") (authority architecture) (source "RP2350 data sheet d126e9e Tables 610 and 613")
    (comment "A bad write, and the pause.")
    (reset (value "0, 0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 610 and 613") (statement "Neither (REQ-D-ROSC-RESET).")))
  (register_family (id "count") (count 1) (width_bits 16) (ids "COUNT") (authority architecture) (source "RP2350 data sheet d126e9e Table 615")
    (comment "The counter.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 615") (statement "It stands (REQ-D-ROSC-RESET).")))
  (register_family (id "random") (count 1) (width_bits 32) (ids "RANDOMBIT") (authority architecture) (source "RP2350 data sheet d126e9e §8.3.8")
    (comment "The place in the sequence of random bits.")
    (reset (value "0x9e3779b9") (authority architecture) (source "RP2350 data sheet d126e9e §8.3.8") (statement "The laboratory's choice, with a first bit of 1, the reset value of the table (REQ-D-ROSC-RANDOM-SEQUENCE).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block, and the frequency of its clock?")
    (answer "How fast the ring of this chip is, and a source of the random bits.")
    (candidates
      (checked (candidate "the frequency of the ring") (present true) (why "The board's fact (REQ-D-ROSC-RING-RATE).")))
    (candidates
      (checked (candidate "a source of random bits") (present true) (why "A sequence that begins at the same place in each run (REQ-D-ROSC-RANDOM-SEQUENCE).")))
    (candidates
      (checked (candidate "where the random drives are") (present false) (why "Only the frequency shows it, and the model gives its mean (REQ-D-ROSC-RANDOM-DRIVE).")))
    (candidates
      (checked (candidate "the phase of the clock") (present false) (why "Nothing but the random bit shows it.")))
    (consequence "The model's state is what the registers hold, the ring's frequency, and the place in one sequence.")))
