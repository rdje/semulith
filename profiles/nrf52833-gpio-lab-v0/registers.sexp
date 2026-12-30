;; registers.sexp — where the registers of `nrf52833-gpio-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-gpio-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-gpio-lab-v0")
  (note "Offsets from 0x5000_0000 for P0 and from 0x5000_0300 for P1. Both share a block of 4 KiB, and their registers do not overlap. Every register has 32 bits and is reached by a word. The registers of single pins are one array.")
  (register (id "out") (at 0x504) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PIN-LEVEL"))
  (register (id "outset") (at 0x508) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PIN-SINGLE"))
  (register (id "outclr") (at 0x50c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PIN-SINGLE"))
  (register (id "in") (at 0x510) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-PIN-IN"))
  (register (id "dir") (at 0x514) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PIN-LEVEL"))
  (register (id "dirset") (at 0x518) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PIN-SINGLE"))
  (register (id "dirclr") (at 0x51c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PIN-SINGLE"))
  (register (id "latch") (at 0x520) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PIN-LATCH"))
  (register (id "detectmode") (at 0x524) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PIN-LATCH-MODE"))
  (register (id "pin_cnf") (at 0x700) (width_bits 32) (access_bits 32) (access read-write) (each (of "pin") (first 0) (apart 0x4) (count 32)) (requirement "REQ-D-PIN-DRIVE")))
