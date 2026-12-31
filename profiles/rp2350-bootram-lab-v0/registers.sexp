;; registers.sexp — where the registers of `rp2350-bootram-lab-v0` (MCU-RP2350.2, 2026-12-31) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-bootram-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "rp2350-bootram-lab-v0")
  (note "The eleven words that Table 435 names. Each is there four times (REQ-D-BOOTRAM-ALIAS), and is reached by 8, 16 and 32 bits (REQ-D-BOOTRAM-NARROW-WRITE, REQ-D-BOOTRAM-NARROW-READ).")
  (register (id "write_once0") (at 0x800) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "write_once1") (at 0x804) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "bootlock_stat") (at 0x808) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "bootlock0") (at 0x80c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "bootlock1") (at 0x810) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "bootlock2") (at 0x814) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "bootlock3") (at 0x818) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "bootlock4") (at 0x81c) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "bootlock5") (at 0x820) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "bootlock6") (at 0x824) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP"))
  (register (id "bootlock7") (at 0x828) (width_bits 32) (access_bits 8) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-BOOTRAM-MAP")))
