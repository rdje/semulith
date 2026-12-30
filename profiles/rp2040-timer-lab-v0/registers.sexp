;; registers.sexp — where the registers of `rp2040-timer-lab-v0` (MCU-RP2040.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-timer-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2040-timer-lab-v0")
  (note "The 17 words that Table 527 names. Each is there four times (REQ-D-TIMER-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-TIMER-NARROW-WRITE, REQ-D-TIMER-NARROW-READ).")
  (register (id "timehw") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "timelw") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "timehr") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-TIMER-MAP"))
  (register (id "timelr") (at 0xc) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-TIMER-MAP"))
  (register (id "alarm0") (at 0x10) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "alarm1") (at 0x14) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "alarm2") (at 0x18) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "alarm3") (at 0x1c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "armed") (at 0x20) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "timerawh") (at 0x24) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-TIMER-MAP"))
  (register (id "timerawl") (at 0x28) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-TIMER-MAP"))
  (register (id "dbgpause") (at 0x2c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "pause") (at 0x30) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "intr") (at 0x34) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "inte") (at 0x38) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "intf") (at 0x3c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-TIMER-MAP"))
  (register (id "ints") (at 0x40) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-TIMER-MAP")))
