;; state.sexp — the state of `rp2040-psm-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-psm-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-psm-lab-v0")
  (note "Which parts are out of reset, what is forced, what the watchdog restarts, and whether the ring oscillator has been stable.")
  (register_family (id "controls") (count 3) (width_bits 17) (ids "FRCE_ON, FRCE_OFF and WDSEL") (authority architecture) (source "RP2040 data sheet 3184e62 Table 197; Table 198; Table 199")
    (comment "What a program has written.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 197; Table 198; Table 199") (statement "As the tables say (REQ-D-PSM-RESET).")))
  (register_family (id "out") (count 1) (width_bits 17) (ids "DONE") (authority architecture) (source "RP2040 data sheet 3184e62 §2.13.2")
    (comment "The parts that are out of reset.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §2.13.2") (statement "The sequence begins with none (REQ-D-PSM-RESET).")))
  (register_family (id "stable") (count 1) (width_bits 1) (ids "DONE.ROSC") (authority architecture) (source "RP2040 data sheet 3184e62 §2.13.2")
    (comment "Whether the ring oscillator has been stable since its reset.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §2.13.2") (statement "It has not run yet (REQ-D-PSM-ROSC).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to know which parts are in reset?")
    (answer "The place in the sequence.")
    (candidates
      (checked (candidate "the parts that are out of reset") (present true) (why "DONE shows them, but for a ring oscillator that is not stable yet (REQ-D-PSM-DONE).")))
    (candidates
      (checked (candidate "whether the ring oscillator is stable") (present true) (why "The chip tells the model. It is remembered, because a program may stop it later (REQ-D-PSM-STOPPED).")))
    (candidates
      (checked (candidate "what each part holds") (present false) (why "The parts are blocks of their own.")))
    (consequence "The model's state is one bit for each part, and three registers.")))
