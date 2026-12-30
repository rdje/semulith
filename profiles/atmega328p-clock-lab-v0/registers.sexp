;; registers.sexp — where the registers of `atmega328p-clock-lab-v0` (MCU-AVR.2, 2026-12-30) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/atmega328p-clock-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "atmega328p-clock-lab-v0")
  (note "The five registers, by their addresses among the data (REQ-D-CLOCK-MAP).")
  (register (id "smcr") (at 0x53) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-CLOCK-MAP"))
  (register (id "mcucr") (at 0x55) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-CLOCK-MAP"))
  (register (id "clkpr") (at 0x61) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-CLOCK-MAP"))
  (register (id "prr") (at 0x64) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-CLOCK-MAP"))
  (register (id "osccal") (at 0x66) (width_bits 8) (access_bits 8) (access read-write) (requirement "REQ-D-CLOCK-MAP")))
