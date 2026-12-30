;; state.sexp — the state of `atmega328p-timer0-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer0-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-timer0-lab-v0")
  (note "Seven registers, a second pair of compare values, the direction, and the two outputs.")
  (register_family (id "registers") (count 7) (width_bits 8) (ids "TCCR0A, TCCR0B, TCNT0, OCR0A, OCR0B, TIMSK0, TIFR0") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.9")
    (comment "What a program has written, the counter and the flags.")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.9") (statement "As §15.9 prints it (REQ-D-TIMER0-RESET).")))
  (register_family (id "compared") (count 2) (width_bits 8) (ids "the compare values in effect") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.5; Figure 15-3")
    (comment "What the counter is compared with, until the values that a program wrote take effect (REQ-D-TIMER0-BUFFER-FAST).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.5; Figure 15-3") (statement "As OCR0A and OCR0B (REQ-D-TIMER0-RESET).")))
  (register_family (id "outputs") (count 1) (width_bits 2) (ids "OC0A and OC0B") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.6; Figure 15-4")
    (comment "The levels of the two outputs (REQ-D-TIMER0-PLAIN-OUTPUT).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.6; Figure 15-4") (statement "As §15.6 says (REQ-D-TIMER0-RESET).")))
  (register_family (id "direction") (count 1) (width_bits 1) (ids "up or down") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.7.4")
    (comment "The way of the counter in the modes with two slopes (REQ-D-TIMER0-PHASE).")
    (reset (value "up") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.7.4") (statement "The counter begins at 0.")))
  (register_family (id "blocked") (count 1) (width_bits 1) (ids "the next match is blocked") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.5.2")
    (comment "Whether a program has written TCNT0 since the last clock of the timer (REQ-D-TIMER0-BLOCK).")
    (reset (value "no") (authority architecture) (source "ATmega328P data sheet DS40002061A §15.5.2") (statement "Nothing has been written.")))
  (hidden_state_census
    (question "What must a model hold beside the registers?")
    (answer "The compare values in effect, both outputs, the direction, and whether the next match is blocked.")
    (candidates
      (checked (candidate "the compare values in effect") (present true) (why "In the modes for pulses a new value waits (REQ-D-TIMER0-BUFFER-FAST).")))
    (candidates
      (checked (candidate "the outputs") (present true) (why "They keep their levels when nothing happens to them (REQ-D-TIMER0-CONNECT).")))
    (candidates
      (checked (candidate "the direction") (present true) (why "A counter at 5 goes to 6 or to 4 (REQ-D-TIMER0-PHASE).")))
    (candidates
      (checked (candidate "whether the next match is blocked") (present true) (why "Also while the timer stands still (REQ-D-TIMER0-BLOCK).")))
    (candidates
      (checked (candidate "the prescaler") (present false) (why "It is shared with timer 1, and is a unit of its own.")))
    (consequence "The model's state is seven registers, two more bytes, and four bits.")))
