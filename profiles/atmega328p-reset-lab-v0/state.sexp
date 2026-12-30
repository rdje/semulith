;; state.sexp — the state of `atmega328p-reset-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-reset-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-reset-lab-v0")
  (note "Two registers, a counter for the watchdog, and what the board says about the pin and the supply.")
  (register_family (id "mcusr") (count 1) (width_bits 4) (ids "MCUSR") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.9.1")
    (comment "Which sources have reset the chip since a program last cleared their flags (REQ-D-RESET-FLAGS).")
    (reset (value "0x01") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.9.1") (statement "The supply has come (REQ-D-RESET-POWER-ON).")))
  (register_family (id "wdtcsr") (count 1) (width_bits 8) (ids "WDTCSR") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.9.2")
    (comment "What the watchdog does, and after what time (REQ-D-RESET-MODES).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.9.2") (statement "As the table prints it (REQ-D-RESET-REGISTERS).")))
  (register_family (id "change") (count 1) (width_bits 3) (ids "WDCE") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.9.2")
    (comment "How many cycles a program still has for the second store (REQ-D-RESET-CHANGE-WINDOW).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.9.2") (statement "As the table prints the bit.")))
  (register_family (id "count") (count 1) (width_bits 20) (ids "the counter of the watchdog") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.8.2; Figure 11-7")
    (comment "The cycles of the oscillator since the last WDR (REQ-D-RESET-TIME).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.8.2; Figure 11-7") (statement "The data sheet does not say it, and this is the choice of the laboratory (REQ-D-RESET-COUNT-STOPPED).")))
  (register_family (id "sources") (count 1) (width_bits 3) (ids "the reset logic") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.2; Figure 11-1")
    (comment "The pin RESET, and on which side of its two levels the supply is (REQ-D-RESET-BROWN-OUT-WIDTH).")
    (reset (value "as the board has them") (authority architecture) (source "ATmega328P data sheet DS40002061A §11.2; Figure 11-1") (statement "The chip only sees them.")))
  (hidden_state_census
    (question "What must a model hold to know when the chip starts anew, and why?")
    (answer "Two registers, one counter, and on which side of its levels the supply was.")
    (candidates
      (checked (candidate "a counter of twenty bits") (present true) (why "The longest time is 1048576 cycles (REQ-D-RESET-TIME).")))
    (candidates
      (checked (candidate "on which side the supply was") (present true) (why "The level up is not the level down (REQ-D-RESET-BROWN-OUT-WIDTH).")))
    (candidates
      (checked (candidate "the time that the chip needs to start") (present false) (why "It follows from the fuses, and is a rule of the clock.")))
    (candidates
      (checked (candidate "the voltage at the pin RESET") (present false) (why "The board says whether it is low or high. The levels depend on the supply (Table 29-11).")))
    (consequence "The model's state is two registers, a counter, four cycles for a store, the pin, and the supply.")))
