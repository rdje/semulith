;; state.sexp — the state of `rp2350-pll-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-pll-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-pll-lab-v0")
  (note "What a program has written, and whether a lock was lost. The output and the lock follow from the settings and from the reference.")
  (register_family (id "settings") (count 4) (width_bits 32) (ids "CS, PWR, FBDIV_INT, PRIM") (authority architecture) (source "RP2350 data sheet d126e9e Tables 637 to 640")
    (comment "The dividers, the factor, the bypass and the power.")
    (reset (value "0x00000001, 0x0000002d, 0x00000000, 0x00077000") (authority architecture) (source "RP2350 data sheet d126e9e Tables 637 to 640") (statement "Powered down (REQ-D-PLL2-RESET).")))
  (register_family (id "lost") (count 1) (width_bits 1) (ids "CS, INTR") (authority architecture) (source "RP2350 data sheet d126e9e Table 637; Table 641")
    (comment "Whether a lock was lost and not cleared since.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 637; Table 641") (statement "None was (REQ-D-PLL2-RESET).")))
  (register_family (id "interrupts") (count 2) (width_bits 1) (ids "INTE, INTF") (authority architecture) (source "RP2350 data sheet d126e9e Tables 642 and 643")
    (comment "Whether the flag interrupts, and an interrupt without it.")
    (reset (value "0, 0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 642 and 643") (statement "Neither (REQ-D-PLL2-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside its registers to give every read of the block, and the frequency of its output?")
    (answer "How fast the reference is, which is not the block's own.")
    (candidates
      (checked (candidate "the frequency of the reference") (present true) (why "The lock depends on it (REQ-D-PLL2-RANGE). Whoever composes the chip gives it.")))
    (candidates
      (checked (candidate "the lost lock") (present true) (why "A look at the settings does not show that there was a lock before (REQ-D-PLL2-LOSS).")))
    (candidates
      (checked (candidate "the time since the settings were written") (present false) (why "The model locks at once (REQ-D-PLL2-LOCK-DELAY).")))
    (consequence "The model's state is what the registers hold, and the wire from the crystal.")))
