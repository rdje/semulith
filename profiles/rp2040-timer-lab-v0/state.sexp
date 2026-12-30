;; state.sexp — the state of `rp2040-timer-lab-v0` (MCU-RP2040.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-timer-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2040-timer-lab-v0")
  (note "The time, the half that a read has kept and the one that a write has, the alarms, and the bits for pauses and interrupts.")
  (register_family (id "time") (count 1) (width_bits 64) (ids "TIMERAWH, TIMERAWL") (authority architecture) (source "RP2040 data sheet 3184e62 §4.6.2")
    (comment "The number of ticks.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 §4.6.2") (statement "As the tables say (REQ-D-TIMER-RESET).")))
  (register_family (id "kept") (count 1) (width_bits 33) (ids "TIMEHR") (authority architecture) (source "RP2040 data sheet 3184e62 §4.6.4.1")
    (comment "The upper half that a read of TIMELR has kept, and whether one has.")
    (reset (value "none") (authority architecture) (source "RP2040 data sheet 3184e62 §4.6.4.1") (statement "TIMEHR reads the upper half as it is (REQ-D-TIMER-LATCH-END).")))
  (register_family (id "low") (count 1) (width_bits 32) (ids "TIMELW") (authority architecture) (source "RP2040 data sheet 3184e62 Table 529")
    (comment "The lower half that waits for the upper one.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Table 529") (statement "As the table says (REQ-D-TIMER-RESET).")))
  (register_family (id "alarms") (count 4) (width_bits 32) (ids "ALARM0 to ALARM3") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 532 to 535")
    (comment "The time of each alarm.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 532 to 535") (statement "As the tables say (REQ-D-TIMER-RESET).")))
  (register_family (id "flags") (count 4) (width_bits 4) (ids "ARMED, INTR, INTE and INTF") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 536 and 541 to 543")
    (comment "For each alarm whether it is armed, has fired, interrupts, and is forced to.")
    (reset (value "0") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 536 and 541 to 543") (statement "As the tables say (REQ-D-TIMER-RESET).")))
  (register_family (id "pauses") (count 1) (width_bits 3) (ids "PAUSE and DBGPAUSE") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 539 and 540")
    (comment "What stops the time.")
    (reset (value "DBG0 and DBG1 set") (authority architecture) (source "RP2040 data sheet 3184e62 Tables 539 and 540") (statement "As the tables say (REQ-D-TIMER-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read and every alarm?")
    (answer "When the watchdog block makes a tick, and which processor is in debug mode.")
    (candidates
      (checked (candidate "the upper half that a read keeps") (present true) (why "TIMEHR reads it later (REQ-D-TIMER-LATCH).")))
    (candidates
      (checked (candidate "the lower half that a write keeps") (present true) (why "A write to TIMEHW uses it (REQ-D-TIMER-SET).")))
    (candidates
      (checked (candidate "the part of a microsecond that has passed") (present false) (why "The watchdog block counts it, and gives a tick (REQ-D-TIMER-COUNT).")))
    (consequence "The model's state is the time, the two halves in waiting, the alarms, and a few flags.")))
