;; registers.sexp — where the registers of `rp2040-busctrl-lab-v0` (MCU-RP2040.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-busctrl-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2040-busctrl-lab-v0")
  (note "The ten words that Table 4 names. Each is there four times (REQ-D-BUSCTRL-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-BUSCTRL-NARROW-WRITE, REQ-D-BUSCTRL-NARROW-READ).")
  (register (id "bus_priority") (at 0x0) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BUSCTRL-MAP"))
  (register (id "bus_priority_ack") (at 0x4) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read) (requirement "REQ-D-BUSCTRL-MAP"))
  (register (id "perfctr0") (at 0x8) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BUSCTRL-MAP"))
  (register (id "perfsel0") (at 0xc) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BUSCTRL-MAP"))
  (register (id "perfctr1") (at 0x10) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BUSCTRL-MAP"))
  (register (id "perfsel1") (at 0x14) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BUSCTRL-MAP"))
  (register (id "perfctr2") (at 0x18) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BUSCTRL-MAP"))
  (register (id "perfsel2") (at 0x1c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BUSCTRL-MAP"))
  (register (id "perfctr3") (at 0x20) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BUSCTRL-MAP"))
  (register (id "perfsel3") (at 0x24) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BUSCTRL-MAP")))
