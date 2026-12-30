;; state.sexp — the state of `atmega328p-spi-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-spi-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-spi-lab-v0")
  (note "A control register, two flags, a shift register, a buffer for one byte, and how far the byte on its way is.")
  (register_family (id "control") (count 1) (width_bits 9) (ids "SPCR and SPI2X") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.5.1; §19.5.2")
    (comment "What the port is, and how fast (REQ-D-SPI-RATE).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.5.1; §19.5.2") (statement "As the tables print it (REQ-D-SPI-RESET).")))
  (register_family (id "flags") (count 2) (width_bits 2) (ids "SPIF and WCOL") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.5.2")
    (comment "The flags, and which of them a program has read as 1 (REQ-D-SPI-FLAG-CLEAR).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.5.2") (statement "As the table prints it (REQ-D-SPI-RESET).")))
  (register_family (id "shift") (count 1) (width_bits 8) (ids "the shift register") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.2; Figure 19-1")
    (comment "The bits that are still to go, and those that have come (REQ-D-SPI-RING).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.2; Figure 19-1") (statement "The data sheet does not say it, and this is the choice of the laboratory (REQ-D-SPI-DATA-START).")))
  (register_family (id "buffer") (count 1) (width_bits 8) (ids "the read data buffer") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.2; Figure 19-1")
    (comment "The byte that was received last (REQ-D-SPI-BUFFER).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.2; Figure 19-1") (statement "The data sheet does not say it, and this is the choice of the laboratory (REQ-D-SPI-DATA-START).")))
  (register_family (id "progress") (count 1) (width_bits 12) (ids "the clock logic") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.2; Figure 19-1")
    (comment "The edges of this byte so far, the time to the next one, and the bit at the pin (REQ-D-SPI-MASTER).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.2; Figure 19-1") (statement "Nothing is on its way.")))
  (register_family (id "pins") (count 1) (width_bits 2) (ids "the pin control logic") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.2; Figure 19-1")
    (comment "How SCK and SS stood in the last cycle (REQ-D-SPI-SLAVE).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §19.2; Figure 19-1") (statement "The next cycle sees them.")))
  (hidden_state_census
    (question "What must a model hold beside the registers to exchange a byte?")
    (answer "A shift register, how many edges there were, and the time to the next one.")
    (candidates
      (checked (candidate "the bit at the pin, apart from the shift register") (present true) (why "A bit comes in half a period before the next one goes out (REQ-D-SPI-PHASE).")))
    (candidates
      (checked (candidate "which flags a program has read as 1") (present true) (why "Only these go away when it reaches SPDR (REQ-D-SPI-FLAG-CLEAR).")))
    (candidates
      (checked (candidate "a second byte to send") (present false) (why "'The system is single buffered in the transmit direction' (§19.2).")))
    (candidates
      (checked (candidate "two stages for the pin SCK") (present false) (why "The data sheet does not give the delay, and the model has none (REQ-D-SPI-SLAVE-DELAY).")))
    (consequence "The model's state is two registers, two bytes, a count of edges, a time, and two pins.")))
