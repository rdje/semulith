;; registers.sexp — where the registers of `nrf52833-acl-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-acl-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-acl-lab-v0")
  (note "Offsets from 0x4001_e000, which is also the base of the controller of the flash: its registers stand before 0x800. Every register has 32 bits and is reached by a word.")
  (register (id "addr") (at 0x800) (width_bits 32) (access_bits 32) (access read-write) (each (of "region") (first 0) (apart 0x10) (count 8)) (requirement "REQ-D-ACL-REGION"))
  (register (id "size") (at 0x804) (width_bits 32) (access_bits 32) (access read-write) (each (of "region") (first 0) (apart 0x10) (count 8)) (requirement "REQ-D-ACL-REGION"))
  (register (id "perm") (at 0x808) (width_bits 32) (access_bits 32) (access read-write) (each (of "region") (first 0) (apart 0x10) (count 8)) (requirement "REQ-D-ACL-WRITE-PROTECT")))
