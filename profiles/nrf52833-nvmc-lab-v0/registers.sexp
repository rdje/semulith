;; registers.sexp — where the registers of `nrf52833-nvmc-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-nvmc-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-nvmc-lab-v0")
  (note "Offsets from the base of the controller, 0x4001_e000. The flash itself begins at 0x0000_0000 and the settings of the user at 0x1000_1000. Every register has 32 bits and is reached by a word.")
  (register (id "ready") (at 0x400) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-NVMC-BUSY"))
  (register (id "readynext") (at 0x408) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-NVMC-WRITE-NEXT"))
  (register (id "config") (at 0x504) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-NVMC-WRITE"))
  (register (id "erasepage") (at 0x508) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-NVMC-ERASE"))
  (register (id "eraseall") (at 0x50c) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-NVMC-ERASE-ALL"))
  (register (id "erasepcr0") (at 0x510) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-NVMC-ERASE-OLD"))
  (register (id "eraseuicr") (at 0x514) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-NVMC-USER-ERASE"))
  (register (id "erasepagepartial") (at 0x518) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-NVMC-PART"))
  (register (id "erasepagepartialcfg") (at 0x51c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-NVMC-PART"))
  (register (id "icachecnf") (at 0x540) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-NVMC-CACHE"))
  (register (id "ihit") (at 0x548) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-NVMC-COUNT"))
  (register (id "imiss") (at 0x54c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-NVMC-COUNT")))
