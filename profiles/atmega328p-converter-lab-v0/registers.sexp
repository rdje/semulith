;; registers.sexp — where the registers of `atmega328p-converter-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-converter-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-converter-lab-v0")
  (note "The six registers, by their addresses among the data (REQ-D-CONVERTER-MAP).")
  (register (id "adcl") (at 0x78) (width_bits 8) (access_bits 8) (access read) (requirement "REQ-D-CONVERTER-MAP"))
  (register (id "adch") (at 0x79) (width_bits 8) (access_bits 8) (access read) (requirement "REQ-D-CONVERTER-MAP"))
  (register (id "adcsra") (at 0x7a) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-CONVERTER-MAP"))
  (register (id "adcsrb") (at 0x7b) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-CONVERTER-MAP"))
  (register (id "admux") (at 0x7c) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-CONVERTER-MAP"))
  (register (id "didr0") (at 0x7e) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-CONVERTER-MAP")))
