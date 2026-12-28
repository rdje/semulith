;; registers.sexp — where the registers of `sifive-pwm-lab-v0` (MCU-FE310.2, 2026-12-28) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-pwm-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "sifive-pwm-lab-v0")
  (note "The words of Table 91 that are not reserved. pwms is marked RW there (REQ-D-PWM-PWMS-WRITE).")
  (register (id "pwmcfg") (at 0x0) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PWM-MAP"))
  (register (id "pwmcount") (at 0x8) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PWM-MAP"))
  (register (id "pwms") (at 0x10) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-PWM-PWMS-WRITE"))
  (register (id "pwmcmp") (at 0x20) (width_bits 32) (access_bits 32) (access read-write) (each (of "comparator") (first 0) (apart 0x4) (count 4)) (requirement "REQ-D-PWM-MAP")))
