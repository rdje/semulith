;; registers.sexp — where the registers of `rp2040-vreg-lab-v0` (MCU-RP2040.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-vreg-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2040-vreg-lab-v0")
  (note "The three words that Table 188 names. Each is there four times (REQ-D-VREG-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-VREG-NARROW-WRITE, REQ-D-VREG-NARROW-READ).")
  (register (id "vreg") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-VREG-MAP"))
  (register (id "bod") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-VREG-MAP"))
  (register (id "chip_reset") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-VREG-MAP")))
