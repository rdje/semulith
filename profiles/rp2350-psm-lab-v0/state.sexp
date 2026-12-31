;; state.sexp — the state of `rp2350-psm-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-psm-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-psm-lab-v0")
  (note "Which parts are out of reset, what is forced, what the watchdog restarts, and whether the ring oscillator has been stable.")
  (register_family (id "controls") (count 3) (width_bits 25) (ids "FRCE_ON, FRCE_OFF and WDSEL") (authority architecture) (source "RP2350 data sheet d126e9e Table 530; Table 531; Table 532")
    (comment "What a program has written.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 530; Table 531; Table 532") (statement "As the tables say (REQ-D-PSM-RESET).")))
  (register_family (id "out") (count 1) (width_bits 25) (ids "DONE") (authority architecture) (source "RP2350 data sheet d126e9e §7.4.1")
    (comment "The parts that are out of reset.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e §7.4.1") (statement "The sequence begins with none (REQ-D-PSM-RESET).")))
  (register_family (id "stable") (count 1) (width_bits 1) (ids "DONE.ROSC") (authority architecture) (source "RP2350 data sheet d126e9e §7.4.1")
    (comment "Whether the ring oscillator has been stable since its reset.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e §7.4.1") (statement "It has not run yet (REQ-D-PSM-ROSC).")))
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
