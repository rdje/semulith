;; registers.sexp — where the registers of `sifive-uart-lab-v0` are (BOARD-COMPOSE.2). `python3 scripts/check_sexp_schema.py profiles/sifive-uart-lab-v0/registers.sexp schema/registers.sexp`

(registers (profile_id "sifive-uart-lab-v0")
  (note "The seven registers of FU540-C000 Table 59.")
  (register (id "txdata") (at 0x0) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-UART-MAP"))
  (register (id "rxdata") (at 0x4) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-UART-MAP"))
  (register (id "txctrl") (at 0x8) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-UART-MAP"))
  (register (id "rxctrl") (at 0xc) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-UART-MAP"))
  (register (id "ie") (at 0x10) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-UART-MAP"))
  (register (id "ip") (at 0x14) (width_bits 32) (access_bits 32) (access read) (requirement "REQ-D-UART-MAP"))
  (register (id "div") (at 0x18) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-UART-MAP")))
