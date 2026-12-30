;; registers.sexp — where the registers of `rp2040-xosc-lab-v0` (MCU-RP2040.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-xosc-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2040-xosc-lab-v0")
  (note "The five words that Table 258 names. Each is there four times (REQ-D-XOSC-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-XOSC-NARROW-WRITE, REQ-D-XOSC-NARROW-READ).")
  (register (id "ctrl") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC-MAP"))
  (register (id "status") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC-MAP"))
  (register (id "dormant") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC-MAP"))
  (register (id "startup") (at 0xc) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC-MAP"))
  (register (id "count") (at 0x1c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC-MAP")))
