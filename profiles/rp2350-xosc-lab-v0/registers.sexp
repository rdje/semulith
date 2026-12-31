;; registers.sexp — where the registers of `rp2350-xosc-lab-v0` (MCU-RP2350.2, 2026-12-31) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-xosc-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2350-xosc-lab-v0")
  (note "The five words that Table 598 names. Each is there four times (REQ-D-XOSC2-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-XOSC2-NARROW-WRITE, REQ-D-XOSC2-NARROW-READ).")
  (register (id "ctrl") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC2-MAP"))
  (register (id "status") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC2-MAP"))
  (register (id "dormant") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC2-MAP"))
  (register (id "startup") (at 0xc) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC2-MAP"))
  (register (id "count") (at 0x10) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-XOSC2-MAP")))
