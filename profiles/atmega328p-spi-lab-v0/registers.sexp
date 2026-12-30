;; registers.sexp — where the registers of `atmega328p-spi-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-spi-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-spi-lab-v0")
  (note "The three registers, by their addresses among the data (REQ-D-SPI-MAP).")
  (register (id "spcr") (at 0x4c) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "spsr") (at 0x4d) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-SPI-MAP"))
  (register (id "spdr") (at 0x4e) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-SPI-MAP")))
