;; registers.sexp — where the registers of `atmega328p-usart-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-usart-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-usart-lab-v0")
  (note "The registers of the serial port, by their addresses among the data (REQ-D-USART-MAP).")
  (register (id "ucsr0a") (at 0xc0) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-USART-MAP"))
  (register (id "ucsr0b") (at 0xc1) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-USART-MAP"))
  (register (id "ucsr0c") (at 0xc2) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-USART-MAP"))
  (register (id "ubrr0l") (at 0xc4) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-USART-MAP"))
  (register (id "ubrr0h") (at 0xc5) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-USART-MAP"))
  (register (id "udr0") (at 0xc6) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-USART-MAP")))
