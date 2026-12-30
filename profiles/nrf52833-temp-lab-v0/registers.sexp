;; registers.sexp — where the registers of `nrf52833-temp-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-temp-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-temp-lab-v0")
  (note "Offsets from the base of the sensor, 0x4000_C000. Every register has 32 bits and is reached by a word.")
  (register (id "start") (at 0x0) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-TEMP-MEASURES"))
  (register (id "stop") (at 0x4) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-TEMP-STOPS"))
  (register (id "datardy") (at 0x100) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-TEMP-MEASURES"))
  (register (id "intenset") (at 0x304) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-TEMP-ENABLE"))
  (register (id "intenclr") (at 0x308) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-TEMP-ENABLE"))
  (register (id "temp") (at 0x508) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-TEMP-UNIT"))
  (register (id "a") (at 0x520) (width_bits 32) (access_bits 32) (access read-write) (each (of "part") (first 0) (apart 0x4) (count 6)) (requirement "REQ-D-TEMP-CURVE"))
  (register (id "b") (at 0x540) (width_bits 32) (access_bits 32) (access read-write) (each (of "part") (first 0) (apart 0x4) (count 6)) (requirement "REQ-D-TEMP-CURVE"))
  (register (id "t") (at 0x560) (width_bits 32) (access_bits 32) (access read-write) (each (of "border") (first 0) (apart 0x4) (count 5)) (requirement "REQ-D-TEMP-CURVE")))
