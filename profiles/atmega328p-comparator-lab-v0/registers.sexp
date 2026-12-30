;; registers.sexp — where the registers of `atmega328p-comparator-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-comparator-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-comparator-lab-v0")
  (note "The two registers, by their addresses among the data (REQ-D-COMPARATOR-MAP).")
  (register (id "acsr") (at 0x50) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-COMPARATOR-MAP"))
  (register (id "didr1") (at 0x7f) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-COMPARATOR-MAP")))
