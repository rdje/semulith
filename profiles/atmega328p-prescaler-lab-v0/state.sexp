;; state.sexp — the state of `atmega328p-prescaler-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-prescaler-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-prescaler-lab-v0")
  (note "One register, a counter of ten bits, and three samples of two pins.")
  (register_family (id "gtccr") (count 1) (width_bits 8) (ids "GTCCR") (authority architecture) (source "ATmega328P data sheet DS40002061A §17.4.1")
    (comment "What a program has written, and what the hardware has cleared since.")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §17.4.1") (statement "As §17.4.1 prints it (REQ-D-PRESCALER-RESET).")))
  (register_family (id "count") (count 1) (width_bits 10) (ids "the prescaler") (authority architecture) (source "ATmega328P data sheet DS40002061A §17.2; Figure 17-2")
    (comment "The counter from which the four rates come (REQ-D-PRESCALER-DIVIDE).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §17.2; Figure 17-2") (statement "The data sheet gives no value, and this one is the choice of the laboratory (REQ-D-PRESCALER-PHASE).")))
  (register_family (id "samples") (count 3) (width_bits 2) (ids "the synchronizer and the edge detector") (authority architecture) (source "ATmega328P data sheet DS40002061A §17.3; Figure 17-1")
    (comment "T0 and T1 as the clock saw them one, two and three cycles ago (REQ-D-PRESCALER-EXTERNAL-TIME).")
    (reset (value "as the pins stand") (authority architecture) (source "ATmega328P data sheet DS40002061A §17.3; Figure 17-1") (statement "A reset is no edge. No program can tell, since no timer has a clock after a reset (REQ-D-PRESCALER-STOP).")))
  (hidden_state_census
    (question "What must a model hold to give each timer its clock?")
    (answer "One counter for both, and the last samples of the two pins.")
    (candidates
      (checked (candidate "one counter of ten bits") (present true) (why "All four rates are taken from it, for both timers (REQ-D-PRESCALER-FREE).")))
    (candidates
      (checked (candidate "three samples of each pin") (present true) (why "The timer counts with the third edge of the clock (REQ-D-PRESCALER-EXTERNAL-TIME).")))
    (candidates
      (checked (candidate "what each timer has chosen") (present false) (why "The bits are in the registers of the timers. They ask with their choice.")))
    (consequence "The model's state is one register, ten bits, and three samples of two pins.")))
