;; state.sexp — the state of `rp2350-timer-lab-v0` (MCU-RP2350.2, 2026-12-31).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-timer-lab-v0/state.sexp schema/state.sexp

(state (profile_id "rp2350-timer-lab-v0")
  (note "The time, the half that a read has kept and the one that a write has, the alarms, and the bits for pauses, the lock, the source and the interrupts.")
  (register_family (id "time") (count 1) (width_bits 64) (ids "TIMERAWH, TIMERAWL") (authority architecture) (source "RP2350 data sheet d126e9e §12.8.2")
    (comment "The number of ticks.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e §12.8.2") (statement "As the tables say (REQ-D-TIMER2-RESET).")))
  (register_family (id "kept") (count 1) (width_bits 33) (ids "TIMEHR") (authority architecture) (source "RP2350 data sheet d126e9e §12.8.4.1")
    (comment "The upper half that a read of TIMELR has kept, and whether one has.")
    (reset (value "none") (authority architecture) (source "RP2350 data sheet d126e9e §12.8.4.1") (statement "TIMEHR reads the upper half as it is (REQ-D-TIMER2-LATCH-END).")))
  (register_family (id "low") (count 1) (width_bits 32) (ids "TIMELW") (authority architecture) (source "RP2350 data sheet d126e9e Table 1229")
    (comment "The lower half that waits for the upper one.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Table 1229") (statement "As the table says (REQ-D-TIMER2-RESET).")))
  (register_family (id "alarms") (count 4) (width_bits 32) (ids "ALARM0 to ALARM3") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1232 to 1235")
    (comment "The time of each alarm.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1232 to 1235") (statement "As the tables say (REQ-D-TIMER2-RESET).")))
  (register_family (id "flags") (count 4) (width_bits 4) (ids "ARMED, INTR, INTE and INTF") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1236 and 1243 to 1245")
    (comment "For each alarm whether it is armed, has fired, interrupts, and is forced to.")
    (reset (value "0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1236 and 1243 to 1245") (statement "As the tables say (REQ-D-TIMER2-RESET).")))
  (register_family (id "pauses") (count 1) (width_bits 3) (ids "PAUSE and DBGPAUSE") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1239 and 1240")
    (comment "What stops the time.")
    (reset (value "DBG0 and DBG1 set") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1239 and 1240") (statement "As the tables say (REQ-D-TIMER2-RESET).")))
  (register_family (id "mode") (count 2) (width_bits 1) (ids "LOCKED and SOURCE") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1241 and 1242")
    (comment "Whether it is locked, and whether it counts cycles.")
    (reset (value "0, 0") (authority architecture) (source "RP2350 data sheet d126e9e Tables 1241 and 1242") (statement "As the tables say (REQ-D-TIMER2-RESET).")))
  (hidden_state_census
    (question "What must a model hold beside the registers to give every read and every alarm?")
    (answer "How many ticks and cycles have passed, and which processor is in debug mode.")
    (candidates
      (checked (candidate "the upper half that a read keeps") (present true) (why "TIMEHR reads it later (REQ-D-TIMER2-LATCH).")))
    (candidates
      (checked (candidate "the lower half that a write keeps") (present true) (why "A write to TIMEHW uses it (REQ-D-TIMER2-SET).")))
    (candidates
      (checked (candidate "the part of a microsecond that has passed") (present false) (why "Another block counts it, and gives a tick (REQ-D-TIMER2-COUNT).")))
    (consequence "The model's state is the time, the two halves in waiting, the alarms, and a few flags.")))
