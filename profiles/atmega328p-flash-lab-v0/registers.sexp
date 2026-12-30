;; registers.sexp — where the registers of `atmega328p-flash-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-flash-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-flash-lab-v0")
  (note "The register, by its address among the data (REQ-D-FLASH-MAP).")
  (register (id "spmcsr") (at 0x57) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-FLASH-MAP")))
