;; registers.sexp — where the registers of `rp2040-sys-lab-v0` (MCU-RP2040.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-sys-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2040-sys-lab-v0")
  (note "The eleven words that Tables 349, 353 and 361 name. Each is there four times (REQ-D-SYS-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-SYS-NARROW-WRITE, REQ-D-SYS-NARROW-READ).")
  (register (id "chip_id") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS-MAP"))
  (register (id "platform") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS-MAP"))
  (register (id "gitref_rp2040") (at 0x40) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS-MAP"))
  (register (id "proc0_nmi_mask") (at 0x4000) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS-MAP"))
  (register (id "proc1_nmi_mask") (at 0x4004) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS-MAP"))
  (register (id "proc_config") (at 0x4008) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS-MAP"))
  (register (id "proc_in_sync_bypass") (at 0x400c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS-MAP"))
  (register (id "proc_in_sync_bypass_hi") (at 0x4010) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS-MAP"))
  (register (id "dbgforce") (at 0x4014) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS-MAP"))
  (register (id "mempowerdown") (at 0x4018) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-SYS-MAP"))
  (register (id "tbman_platform") (at 0x6c000) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-SYS-MAP")))
