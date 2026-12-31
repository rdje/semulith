;; registers.sexp — where the registers of `rp2350-xip-lab-v0` (MCU-RP2350.2, 2026-12-31) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-xip-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2350-xip-lab-v0")
  (note "The seven words that Table 439 names. Each is there four times (REQ-D-XIP2-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-XIP2-NARROW-WRITE, REQ-D-XIP2-NARROW-READ).")
  (register (id "ctrl") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XIP2-MAP"))
  (register (id "stat") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-XIP2-MAP"))
  (register (id "ctr_hit") (at 0xc) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XIP2-MAP"))
  (register (id "ctr_acc") (at 0x10) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XIP2-MAP"))
  (register (id "stream_addr") (at 0x14) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XIP2-MAP"))
  (register (id "stream_ctr") (at 0x18) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XIP2-MAP"))
  (register (id "stream_fifo") (at 0x1c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-XIP2-MAP")))
