;; registers.sexp — where the registers of `atmega328p-port-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-port-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-port-lab-v0")
  (note "The three registers of a port, by their distance from the first one. The chip has three ports, B, C and D (REQ-D-PORT-MAP).")
  (register (id "pinx") (at 0x0) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-PORT-MAP"))
  (register (id "ddrx") (at 0x1) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-PORT-MAP"))
  (register (id "portx") (at 0x2) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-PORT-MAP")))
