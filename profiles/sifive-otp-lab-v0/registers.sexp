;; registers.sexp — where the registers of `sifive-otp-lab-v0` (MCU-FE310.2, 2026-12-28) are. A test compares them with the model.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/sifive-otp-lab-v0/registers.sexp schema/registers.sexp

(registers (profile_id "sifive-otp-lab-v0")
  (note "The words of Table 34. It has no attributes: otp_q is the output of the memory and is given as read-only (REQ-D-OTP-Q-WRITE).")
  (register (id "otp_lock") (at 0x0) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_ck") (at 0x4) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_oe") (at 0x8) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_sel") (at 0xc) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_we") (at 0x10) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_mr") (at 0x14) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_mrr") (at 0x18) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_mpp") (at 0x1c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_vrren") (at 0x20) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_vppen") (at 0x24) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_a") (at 0x28) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_d") (at 0x2c) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP"))
  (register (id "otp_q") (at 0x30) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-OTP-Q"))
  (register (id "otp_rsctrl") (at 0x34) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-OTP-MAP")))
