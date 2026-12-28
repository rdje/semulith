;; registers.sexp — where the registers of `sifive-test-lab-v0` are (BOARD-COMPOSE.2). `python3 scripts/check_sexp_schema.py profiles/sifive-test-lab-v0/registers.sexp schema/registers.sexp`

(registers (profile_id "sifive-test-lab-v0")
  (note "One register. A program writes it and learns nothing from a read.")
  (register (id "finisher") (at 0x0) (width_bits 32) (access_bits 16) (access_bits 32) (access read-write) (requirement "REQ-D-FINISH-MAP")))
