;; registers.sexp — where the registers of `atmega328p-timer1-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer1-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-timer1-lab-v0")
  (note "The registers of timer 1, by their addresses among the data (REQ-D-TIMER1-MAP).")
  (register (id "tifr1") (at 0x36) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "timsk1") (at 0x6f) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "tccr1a") (at 0x80) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "tccr1b") (at 0x81) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "tccr1c") (at 0x82) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "tcnt1l") (at 0x84) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "tcnt1h") (at 0x85) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "icr1l") (at 0x86) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "icr1h") (at 0x87) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "ocr1al") (at 0x88) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "ocr1ah") (at 0x89) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "ocr1bl") (at 0x8a) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP"))
  (register (id "ocr1bh") (at 0x8b) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER1-MAP")))
