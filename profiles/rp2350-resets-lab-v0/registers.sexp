;; registers.sexp — where the registers of `rp2350-resets-lab-v0` (MCU-RP2350.2, 2026-12-31) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-resets-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2350-resets-lab-v0")
  (note "The three words that Table 534 names. Each is there four times (REQ-D-RST2-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-RST2-NARROW-WRITE, REQ-D-RST2-NARROW-READ).")
  (register (id "reset") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-RST2-MAP"))
  (register (id "wdsel") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-RST2-MAP"))
  (register (id "reset_done") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-RST2-MAP")))
