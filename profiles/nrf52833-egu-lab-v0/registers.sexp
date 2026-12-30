;; registers.sexp — where the registers of `nrf52833-egu-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-egu-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-egu-lab-v0")
  (note "Offsets from the base of a generator. The chip has six, from 0x4001_4000 on, 4 KiB apart. Every register has 32 bits and is reached by a word.")
  (register (id "trigger") (at 0x0) (width_bits 32) (access_bits 32) (access write) (each (of "task") (first 0) (apart 0x4) (count 16)) (requirement "REQ-D-EGU-TASK"))
  (register (id "triggered") (at 0x100) (width_bits 32) (access_bits 32) (access read-write) (each (of "event") (first 0) (apart 0x4) (count 16)) (requirement "REQ-D-EGU-EVENT"))
  (register (id "inten") (at 0x300) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-EGU-INTERRUPT"))
  (register (id "intenset") (at 0x304) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-EGU-ENABLE"))
  (register (id "intenclr") (at 0x308) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-EGU-ENABLE")))
