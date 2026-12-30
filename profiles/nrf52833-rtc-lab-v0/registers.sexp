;; registers.sexp — where the registers of `nrf52833-rtc-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-rtc-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-rtc-lab-v0")
  (note "Offsets from the base of a counter: 0x4000_b000 for the one with three registers for compares, and 0x4001_1000 and 0x4002_4000 for those with four. The table is that of the last two. Every register has 32 bits and is reached by a word.")
  (register (id "start") (at 0x0) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-RTC-STARTS"))
  (register (id "stop") (at 0x4) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-RTC-STARTS"))
  (register (id "clear") (at 0x8) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-RTC-CLEARS"))
  (register (id "trigovrflw") (at 0xc) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-RTC-NEAR-THE-END"))
  (register (id "tick") (at 0x100) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-TICK"))
  (register (id "ovrflw") (at 0x104) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-OVERFLOW"))
  (register (id "compare") (at 0x140) (width_bits 32) (access_bits 32) (access read-write) (each (of "register") (first 0) (apart 0x4) (count 4)) (requirement "REQ-D-RTC-COMPARE"))
  (register (id "intenset") (at 0x304) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-ENABLE"))
  (register (id "intenclr") (at 0x308) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-ENABLE"))
  (register (id "evten") (at 0x340) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-ROUTE"))
  (register (id "evtenset") (at 0x344) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-ROUTE-SINGLE"))
  (register (id "evtenclr") (at 0x348) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-ROUTE-SINGLE"))
  (register (id "counter") (at 0x504) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-RTC-COUNTER"))
  (register (id "prescaler") (at 0x508) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-RATE"))
  (register (id "cc") (at 0x540) (width_bits 32) (access_bits 32) (access read-write) (each (of "register") (first 0) (apart 0x4) (count 4)) (requirement "REQ-D-RTC-COMPARE")))
