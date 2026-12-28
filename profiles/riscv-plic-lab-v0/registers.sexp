;; registers.sexp — where the registers of `riscv-plic-lab-v0` are (BOARD-COMPOSE.2). `python3 scripts/check_sexp_schema.py profiles/riscv-plic-lab-v0/registers.sexp schema/registers.sexp`

(registers (profile_id "riscv-plic-lab-v0")
  (note "How many of each there are is the board's: its sources and its contexts. A word of pending or enable bits has 32 sources, and source 0 is none.")
  (register (id "priority") (at 0x4) (width_bits 32) (access_bits 32) (access read-write) (each (of "source") (first 1) (apart 0x4) (count-of sources)) (requirement "REQ-D-PLIC-MAP"))
  (register (id "pending") (at 0x1000) (width_bits 32) (access_bits 32) (access read) (each (of "word") (first 0) (apart 0x4) (count-of source-words)) (requirement "REQ-D-PLIC-MAP"))
  (register (id "enable") (at 0x2000) (width_bits 32) (access_bits 32) (access read-write) (each (of "context") (first 0) (apart 0x80) (count-of contexts)) (each (of "word") (first 0) (apart 0x4) (count-of source-words)) (requirement "REQ-D-PLIC-MAP"))
  (register (id "threshold") (at 0x200000) (width_bits 32) (access_bits 32) (access read-write) (each (of "context") (first 0) (apart 0x1000) (count-of contexts)) (requirement "REQ-D-PLIC-MAP"))
  (register (id "claim") (at 0x200004) (width_bits 32) (access_bits 32) (access read-write) (each (of "context") (first 0) (apart 0x1000) (count-of contexts)) (requirement "REQ-D-PLIC-MAP")))
