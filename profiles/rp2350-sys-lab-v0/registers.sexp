;; registers.sexp — where the registers of `rp2350-sys-lab-v0` (MCU-RP2350.2, 2026-12-31) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-sys-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2350-sys-lab-v0")
  (note "The eleven words that Tables 1306, 1311 and 1318 name. Each is there four times (REQ-D-SYS2-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-SYS2-NARROW-WRITE, REQ-D-SYS2-NARROW-READ).")
  (register (id "chip_id") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS2-MAP"))
  (register (id "package_sel") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS2-MAP"))
  (register (id "platform") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS2-MAP"))
  (register (id "gitref_rp2350") (at 0x14) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS2-MAP"))
  (register (id "proc_config") (at 0x8000) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS2-MAP"))
  (register (id "proc_in_sync_bypass") (at 0x8004) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS2-MAP"))
  (register (id "proc_in_sync_bypass_hi") (at 0x8008) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS2-MAP"))
  (register (id "dbgforce") (at 0x800c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS2-MAP"))
  (register (id "mempowerdown") (at 0x8010) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS2-MAP"))
  (register (id "auxctrl") (at 0x8014) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS2-MAP"))
  (register (id "tbman_platform") (at 0x160000) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS2-MAP")))
