;; state.sexp — the state of `atmega328p-timer2-lab-v0` (MCU-AVR.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer2-lab-v0/state.sexp schema/state.sexp

(state (profile_id "atmega328p-timer2-lab-v0")
  (note "Eight registers and the state of timer 0, a prescaler of ten bits, five stores that can wait, and the flags on their way to the program.")
  (register_family (id "timer") (count 1) (width_bits 0) (ids "the state of timer 0") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.4 to §18.7")
    (comment "Its registers, the compare values in effect, the outputs, the direction, and whether a match is blocked (REQ-D-TIMER2-COUNT).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.4 to §18.7") (statement "As there (REQ-D-TIMER2-RESET).")))
  (register_family (id "assr") (count 1) (width_bits 2) (ids "EXCLK and AS2") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.11.8")
    (comment "What the timer runs on (REQ-D-TIMER2-CRYSTAL).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.11.8") (statement "As §18.11.8 prints it (REQ-D-TIMER2-RESET).")))
  (register_family (id "prescaler") (count 1) (width_bits 10) (ids "the prescaler") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.10; Figure 18-12")
    (comment "The counter from which the six rates come (REQ-D-TIMER2-RATES).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.10; Figure 18-12") (statement "The data sheet gives no value, and this one is the choice of the laboratory (REQ-D-TIMER2-PHASE).")))
  (register_family (id "waiting") (count 5) (width_bits 10) (ids "the temporary registers") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.9")
    (comment "A value, and how many edges it still waits (REQ-D-TIMER2-WAITS).")
    (reset (value "nothing waits") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.9") (statement "Nothing has been written.")))
  (register_family (id "shown") (count 1) (width_bits 8) (ids "TCNT2 as the program reads it") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.9")
    (comment "The counter at the last edge that the chip was awake for (REQ-D-TIMER2-READ-AFTER-SLEEP).")
    (reset (value "0") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.9") (statement "As TCNT2 (REQ-D-TIMER2-RESET).")))
  (register_family (id "flags") (count 5) (width_bits 3) (ids "flags on their way") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.9")
    (comment "Those of the last clock of the timer, those that wait for cycles of the chip, and those that wake it (REQ-D-TIMER2-FLAG-TIME).")
    (reset (value "none") (authority architecture) (source "ATmega328P data sheet DS40002061A §18.9") (statement "Nothing has happened.")))
  (hidden_state_census
    (question "What must a model hold beside the state of timer 0?")
    (answer "What the timer runs on, a prescaler, the stores that wait, the counter as it is read, and the flags on their way.")
    (candidates
      (checked (candidate "a prescaler") (present true) (why "The other timers share theirs, and this one is apart (REQ-D-TIMER2-RATES).")))
    (candidates
      (checked (candidate "the stores that wait") (present true) (why "A program sees in ASSR when they have taken effect (REQ-D-TIMER2-BUSY).")))
    (candidates
      (checked (candidate "the counter as it is read") (present true) (why "After a sleep it is behind (REQ-D-TIMER2-READ-AFTER-SLEEP).")))
    (candidates
      (checked (candidate "the flags on their way") (present true) (why "They take a clock of the timer and three cycles (REQ-D-TIMER2-FLAG-TIME).")))
    (candidates
      (checked (candidate "the frequency of the crystal") (present false) (why "The owner of the block knows when an edge comes, and says so.")))
    (consequence "The model's state is that of timer 0, and what lies between the crystal and the program.")))
