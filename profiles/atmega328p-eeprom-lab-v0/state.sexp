;; state.sexp — the state of `atmega328p-eeprom-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-eeprom-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-eeprom-lab-v0")
  (note "1024 bytes that stay without a supply, seven registers, and the byte that is being written.")
  (register_family (id "bytes") (count 1024) (width_bits 8) (ids "the EEPROM") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.4")
    (comment "What the program finds again (REQ-D-EEPROM-KEEPS).")
    (reset (value "as they were") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.4") (statement "A reset does not change them (REQ-D-EEPROM-KEEPS).")))
  (register_family (id "address") (count 1) (width_bits 10) (ids "EEAR") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.1")
    (comment "The byte that is meant (REQ-D-EEPROM-ADDRESS).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.1") (statement "The data sheet does not say it, and this is the choice of the laboratory (REQ-D-EEPROM-ADDRESS-START).")))
  (register_family (id "data") (count 1) (width_bits 8) (ids "EEDR") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.2")
    (comment "The byte that was read, or that will be written (REQ-D-EEPROM-READ).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.2") (statement "As the table prints it (REQ-D-EEPROM-RESET).")))
  (register_family (id "control") (count 1) (width_bits 3) (ids "EECR") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.3")
    (comment "EEPM and EERIE (REQ-D-EEPROM-MODES).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.3") (statement "As the text and the table have it (REQ-D-EEPROM-RESET).")))
  (register_family (id "master") (count 1) (width_bits 3) (ids "EEMPE") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.3")
    (comment "How many cycles a program still has for the strobe (REQ-D-EEPROM-WRITE-WINDOW).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.3") (statement "As the table prints the bit.")))
  (register_family (id "work") (count 1) (width_bits 34) (ids "EEPE") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.3; Table 8-2")
    (comment "The byte that is being written: its address, what it will be, and for how much longer (REQ-D-EEPROM-WRITE-TIME).")
    (reset (value "as it was") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.6.3; Table 8-2") (statement "A reset does not stop it (REQ-D-EEPROM-RESET-BUSY).")))
  (register_family (id "general") (count 3) (width_bits 8) (ids "GPIOR0, GPIOR1 and GPIOR2") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.5.1")
    (comment "Whatever a program wants to keep there (REQ-D-EEPROM-GENERAL).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §8.5.1") (statement "As the tables print it.")))
  (hidden_state_census
    (question "What must a model hold to write a byte as the chip does?")
    (answer "The bytes, the registers, and what is on its way.")
    (candidates
      (checked (candidate "the byte that is being written, apart from EEDR") (present true) (why "A program may change EEDR meanwhile (REQ-D-EEPROM-BUSY-DATA).")))
    (candidates
      (checked (candidate "a time in cycles of another clock") (present true) (why "The calibrated oscillator counts it (REQ-D-EEPROM-WRITE-TIME).")))
    (candidates
      (checked (candidate "how often each byte was written") (present false) (why "The data sheet promises 100,000 times, and does not say what comes afterwards (§8.4).")))
    (candidates
      (checked (candidate "the pages of the EEPROM") (present false) (why "Only a programmer outside the chip sees them (Table 28-12).")))
    (consequence "The model's state is 1024 bytes, seven registers, four cycles for the strobe, and the byte on its way.")))
