;; registers.sexp — where the registers of `atmega328p-timer0-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer0-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-timer0-lab-v0")
  (note "The registers of timer 0, by their addresses among the data (REQ-D-TIMER0-MAP).")
  (register (id "tifr0") (at 0x35) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER0-MAP"))
  (register (id "tccr0a") (at 0x44) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER0-MAP"))
  (register (id "tccr0b") (at 0x45) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER0-MAP"))
  (register (id "tcnt0") (at 0x46) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER0-MAP"))
  (register (id "ocr0a") (at 0x47) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER0-MAP"))
  (register (id "ocr0b") (at 0x48) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER0-MAP"))
  (register (id "timsk0") (at 0x6e) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER0-MAP")))
