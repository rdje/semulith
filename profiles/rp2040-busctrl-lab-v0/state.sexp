;; state.sexp — the state of `rp2040-busctrl-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-busctrl-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-busctrl-lab-v0")
  (note "The priorities, the four counters with their selections, and for each port who had it last and who waits.")
  (register_family (id "priority") (count 1) (width_bits 4) (ids "BUS_PRIORITY and BUS_PRIORITY_ACK") (authority architecture) (source "RP2040 data sheet 3184e62 Table 5; Table 6")
    (comment "Which masters come first, and whether the arbiters know it.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 5; Table 6") (statement "As the tables say (REQ-D-BUSCTRL-RESET).")))
  (register_family (id "counters") (count 4) (width_bits 24) (ids "PERFCTR0 to PERFCTR3") (authority architecture) (source "RP2040 data sheet 3184e62 Table 7")
    (comment "What has been counted.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 7") (statement "As the tables say (REQ-D-BUSCTRL-RESET).")))
  (register_family (id "selections") (count 4) (width_bits 5) (ids "PERFSEL0 to PERFSEL3") (authority architecture) (source "RP2040 data sheet 3184e62 Table 8")
    (comment "The events that are counted.")
    (reset (value "31") (authority architecture) (source "RP2040 data sheet 3184e62 Table 8") (statement "As the tables say (REQ-D-BUSCTRL-RESET).")))
  (register_family (id "turns") (count 10) (width_bits 2) (ids "none: no register shows them") (authority architecture) (source "RP2040 data sheet 3184e62 §2.1.1.1")
    (comment "For each port the master that had it last.")
    (reset (value "the last one in the order") (authority architecture) (source "RP2040 data sheet 3184e62 §2.1.1.1") (statement "So that the first one has the first turn (REQ-D-BUSCTRL-TURN-FIRST).")))
  (register_family (id "waiting") (count 10) (width_bits 4) (ids "none: no register shows them") (authority architecture) (source "RP2040 data sheet 3184e62 §2.1.1.2")
    (comment "For each port the masters that another one has delayed.")
    (reset (value "none") (authority architecture) (source "RP2040 data sheet 3184e62 §2.1.1.2") (statement "There was no access yet.")))
  (hidden_state_census
    (question "What must an arbiter remember between two accesses?")
    (answer "Who came last, and who waits.")
    (candidates
      (checked (candidate "the master that had the port last") (present true) (why "Without it there are no turns (REQ-D-BUSCTRL-TURNS).")))
    (candidates
      (checked (candidate "which masters another one has delayed") (present true) (why "An event counts them (REQ-D-BUSCTRL-CONTESTED).")))
    (candidates
      (checked (candidate "the address of an access") (present false) (why "The chip knows it, and tells the block the port.")))
    (consequence "The model's state is the registers and six bits for each port.")))
