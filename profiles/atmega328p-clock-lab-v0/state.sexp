;; state.sexp — the state of `atmega328p-clock-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-clock-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-clock-lab-v0")
  (note "Five registers, six pairs of stores that depend on time, and the sleep.")
  (register_family (id "fuses") (count 3) (width_bits 8) (ids "the low, the high and the extended fuse byte") (authority architecture) (source "ATmega328P data sheet DS40002061A §28.2")
    (comment "They are read when the chip gets its power, and no program changes them (REQ-D-CLOCK-SOURCE).")
    (reset (value "what the board says") (authority architecture) (source "ATmega328P data sheet DS40002061A §28.2") (statement "The fuses belong to a chip that somebody has programmed.")))
  (register_family (id "registers") (count 5) (width_bits 8) (ids "SMCR, MCUCR, CLKPR, PRR, OSCCAL") (authority architecture) (source "ATmega328P data sheet DS40002061A §9.12; §10.11")
    (comment "What a program has written, and what the hardware has cleared since.")
    (reset (value "0, and the two of the clock by the fuses and the factory") (authority architecture) (source "ATmega328P data sheet DS40002061A §9.12; §10.11") (statement "As the tables print it (REQ-D-CLOCK-RESET, REQ-D-CLOCK-DIVIDE-FIRST, REQ-D-CLOCK-CALIBRATE).")))
  (register_family (id "windows") (count 4) (width_bits 3) (ids "CLKPCE, IVCE, BODSE and BODS") (authority architecture) (source "ATmega328P data sheet DS40002061A §9.12.2; §10.11.2; §12.5")
    (comment "How many cycles each is still 1 (REQ-D-CLOCK-DIVIDE-WINDOW).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §9.12.2; §10.11.2; §12.5") (statement "As the tables print the bits.")))
  (register_family (id "length") (count 1) (width_bits 9) (ids "the system clock prescaler") (authority architecture) (source "ATmega328P data sheet DS40002061A §9.11")
    (comment "How many cycles of the source this cycle has (REQ-D-CLOCK-DIVIDE-SWITCH).")
    (reset (value "1 or 8") (authority architecture) (source "ATmega328P data sheet DS40002061A §9.11") (statement "By the fuse CKDIV8 (REQ-D-CLOCK-DIVIDE-FIRST).")))
  (register_family (id "asleep") (count 1) (width_bits 3) (ids "the sleep") (authority architecture) (source "ATmega328P data sheet DS40002061A §10.1")
    (comment "Which one it is, and whether the supply is watched (REQ-D-CLOCK-SLEEP).")
    (reset (value "awake") (authority architecture) (source "ATmega328P data sheet DS40002061A §10.1") (statement "A reset wakes the chip (REQ-D-CLOCK-RESET).")))
  (hidden_state_census
    (question "What must a model hold to say how long a cycle is and what runs in it?")
    (answer "The fuses, five registers, and the cycles that four bits have left.")
    (candidates
      (checked (candidate "the three fuse bytes") (present true) (why "They choose the source and its start (REQ-D-CLOCK-SOURCE, REQ-D-CLOCK-START).")))
    (candidates
      (checked (candidate "the cycles that a bit has left") (present true) (why "Four bits go away by themselves (REQ-D-CLOCK-DIVIDE-WINDOW, REQ-D-CLOCK-SUPPLY-ACTIVE).")))
    (candidates
      (checked (candidate "the ripple counter of the prescaler") (present false) (why "'Hence, it is not possible to determine the state of the prescaler', says §9.11. The model has the length of a cycle (REQ-D-CLOCK-DIVIDE-TIME).")))
    (candidates
      (checked (candidate "what waits for an interrupt") (present false) (why "The devices have their flags. The block says which of them end the sleep.")))
    (consequence "The model's state is three fuse bytes, five registers, four short counters, the length of a cycle, and the sleep.")))
