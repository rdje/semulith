;; state.sexp — the state of `rp2350-resets-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-resets-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-resets-lab-v0")
  (note "Two registers. What is out of reset follows from the first.")
  (register_family (id "settings") (count 2) (width_bits 29) (ids "RESET, WDSEL") (authority architecture) (source "RP2350 data sheet d126e9e Tables 535 and 536")
    (comment "Which parts are held, and which ones the watchdog resets.")
    (reset (value "0x1fffffff, 0x00000000") (authority architecture) (source "RP2350 data sheet d126e9e Tables 535 and 536") (statement "Every part is held, and the watchdog resets none (REQ-D-RST2-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the two registers to give every read of the block, and to say which parts are held?")
    (answer "Nothing, as long as a part is out of reset at once.")
    (candidates
      (checked (candidate "the time since a part was let go") (present false) (why "The data sheet gives none. The model has no delay (REQ-D-RST2-DONE-DELAY).")))
    (candidates
      (checked (candidate "RESET_DONE") (present false) (why "It is the reverse of RESET.")))
    (consequence "The model's state is the two registers.")))
