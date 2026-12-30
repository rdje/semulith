;; registers.sexp — where the registers of `rp2040-watchdog-lab-v0` (MCU-RP2040.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-watchdog-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2040-watchdog-lab-v0")
  (note "The twelve words that Table 545 names. Each is there four times (REQ-D-WATCHDOG-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-WATCHDOG-NARROW-WRITE, REQ-D-WATCHDOG-NARROW-READ).")
  (register (id "ctrl") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "load") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "reason") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "scratch0") (at 0xc) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "scratch1") (at 0x10) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "scratch2") (at 0x14) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "scratch3") (at 0x18) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "scratch4") (at 0x1c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "scratch5") (at 0x20) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "scratch6") (at 0x24) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "scratch7") (at 0x28) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP"))
  (register (id "tick") (at 0x2c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-WATCHDOG-MAP")))
