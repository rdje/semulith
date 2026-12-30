;; registers.sexp — where the registers of `nrf52833-ppi-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-ppi-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-ppi-lab-v0")
  (note "Offsets from 0x4001_f000. Every register has 32 bits and is reached by a word. The two tasks of a group stand one behind the other, and so do the two end points of a channel.")
  (register (id "enable") (at 0x0) (width_bits 32) (access_bits 32) (access write) (each (of "group") (first 0) (apart 0x8) (count 6)) (requirement "REQ-D-PPI-GROUP-ENABLE"))
  (register (id "disable") (at 0x4) (width_bits 32) (access_bits 32) (access write) (each (of "group") (first 0) (apart 0x8) (count 6)) (requirement "REQ-D-PPI-GROUP-DISABLE"))
  (register (id "chen") (at 0x500) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PPI-ENABLED"))
  (register (id "chenset") (at 0x504) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PPI-SINGLE"))
  (register (id "chenclr") (at 0x508) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PPI-SINGLE"))
  (register (id "eep") (at 0x510) (width_bits 32) (access_bits 32) (access read-write) (each (of "channel") (first 0) (apart 0x8) (count 20)) (requirement "REQ-D-PPI-CONNECTS"))
  (register (id "tep") (at 0x514) (width_bits 32) (access_bits 32) (access read-write) (each (of "channel") (first 0) (apart 0x8) (count 20)) (requirement "REQ-D-PPI-CONNECTS"))
  (register (id "chg") (at 0x800) (width_bits 32) (access_bits 32) (access read-write) (each (of "group") (first 0) (apart 0x4) (count 6)) (requirement "REQ-D-PPI-GROUP-ENABLE"))
  (register (id "fork") (at 0x910) (width_bits 32) (access_bits 32) (access read-write) (each (of "channel") (first 0) (apart 0x4) (count 32)) (requirement "REQ-D-PPI-FORK")))
