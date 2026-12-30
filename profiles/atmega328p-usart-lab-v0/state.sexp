;; state.sexp — the state of `atmega328p-usart-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-usart-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-usart-lab-v0")
  (note "Six registers, the counter of the rate, one character that waits and one that is sent, and the receiver with its buffer.")
  (register_family (id "registers") (count 1) (width_bits 33) (ids "what the program has chosen") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.11")
    (comment "U2X0 and MPCM0, UCSR0B without RXB80, UCSR0C and UBRR0 (REQ-D-USART-MAP).")
    (reset (value "UCSR0C at 0x06, the others at 0") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.11") (statement "As §20.11 prints them (REQ-D-USART-RESET).")))
  (register_family (id "sent") (count 1) (width_bits 1) (ids "TXC0") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.6.3")
    (comment "The last frame is over (REQ-D-USART-SENT).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.6.3") (statement "As §20.11.2 prints it (REQ-D-USART-RESET).")))
  (register_family (id "counters") (count 1) (width_bits 16) (ids "the counter of the rate, and what divides its clock further") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.3.1; Figure 20-2")
    (comment "Twelve bits and four (REQ-D-USART-RATE).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.3.1; Figure 20-2") (statement "The data sheet gives no value, and this one is the choice of the laboratory (REQ-D-USART-PHASE).")))
  (register_family (id "outgoing") (count 2) (width_bits 14) (ids "the buffer and the shift register of the transmitter") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.6.1")
    (comment "A character of nine bits that waits, and the rest of a frame (REQ-D-USART-BUFFER).")
    (reset (value "empty") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.6.1") (statement "UDRE0 is 1 after a reset (REQ-D-USART-RESET).")))
  (register_family (id "incoming") (count 1) (width_bits 20) (ids "the shift register of the receiver") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.8")
    (comment "The number of the sample, the votes, the format and the bits so far (REQ-D-USART-VOTE).")
    (reset (value "at rest") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.8") (statement "The receiver is off (REQ-D-USART-RESET).")))
  (register_family (id "received") (count 3) (width_bits 12) (ids "the buffer of the receiver, and the third character") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.7.4")
    (comment "Nine bits with three errors (REQ-D-USART-THIRD).")
    (reset (value "empty") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.7.4") (statement "RXC0 is 0 after a reset (REQ-D-USART-RESET).")))
  (register_family (id "clock") (count 1) (width_bits 3) (ids "XCK in the last cycles") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.3.3")
    (comment "The way of a clock from outside to the edge detector (REQ-D-USART-OUTER-CLOCK).")
    (reset (value "low") (authority architecture) (source "ATmega328P data sheet DS40002061A §20.3.3") (statement "The choice of the laboratory: nobody listens to it after a reset.")))
  (hidden_state_census
    (question "What must a model of the serial port hold?")
    (answer "What the program has chosen, how far the clock and each direction have come, and up to three characters that nobody has read.")
    (candidates
      (checked (candidate "the choices of the program") (present true) (why "They are registers that read back (REQ-D-USART-MAP).")))
    (candidates
      (checked (candidate "the counters of the rate") (present true) (why "A bit lasts many cycles (REQ-D-USART-RATE).")))
    (candidates
      (checked (candidate "a character that waits to be sent") (present true) (why "It keeps the line busy without a gap (REQ-D-USART-BUFFER).")))
    (candidates
      (checked (candidate "characters that were not read") (present true) (why "There are up to three (REQ-D-USART-THIRD).")))
    (candidates
      (checked (candidate "the rate of the other side") (present false) (why "The receiver sees levels only.")))
    (consequence "The model's state is the registers, the two counters, one frame in each direction, and the characters in the buffers.")))
