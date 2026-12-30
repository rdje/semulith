;; registers.sexp — where the registers of `nrf52833-timer-lab-v0` (MCU-NRF52833.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-timer-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "nrf52833-timer-lab-v0")
  (note "Offsets from the base of a timer: 0x4000_8000, 0x4000_9000 and 0x4000_a000 for those with four registers for compares, and 0x4001_a000 and 0x4001_b000 for those with six. The table is that of the last two. Every register has 32 bits and is reached by a word.")
  (register (id "start") (at 0x0) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-TIM-STARTS"))
  (register (id "stop") (at 0x4) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-TIM-STARTS"))
  (register (id "count") (at 0x8) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-TIM-COUNTER"))
  (register (id "clear") (at 0xc) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-TIM-CLEARS"))
  (register (id "shutdown") (at 0x10) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-TIM-SHUTDOWN"))
  (register (id "capture") (at 0x40) (width_bits 32) (access_bits 32) (access write) (each (of "register") (first 0) (apart 0x4) (count 6)) (requirement "REQ-D-TIM-CAPTURES"))
  (register (id "compare") (at 0x140) (width_bits 32) (access_bits 32) (access read-write) (each (of "register") (first 0) (apart 0x4) (count 6)) (requirement "REQ-D-TIM-COMPARES"))
  (register (id "shorts") (at 0x200) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-TIM-SHORTCUT"))
  (register (id "intenset") (at 0x304) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-TIM-ENABLE"))
  (register (id "intenclr") (at 0x308) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-TIM-ENABLE"))
  (register (id "mode") (at 0x504) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-TIM-COUNTER"))
  (register (id "bitmode") (at 0x508) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-TIM-WIDTH"))
  (register (id "prescaler") (at 0x510) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-TIM-RATE"))
  (register (id "cc") (at 0x540) (width_bits 32) (access_bits 32) (access read-write) (each (of "register") (first 0) (apart 0x4) (count 6)) (requirement "REQ-D-TIM-COMPARES")))
