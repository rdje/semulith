;; state.sexp — the state of `atmega328p-twi-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-twi-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-twi-lab-v0")
  (note "Six registers, two flags, a number for the program, and how far the byte on its way is.")
  (register_family (id "registers") (count 4) (width_bits 8) (ids "TWBR, TWSR, TWAR, TWAMR and TWCR") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.9")
    (comment "The rate, the own address, and what the program wants (REQ-D-TWI-RATE).")
    (reset (value "as the tables print them") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.9") (statement "REQ-D-TWI-RESET.")))
  (register_family (id "data") (count 1) (width_bits 8) (ids "TWDR") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.9.4")
    (comment "The byte on its way, which goes out at one end while the bus comes in at the other (REQ-D-TWI-LAST-BYTE).")
    (reset (value "0xff") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.9.4") (statement "As the table prints it (REQ-D-TWI-RESET).")))
  (register_family (id "flags") (count 1) (width_bits 2) (ids "TWINT and TWWC") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.9.2")
    (comment "The interface waits for the program, and a store came too early (REQ-D-TWI-HOLD).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.9.2") (statement "As the table prints them (REQ-D-TWI-RESET).")))
  (register_family (id "status") (count 1) (width_bits 6) (ids "TWS") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.9.3")
    (comment "What has happened, and the number that comes with the next cycle (REQ-D-TWI-STATUS-TIME).")
    (reset (value "0xf8") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.9.3") (statement "As the table prints it (REQ-D-TWI-RESET).")))
  (register_family (id "wires") (count 1) (width_bits 4) (ids "the bus interface unit") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.5.3; Figure 22-9")
    (comment "The two levels of the last cycle, and which wires this chip pulls low (REQ-D-TWI-LINES).")
    (reset (value "high, and none") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.5.3; Figure 22-9") (statement "Nobody uses the bus.")))
  (register_family (id "busy") (count 1) (width_bits 1) (ids "the control of START and STOP") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.5.3")
    (comment "There was a START and no STOP yet (REQ-D-TWI-START).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.5.3") (statement "The data sheet does not say it, and this is the choice of the laboratory (REQ-D-TWI-UNKNOWN-BUS).")))
  (register_family (id "step") (count 1) (width_bits 8) (ids "the state machine") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.5.5; Figure 22-9")
    (comment "What the byte on its way is for this chip, and how many of its bits have been (REQ-D-TWI-ORDER).")
    (reset (value "none") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.5.5; Figure 22-9") (statement "Nobody has called this chip.")))
  (register_family (id "half") (count 1) (width_bits 14) (ids "the bit rate generator") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.5.2")
    (comment "The cycles that are left of this half of the clock (REQ-D-TWI-SYNCHRONIZE).")
    (reset (value "none") (authority architecture) (source "ATmega328P data sheet DS40002061A §22.5.2") (statement "It counts only for a master.")))
  (hidden_state_census
    (question "What must a model hold to do on two wires what the chip does, together with other masters?")
    (answer "The registers, the last levels of the wires, and the place within the byte.")
    (candidates
      (checked (candidate "the levels of the last cycle") (present true) (why "A START and a STOP are changes of SDA while SCL stays high (REQ-D-TWI-ERROR).")))
    (candidates
      (checked (candidate "that the bus is busy") (present true) (why "A master may not begin before the STOP of another one (REQ-D-TWI-START).")))
    (candidates
      (checked (candidate "the ninth bit") (present true) (why "The number for the program depends on it (REQ-D-TWI-SEND).")))
    (candidates
      (checked (candidate "the bytes before this one") (present false) (why "TWDR has one byte, and the program reads it while the bus waits.")))
    (candidates
      (checked (candidate "who else is on the bus") (present false) (why "Only the levels of the two wires count.")))
    (consequence "The model's state is the registers, the wires of the last cycle, and one byte with its place.")))
