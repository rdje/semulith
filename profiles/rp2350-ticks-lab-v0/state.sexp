;; state.sexp — the state of `rp2350-ticks-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-ticks-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-ticks-lab-v0")
  (note "Six groups that know nothing of each other.")
  (register_family (id "groups") (count 6) (width_bits 19) (ids "CTRL, CYCLES, COUNT") (authority architecture) (source "RP2350 data sheet d126e9e Tables 618 to 635")
    (comment "For each group whether it is started, how many cycles a tick takes, and how many of these remain.")
    (reset (value "stopped, with 0 cycles") (authority architecture) (source "RP2350 data sheet d126e9e Tables 618 to 635") (statement "As the tables say (REQ-D-TICKS-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to say with which cycle a tick comes?")
    (answer "Nothing: COUNT can be read.")
    (candidates
      (checked (candidate "the cycles that remain until the next tick") (present true) (why "COUNT reads them (REQ-D-TICKS-COUNT).")))
    (candidates
      (checked (candidate "RUNNING") (present false) (why "It follows from ENABLE and CYCLES (REQ-D-TICKS-RUNNING, REQ-D-TICKS-ZERO).")))
    (consequence "The model's state is six times the three registers.")))
