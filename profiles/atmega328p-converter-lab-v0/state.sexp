;; state.sexp — the state of `atmega328p-converter-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-converter-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-converter-lab-v0")
  (note "Four registers, a result, the prescaler, and how far the conversion on its way is.")
  (register_family (id "registers") (count 4) (width_bits 8) (ids "ADCSRA, ADCSRB, ADMUX and DIDR0") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.9")
    (comment "What is measured, how fast, and what starts it (REQ-D-CONVERTER-CHANNEL).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.9") (statement "As the tables print it (REQ-D-CONVERTER-RESET).")))
  (register_family (id "result") (count 1) (width_bits 11) (ids "ADCH and ADCL") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.9.3")
    (comment "The last result, and whether a new one may take its place (REQ-D-CONVERTER-BLOCK).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.9.3") (statement "As the tables print it (REQ-D-CONVERTER-RESET).")))
  (register_family (id "complete") (count 1) (width_bits 1) (ids "ADIF") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.9.2")
    (comment "A conversion has ended (REQ-D-CONVERTER-COMPLETE).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.9.2") (statement "As the table prints it (REQ-D-CONVERTER-RESET).")))
  (register_family (id "prescaler") (count 1) (width_bits 7) (ids "the prescaler") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.4; Figure 24-3")
    (comment "The cycles since it started, modulo 128 (REQ-D-CONVERTER-CLOCK).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.4; Figure 24-3") (statement "It 'is continuously reset when ADEN is low'.")))
  (register_family (id "conversion") (count 1) (width_bits 25) (ids "the conversion logic") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.4; Figure 24-1")
    (comment "The choice at the start, the half periods that are left, and the voltage that was taken (REQ-D-CONVERTER-SAMPLE).")
    (reset (value "none") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.4; Figure 24-1") (statement "ADSC is 0.")))
  (register_family (id "warm") (count 1) (width_bits 1) (ids "the conversion logic") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.9.2")
    (comment "Whether the next conversion is the first one (REQ-D-CONVERTER-FIRST).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.9.2") (statement "ADEN is 0.")))
  (register_family (id "trigger") (count 1) (width_bits 1) (ids "the edge detector") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.3; Figure 24-2")
    (comment "The flag of the chosen source in the last cycle (REQ-D-CONVERTER-TRIGGER-EDGE).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §24.3; Figure 24-2") (statement "The next cycle sees it.")))
  (hidden_state_census
    (question "What must a model hold to give the result that the chip gives, at the time at which it does?")
    (answer "The registers, the prescaler, and the conversion on its way.")
    (candidates
      (checked (candidate "the choice of the channel at the start") (present true) (why "A change during the conversion counts for the next one (REQ-D-CONVERTER-LOCK).")))
    (candidates
      (checked (candidate "that ADCL was read") (present true) (why "The next result is lost then (REQ-D-CONVERTER-BLOCK).")))
    (candidates
      (checked (candidate "the bits as they are found, one by one") (present false) (why "Nobody sees them before the end (Figure 24-5).")))
    (candidates
      (checked (candidate "the charge that is held") (present false) (why "The number is known when the voltage is taken.")))
    (consequence "The model's state is four registers, a result, a prescaler, and one conversion.")))
