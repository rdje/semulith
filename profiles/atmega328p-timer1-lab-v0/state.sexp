;; state.sexp — the state of `atmega328p-timer1-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer1-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-timer1-lab-v0")
  (note "Four registers of sixteen bits and five of eight, a shared byte, a second pair of compare values, the direction, the two outputs, and the last samples of the input.")
  (register_family (id "registers") (count 5) (width_bits 8) (ids "TCCR1A, TCCR1B, TIMSK1, TIFR1, TEMP") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.3; §16.11")
    (comment "What a program has written, the flags, and the byte that the registers of 16 bits share.")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.3; §16.11") (statement "As §16.11 prints it (REQ-D-TIMER1-RESET).")))
  (register_family (id "words") (count 4) (width_bits 16) (ids "TCNT1, ICR1, OCR1A, OCR1B") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.11")
    (comment "The counter, the capture, and the compare values as they were written.")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.11") (statement "As §16.11 prints it (REQ-D-TIMER1-RESET).")))
  (register_family (id "compared") (count 2) (width_bits 16) (ids "the compare values in effect") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.7; Figure 16-4")
    (comment "What the counter is compared with, until the values that a program wrote take effect (REQ-D-TIMER1-BUFFER-FAST).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.7; Figure 16-4") (statement "As OCR1A and OCR1B (REQ-D-TIMER1-RESET).")))
  (register_family (id "outputs") (count 1) (width_bits 2) (ids "OC1A and OC1B") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.8; Figure 16-5")
    (comment "The levels of the two outputs (REQ-D-TIMER1-PLAIN-OUTPUT).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.8; Figure 16-5") (statement "As §16.8 says (REQ-D-TIMER1-RESET).")))
  (register_family (id "direction") (count 1) (width_bits 1) (ids "up or down") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.9.4")
    (comment "The way of the counter in the modes with two slopes (REQ-D-TIMER1-PHASE).")
    (reset (value "up") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.9.4") (statement "The counter begins at 0.")))
  (register_family (id "blocked") (count 1) (width_bits 1) (ids "the next match is blocked") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.7.2")
    (comment "Whether a program has written TCNT1 since the last clock of the timer (REQ-D-TIMER1-BLOCK).")
    (reset (value "no") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.7.2") (statement "Nothing has been written.")))
  (register_family (id "samples") (count 1) (width_bits 7) (ids "the last samples of the input") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.6.1; §16.6.2; Figure 17-1")
    (comment "Five samples, the level that the noise canceler gives, and the level that the edge detector saw last (REQ-D-TIMER1-NOISE).")
    (reset (value "the input as it stands") (authority architecture) (source "ATmega328P data sheet DS40002061A §16.6.1; §16.6.2; Figure 17-1") (statement "The data sheet does not say it. An input that stands still is no edge.")))
  (hidden_state_census
    (question "What must a model hold beside the registers?")
    (answer "The compare values in effect, both outputs, the direction, whether the next match is blocked, the shared byte, and the last samples of the input.")
    (candidates
      (checked (candidate "the compare values in effect") (present true) (why "In the modes for pulses a new value waits (REQ-D-TIMER1-BUFFER-FAST).")))
    (candidates
      (checked (candidate "the outputs") (present true) (why "They keep their levels when nothing happens to them (REQ-D-TIMER1-CONNECT).")))
    (candidates
      (checked (candidate "the direction") (present true) (why "A counter at 5 goes to 6 or to 4 (REQ-D-TIMER1-PHASE).")))
    (candidates
      (checked (candidate "whether the next match is blocked") (present true) (why "Also while the timer stands still (REQ-D-TIMER1-BLOCK).")))
    (candidates
      (checked (candidate "the shared byte") (present true) (why "A program writes it once for several registers (REQ-D-TIMER1-WORD-WRITE).")))
    (candidates
      (checked (candidate "the samples of the input") (present true) (why "An edge is noticed cycles later (REQ-D-TIMER1-CAPTURE-TIME).")))
    (candidates
      (checked (candidate "the prescaler") (present false) (why "It is shared with timer 0, and is a unit of its own.")))
    (consequence "The model's state is the registers with the shared byte, two more compare values, four bits, and the samples of the input.")))
