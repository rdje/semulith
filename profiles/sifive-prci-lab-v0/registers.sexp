;; registers.sexp — where the registers of `sifive-prci-lab-v0` (MCU-FE310.2, 2026-12-28) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-prci-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "sifive-prci-lab-v0")
  (note "The five words that Table 8 names. procmoncfg has no description, so its access is a choice (REQ-D-PRCI-PROCMON).")
  (register (id "hfrosccfg") (at 0x0) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PRCI-MAP"))
  (register (id "hfxosccfg") (at 0x4) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PRCI-MAP"))
  (register (id "pllcfg") (at 0x8) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PRCI-MAP"))
  (register (id "plloutdiv") (at 0xc) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PRCI-MAP"))
  (register (id "procmoncfg") (at 0xf0) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PRCI-PROCMON")))
