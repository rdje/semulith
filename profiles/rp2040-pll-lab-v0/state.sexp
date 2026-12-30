;; state.sexp — the state of `rp2040-pll-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-pll-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-pll-lab-v0")
  (note "What a program has written. The output and the lock follow from it and from the reference.")
  (register_family (id "settings") (count 4) (width_bits 32) (ids "CS, PWR, FBDIV_INT, PRIM") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 275 to 278")
    (comment "The dividers, the factor, the bypass and the power.")
    (reset (value "0x00000001, 0x0000002d, 0x00000000, 0x00077000") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 275 to 278") (statement "Powered down (REQ-D-PLL-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the four registers to give every read of the block, and the frequency of its output?")
    (answer "How fast the reference is, which is not the block's own.")
    (candidates
      (checked (candidate "the frequency of the reference") (present true) (why "The lock depends on it (REQ-D-PLL-RANGE). Whoever composes the chip gives it.")))
    (candidates
      (checked (candidate "the time since the settings were written") (present false) (why "The model locks at once (REQ-D-PLL-LOCK-DELAY).")))
    (consequence "The model's state is the four registers, and the wire from the crystal.")))
