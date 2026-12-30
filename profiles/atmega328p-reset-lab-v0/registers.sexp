;; registers.sexp — where the registers of `atmega328p-reset-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-reset-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-reset-lab-v0")
  (note "The two registers, by their addresses among the data (REQ-D-RESET-MAP).")
  (register (id "mcusr") (at 0x54) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-RESET-MAP"))
  (register (id "wdtcsr") (at 0x60) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-RESET-MAP")))
