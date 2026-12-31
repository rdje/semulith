;; registers.sexp — where the registers of `rp2350-psm-lab-v0` (MCU-RP2350.2, 2026-12-31) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-psm-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2350-psm-lab-v0")
  (note "The four words that Table 529 names. Each is there four times (REQ-D-PSM-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-PSM-NARROW-WRITE, REQ-D-PSM-NARROW-READ).")
  (register (id "frce_on") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-PSM-MAP"))
  (register (id "frce_off") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-PSM-MAP"))
  (register (id "wdsel") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-PSM-MAP"))
  (register (id "done") (at 0xc) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-PSM-MAP")))
