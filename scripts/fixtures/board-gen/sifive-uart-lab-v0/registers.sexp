(registers (profile_id "sifive-uart-lab-v0")
  (note "A frozen part for the controls.")
  (register (id "txdata") (at 0x0) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-UART-MAP"))
  (register (id "div") (at 0x18) (width_bits 32) (access_bits 32) (access read-write) (requirement "REQ-D-UART-MAP")))
