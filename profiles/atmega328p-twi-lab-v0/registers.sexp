;; registers.sexp — where the registers of `atmega328p-twi-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-twi-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-twi-lab-v0")
  (note "The six registers, by their addresses among the data (REQ-D-TWI-MAP).")
  (register (id "twbr") (at 0xb8) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TWI-MAP"))
  (register (id "twsr") (at 0xb9) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TWI-MAP"))
  (register (id "twar") (at 0xba) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TWI-MAP"))
  (register (id "twdr") (at 0xbb) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TWI-MAP"))
  (register (id "twcr") (at 0xbc) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TWI-MAP"))
  (register (id "twamr") (at 0xbd) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-TWI-MAP")))
