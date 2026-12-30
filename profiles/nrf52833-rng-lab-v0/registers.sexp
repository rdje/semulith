;; registers.sexp — where the registers of `nrf52833-rng-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-rng-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-rng-lab-v0")
  (note "Offsets from the base of the generator, 0x4000_D000. Every register has 32 bits and is reached by a word.")
  (register (id "start") (at 0x0) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-RNG-STARTS"))
  (register (id "stop") (at 0x4) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-RNG-STOPS"))
  (register (id "valrdy") (at 0x100) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RNG-EACH"))
  (register (id "shorts") (at 0x200) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RNG-SHORTCUT"))
  (register (id "intenset") (at 0x304) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RNG-ENABLE"))
  (register (id "intenclr") (at 0x308) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RNG-ENABLE"))
  (register (id "config") (at 0x504) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RNG-CORRECTION"))
  (register (id "value") (at 0x508) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-RNG-OVERWRITTEN")))
