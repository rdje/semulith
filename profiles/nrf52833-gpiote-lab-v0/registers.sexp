;; registers.sexp — where the registers of `nrf52833-gpiote-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-gpiote-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-gpiote-lab-v0")
  (note "Offsets from 0x4000_6000. Every register has 32 bits and is reached by a word.")
  (register (id "out") (at 0x0) (width_bits 32) (access_bits 32) (access write) (each (of "channel") (first 0) (apart 0x4) (count 8)) (requirement "REQ-D-PEV-OUT"))
  (register (id "set") (at 0x30) (width_bits 32) (access_bits 32) (access write) (each (of "channel") (first 0) (apart 0x4) (count 8)) (requirement "REQ-D-PEV-SET"))
  (register (id "clr") (at 0x60) (width_bits 32) (access_bits 32) (access write) (each (of "channel") (first 0) (apart 0x4) (count 8)) (requirement "REQ-D-PEV-SET"))
  (register (id "in") (at 0x100) (width_bits 32) (access_bits 32) (access read-write) (each (of "channel") (first 0) (apart 0x4) (count 8)) (requirement "REQ-D-PEV-EDGE"))
  (register (id "port") (at 0x17c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PEV-PORT"))
  (register (id "intenset") (at 0x304) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PEV-ENABLE"))
  (register (id "intenclr") (at 0x308) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PEV-ENABLE"))
  (register (id "config") (at 0x510) (width_bits 32) (access_bits 32) (access read-write) (each (of "channel") (first 0) (apart 0x4) (count 8)) (requirement "REQ-D-PEV-PIN")))
