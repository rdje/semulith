;; state.sexp — the state of `atmega328p-exint-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-exint-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-exint-lab-v0")
  (note "Eight registers, how the pins stood when the clock last sampled them, and the two stages between a change and its flag.")
  (register_family (id "registers") (count 8) (width_bits 8) (ids "EICRA, EIMSK, EIFR, PCICR, PCIFR, PCMSK0 to PCMSK2") (authority architecture) (source "ATmega328P data sheet DS40002061A §13.2")
    (comment "What a program has written, and the flags.")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §13.2") (statement "As §13.2 prints it (REQ-D-EXINT-RESET).")))
  (register_family (id "sampled") (count 1) (width_bits 25) (ids "the pins") (authority architecture) (source "ATmega328P data sheet DS40002061A §13.1, Figure 13-1")
    (comment "The two lines and the 23 pins as the clock last saw them (REQ-D-EXINT-CHANGE-TIME).")
    (reset (value "as the pins stand") (authority architecture) (source "ATmega328P data sheet DS40002061A §13.1, Figure 13-1") (statement "A reset is no change of a pin. No program can tell, since nothing is watched after a reset (REQ-D-EXINT-RESET).")))
  (register_family (id "stages") (count 2) (width_bits 3) (ids "pcint_syn and pcint_setflag") (authority architecture) (source "ATmega328P data sheet DS40002061A §13.1, Figure 13-1")
    (comment "The groups with a change one and two cycles ago (REQ-D-EXINT-CHANGE-TIME).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §13.1, Figure 13-1") (statement "Nothing has changed (REQ-D-EXINT-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to know when a flag is set?")
    (answer "How the pins stood at the last edge of the clock, and two stages for the groups.")
    (candidates
      (checked (candidate "the pins at the last edge") (present true) (why "An edge is a difference between two samples (REQ-D-EXINT-PULSE).")))
    (candidates
      (checked (candidate "two stages for the groups") (present true) (why "Figure 13-1 draws two flip-flops before the flag (REQ-D-EXINT-CHANGE-TIME).")))
    (candidates
      (checked (candidate "how the pins stand now") (present false) (why "They belong to the ports. The chip tells the block.")))
    (consequence "The model's state is eight registers, one sample of the pins, and two stages of three bits.")))
