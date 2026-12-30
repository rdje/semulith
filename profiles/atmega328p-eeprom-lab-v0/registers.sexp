;; registers.sexp — where the registers of `atmega328p-eeprom-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-eeprom-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-eeprom-lab-v0")
  (note "The seven registers, by their addresses among the data (REQ-D-EEPROM-MAP).")
  (register (id "gpior0") (at 0x3e) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EEPROM-MAP"))
  (register (id "eecr") (at 0x3f) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EEPROM-MAP"))
  (register (id "eedr") (at 0x40) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EEPROM-MAP"))
  (register (id "eearl") (at 0x41) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EEPROM-MAP"))
  (register (id "eearh") (at 0x42) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EEPROM-MAP"))
  (register (id "gpior1") (at 0x4a) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EEPROM-MAP"))
  (register (id "gpior2") (at 0x4b) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EEPROM-MAP")))
