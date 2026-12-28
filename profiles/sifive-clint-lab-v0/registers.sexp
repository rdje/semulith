;; registers.sexp — where the registers of `sifive-clint-lab-v0` are (BOARD-COMPOSE.2). `python3 scripts/check_sexp_schema.py profiles/sifive-clint-lab-v0/registers.sexp schema/registers.sexp`

(registers (profile_id "sifive-clint-lab-v0")
  (note "One msip and one mtimecmp for each hart, and one mtime. The places of harts that the board does not have are reserved.")
  (register (id "msip") (at 0x0) (width_bits 32) (access_bits 32) (access read-write) (each (of "hart") (first 0) (apart 0x4) (count-of harts)) (requirement "REQ-D-CLINT-MAP"))
  (register (id "mtimecmp") (at 0x4000) (width_bits 64) (access_bits 32) (access_bits 64) (access read-write) (each (of "hart") (first 0) (apart 0x8) (count-of harts)) (requirement "REQ-D-CLINT-MAP"))
  (register (id "mtime") (at 0xbff8) (width_bits 64) (access_bits 32) (access_bits 64) (access read-write) (requirement "REQ-D-CLINT-MAP")))
