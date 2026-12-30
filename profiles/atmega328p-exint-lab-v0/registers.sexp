;; registers.sexp — where the registers of `atmega328p-exint-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-exint-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-exint-lab-v0")
  (note "The registers of the external interrupts, by their addresses among the data (REQ-D-EXINT-MAP).")
  (register (id "pcifr") (at 0x3b) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EXINT-MAP"))
  (register (id "eifr") (at 0x3c) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EXINT-MAP"))
  (register (id "eimsk") (at 0x3d) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EXINT-MAP"))
  (register (id "pcicr") (at 0x68) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EXINT-MAP"))
  (register (id "eicra") (at 0x69) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EXINT-MAP"))
  (register (id "pcmsk0") (at 0x6b) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EXINT-MAP"))
  (register (id "pcmsk1") (at 0x6c) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EXINT-MAP"))
  (register (id "pcmsk2") (at 0x6d) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-EXINT-MAP")))
