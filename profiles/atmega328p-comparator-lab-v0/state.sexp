;; state.sexp — the state of `atmega328p-comparator-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-comparator-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-comparator-lab-v0")
  (note "Two registers, a flag, and two stages for the output.")
  (register_family (id "acsr") (count 1) (width_bits 6) (ids "ACSR") (authority architecture) (source "ATmega328P data sheet DS40002061A §23.3.2")
    (comment "What is compared, and which change counts (REQ-D-COMPARATOR-EVENT).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §23.3.2") (statement "As the table prints it (REQ-D-COMPARATOR-RESET).")))
  (register_family (id "didr1") (count 1) (width_bits 2) (ids "DIDR1") (authority architecture) (source "ATmega328P data sheet DS40002061A §23.3.3")
    (comment "Which of the two pins is cut off from its port (REQ-D-COMPARATOR-CUT-OFF).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §23.3.3") (statement "As the table prints it (REQ-D-COMPARATOR-RESET).")))
  (register_family (id "event") (count 1) (width_bits 1) (ids "ACI") (authority architecture) (source "ATmega328P data sheet DS40002061A §23.3.2")
    (comment "A change that counts has been (REQ-D-COMPARATOR-FLAG-CLEAR).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §23.3.2") (statement "As the table prints it (REQ-D-COMPARATOR-RESET).")))
  (register_family (id "stages") (count 1) (width_bits 2) (ids "the synchronization of ACO") (authority architecture) (source "ATmega328P data sheet DS40002061A §23.3.2")
    (comment "The last two answers of the comparator (REQ-D-COMPARATOR-DELAY).")
    (reset (value "the first answer") (authority architecture) (source "ATmega328P data sheet DS40002061A §23.3.2") (statement "The data sheet does not say it, and this is the choice of the laboratory (REQ-D-COMPARATOR-START).")))
  (hidden_state_census
    (question "What must a model hold to answer which voltage is the higher one?")
    (answer "Two registers, a flag, and two stages.")
    (candidates
      (checked (candidate "two stages for the output") (present true) (why "'The synchronization introduces a delay of 1 - 2 clock cycles' (REQ-D-COMPARATOR-DELAY).")))
    (candidates
      (checked (candidate "that there was a change") (present true) (why "The flag stays until a program or the processor clears it (REQ-D-COMPARATOR-FLAG-CLEAR).")))
    (candidates
      (checked (candidate "the voltages") (present false) (why "The board gives them in each cycle.")))
    (candidates
      (checked (candidate "a width between two levels") (present false) (why "The data sheet does not name one, so voltages that are nearly equal may give many changes.")))
    (consequence "The model's state is two registers, a flag, and two stages.")))
