;; registers.sexp — where the registers of `nrf52833-wdt-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-wdt-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-wdt-lab-v0")
  (note "Offsets from the base of the watchdog, 0x4001_0000. Every register has 32 bits and is reached by a word.")
  (register (id "start") (at 0x0) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-WDT-STARTS"))
  (register (id "timeout") (at 0x100) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-WDT-TIME"))
  (register (id "intenset") (at 0x304) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-WDT-ENABLE"))
  (register (id "intenclr") (at 0x308) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-WDT-ENABLE"))
  (register (id "runstatus") (at 0x400) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-WDT-RUNSTATUS"))
  (register (id "reqstatus") (at 0x404) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-WDT-REQSTATUS"))
  (register (id "crv") (at 0x504) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-WDT-STARTS"))
  (register (id "rren") (at 0x508) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-WDT-RELOAD-DISABLED"))
  (register (id "config") (at 0x50c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-WDT-SLEEP"))
  (register (id "rr") (at 0x600) (width_bits 32) (access_bits 32) (access write) (each (of "request") (first 0) (apart 0x4) (count 8)) (requirement "REQ-D-WDT-RELOAD")))
