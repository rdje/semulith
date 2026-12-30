;; state.sexp — the state of `rp2040-rosc-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-rosc-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-rosc-lab-v0")
  (note "What a program has written, and where the sequence of random bits is.")
  (register_family (id "settings") (count 5) (width_bits 32) (ids "CTRL, FREQA, FREQB, DIV, PHASE") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 265 to 270")
    (comment "The switch, the stages, their drive, the divider and the second output.")
    (reset (value "0x00fabaa0, 0x00000000, 0x00000000, 0x00000ab0, 0x00000008") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 265 to 270") (statement "On, with eight stages, no extra drive and a divider of 16 (REQ-D-ROSC-RESET).")))
  (register_family (id "flags") (count 2) (width_bits 1) (ids "STATUS, DORMANT") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 268 and 271")
    (comment "A bad write, and the pause.")
    (reset (value "0, 0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 268 and 271") (statement "Neither (REQ-D-ROSC-RESET).")))
  (register_family (id "count") (count 1) (width_bits 8) (ids "COUNT") (authority architecture) (source "RP2040 data sheet 3184e62 Table 273")
    (comment "The counter.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 273") (statement "It stands (REQ-D-ROSC-RESET).")))
  (register_family (id "random") (count 1) (width_bits 32) (ids "RANDOMBIT") (authority architecture) (source "RP2040 data sheet 3184e62 §2.17.5")
    (comment "The place in the sequence of random bits.")
    (reset (value "0x9e3779b9") (authority architecture) (source "RP2040 data sheet 3184e62 §2.17.5") (statement "The laboratory's choice, with a first bit of 1, the reset value of the table (REQ-D-ROSC-RANDOM-SEQUENCE).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read of the block, and the frequency of its clock?")
    (answer "How fast the ring of this chip is, and a source of the random bits.")
    (candidates
      (checked (candidate "the frequency of the ring") (present true) (why "The board's fact (REQ-D-ROSC-RING-RATE).")))
    (candidates
      (checked (candidate "a source of random bits") (present true) (why "A sequence that begins at the same place in each run (REQ-D-ROSC-RANDOM-SEQUENCE).")))
    (candidates
      (checked (candidate "the phase of the clock") (present false) (why "Nothing but the random bit shows it.")))
    (consequence "The model's state is what the registers hold, the ring's frequency, and the place in one sequence.")))
