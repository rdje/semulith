;; registers.sexp — where the registers of `rp2040-pll-lab-v0` (MCU-RP2040.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-pll-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2040-pll-lab-v0")
  (note "The four words that Table 274 names. Each is there four times (REQ-D-PLL-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-PLL-NARROW-WRITE, REQ-D-PLL-NARROW-READ).")
  (register (id "cs") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-PLL-MAP"))
  (register (id "pwr") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-PLL-MAP"))
  (register (id "fbdiv_int") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-PLL-MAP"))
  (register (id "prim") (at 0xc) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-PLL-MAP")))
