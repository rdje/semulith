;; registers.sexp — where the registers of `rp2350-ticks-lab-v0` (MCU-RP2350.2, 2026-12-31) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-ticks-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2350-ticks-lab-v0")
  (note "The eighteen words that Table 617 names. Each is there four times (REQ-D-TICKS-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-TICKS-NARROW-WRITE, REQ-D-TICKS-NARROW-READ).")
  (register (id "ctrl") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (each (of "group") (first 0) (apart 0xc) (count 6)) (requirement "REQ-D-TICKS-MAP"))
  (register (id "cycles") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (each (of "group") (first 0) (apart 0xc) (count 6)) (requirement "REQ-D-TICKS-MAP"))
  (register (id "count") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (each (of "group") (first 0) (apart 0xc) (count 6)) (requirement "REQ-D-TICKS-MAP")))
