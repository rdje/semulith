;; registers.sexp — where the registers of `atmega328p-timer2-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-timer2-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-timer2-lab-v0")
  (note "The registers of timer 2, by their addresses among the data (REQ-D-TIMER2-MAP).")
  (register (id "tifr2") (at 0x37) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER2-MAP"))
  (register (id "timsk2") (at 0x70) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER2-MAP"))
  (register (id "tccr2a") (at 0xb0) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER2-MAP"))
  (register (id "tccr2b") (at 0xb1) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER2-MAP"))
  (register (id "tcnt2") (at 0xb2) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER2-MAP"))
  (register (id "ocr2a") (at 0xb3) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER2-MAP"))
  (register (id "ocr2b") (at 0xb4) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER2-MAP"))
  (register (id "assr") (at 0xb6) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TIMER2-MAP")))
