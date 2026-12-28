;; registers.sexp — where the registers of `sifive-gpio-lab-v0` (MCU-FE310.2, 2026-12-28) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-gpio-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "sifive-gpio-lab-v0")
  (note "The seventeen words of Table 52. The table does not say which can be written; for input_val the text only speaks of reading (REQ-D-GPIO-INPUT-VAL-WRITE).")
  (register (id "input_val") (at 0x0) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-GPIO-MAP"))
  (register (id "input_en") (at 0x4) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "output_en") (at 0x8) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "output_val") (at 0xc) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "pue") (at 0x10) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "ds") (at 0x14) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "rise_ie") (at 0x18) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "rise_ip") (at 0x1c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "fall_ie") (at 0x20) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "fall_ip") (at 0x24) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "high_ie") (at 0x28) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "high_ip") (at 0x2c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "low_ie") (at 0x30) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "low_ip") (at 0x34) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "iof_en") (at 0x38) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "iof_sel") (at 0x3c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP"))
  (register (id "out_xor") (at 0x40) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-GPIO-MAP")))
