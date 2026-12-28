;; registers.sexp — where the registers of `goldfish-rtc-lab-v0` (BOARD-COMPOSE.7, 2026-12-28) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/goldfish-rtc-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "goldfish-rtc-lab-v0")
  (note "The eight words that the code names, all of 32 bits. The word at 0x20 belongs to the block and is no register (REQ-D-RTC-OFFSET-OTHER).")
  (register (id "time_low") (at 0x0) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-MAP"))
  (register (id "time_high") (at 0x4) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-MAP"))
  (register (id "alarm_low") (at 0x8) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-MAP"))
  (register (id "alarm_high") (at 0xc) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-MAP"))
  (register (id "irq_enabled") (at 0x10) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-RTC-MAP"))
  (register (id "clear_alarm") (at 0x14) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-RTC-MAP"))
  (register (id "alarm_status") (at 0x18) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-RTC-MAP"))
  (register (id "clear_interrupt") (at 0x1c) (width_bits 32) (access_bits 32) (access write) (requirement "REQ-D-RTC-MAP")))
