;; state.sexp — the state of `rp2040-uart-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-uart-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-uart-lab-v0")
  (note "The controls, the two queues, the character that goes out and the one that comes in, the clock of the pulses, and the causes of an interrupt.")
  (register_family (id "controls") (count 9) (width_bits 16) (ids "UARTILPR, UARTIBRD, UARTFBRD, UARTLCR_H, UARTCR, UARTIFLS, UARTIMSC, UARTDMACR and UARTRSR") (authority architecture) (source "RP2040 data sheet 3184e62 §4.2.8, Table 425")
    (comment "What a program has written, and the errors of the character that it read last.")
    (reset (value "0, but UARTCR is 0x300 and UARTIFLS 0x12") (authority architecture) (source "RP2040 data sheet 3184e62 §4.2.8, Table 425") (statement "As the tables say (REQ-D-UART-RESET).")))
  (register_family (id "causes") (count 1) (width_bits 11) (ids "UARTRIS") (authority architecture) (source "RP2040 data sheet 3184e62 Table 436")
    (comment "Which causes there are.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 436") (statement "As the table says (REQ-D-UART-RESET).")))
  (register_family (id "divisor") (count 1) (width_bits 22) (ids "what UARTIBRD and UARTFBRD were at the last write to UARTLCR_H") (authority architecture) (source "RP2040 data sheet 3184e62 §4.2.3.2.1")
    (comment "The divisor that counts, and one that waits for the end of a character.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §4.2.3.2.1") (statement "No pulse comes until a program writes one (REQ-D-UART-BAUD-RANGE).")))
  (register_family (id "transmit_queue") (count 32) (width_bits 8) (ids "a write to UARTDR") (authority architecture) (source "RP2040 data sheet 3184e62 §4.2.2.4")
    (comment "The characters that wait, and the one that goes out.")
    (reset (value "empty") (authority architecture) (source "RP2040 data sheet 3184e62 §4.2.2.4") (statement "TXFE is set after a reset (REQ-D-UART-RESET).")))
  (register_family (id "receive_queue") (count 32) (width_bits 12) (ids "a read of UARTDR") (authority architecture) (source "RP2040 data sheet 3184e62 §4.2.2.5")
    (comment "The characters that have come, each with its errors, and the one that comes in.")
    (reset (value "empty") (authority architecture) (source "RP2040 data sheet 3184e62 §4.2.2.5") (statement "RXFE is set after a reset (REQ-D-UART-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to put every bit on the line, and to read every one?")
    (answer "How much of a pulse has passed, and where each of the two characters stands.")
    (candidates
      (checked (candidate "how much of the divisor has passed since the last pulse") (present true) (why "The pulses come at an average rate (REQ-D-UART-BAUD).")))
    (candidates
      (checked (candidate "the pulses since a character began, for each direction") (present true) (why "A bit has 16 (REQ-D-UART-SAMPLE).")))
    (candidates
      (checked (candidate "the samples of the bit that comes in") (present true) (why "Two of three decide (REQ-D-UART-SAMPLE).")))
    (candidates
      (checked (candidate "whether a loss is still to be told") (present true) (why "The next character has it (REQ-D-UART-OVERRUN).")))
    (candidates
      (checked (candidate "the time since the last character came") (present true) (why "It makes the time-out (REQ-D-UART-TIMEOUT).")))
    (candidates
      (checked (candidate "whether the line has to be 1 first") (present true) (why "After a break no character begins before (REQ-D-UART-BREAK-HEARD).")))
    (candidates
      (checked (candidate "the levels at the pins") (present true) (why "The pads give them, and the line can change between two pulses.")))
    (consequence "The model's state is what the registers hold, and these.")))
