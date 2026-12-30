;; expectations/protect.expected.sexp — reads of `nrf52833-acl-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `read`, `fetch`, `write` and `erase` say what becomes of such an access of the processor to 0x2ffc: 0 if it is allowed, and 1 for a bus fault. Times are in cycles of the processor.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-acl-lab-v0/expectations/protect.expected.sexp schema/expectations.sexp

(expectations
  (program "a page is protected")
  (step (n 1) (insn "a reset")
    (writes (write (reg "addr0") (value "0x00000000")) (write (reg "size0") (value "0x00000000")) (write (reg "perm0") (value "0x00000000")) (write (reg "read") (value "0")) (write (reg "fetch") (value "0")) (write (reg "write") (value "0")) (write (reg "erase") (value "0")))
    (derivation "Nothing is protected.")
    (source "§6.3.1.1 to §6.3.1.3; §6.3, Table 26"))
  (step (n 2) (insn "0x2000 is written to ADDR, 0x1000 to SIZE and 2 to PERM of region 0; a cycle")
    (writes (write (reg "addr0") (value "0x00002000")) (write (reg "size0") (value "0x00001000")) (write (reg "perm0") (value "0x00000002")) (write (reg "write") (value "0")))
    (derivation "It takes two cycles.")
    (source "§6.3"))
  (step (n 3) (insn "a cycle")
    (writes (write (reg "read") (value "0")) (write (reg "fetch") (value "0")) (write (reg "write") (value "1")) (write (reg "erase") (value "1")))
    (derivation "Bit 1 forbids writing and erasing.")
    (source "§6.3, Table 26"))
  (step (n 4) (insn "0x3000 is written to ADDR and 4 to PERM of region 0; two cycles")
    (writes (write (reg "addr0") (value "0x00002000")) (write (reg "perm0") (value "0x00000002")) (write (reg "read") (value "0")) (write (reg "write") (value "1")))
    (derivation "Each register can be written once.")
    (source "§6.3"))
  (step (n 5) (insn "0x2000 is written to ADDR, 0x1000 to SIZE and 4 to PERM of region 7; two cycles")
    (writes (write (reg "addr7") (value "0x00002000")) (write (reg "size7") (value "0x00001000")) (write (reg "perm7") (value "0x00000004")) (write (reg "read") (value "1")) (write (reg "fetch") (value "1")) (write (reg "write") (value "1")))
    (derivation "Bit 2 forbids reading and executing.")
    (source "§6.3, Table 26"))
  (step (n 6) (insn "a reset")
    (writes (write (reg "addr0") (value "0x00000000")) (write (reg "size7") (value "0x00000000")) (write (reg "perm7") (value "0x00000000")) (write (reg "read") (value "0")) (write (reg "write") (value "0")))
    (derivation "Only a reset clears the registers.")
    (source "§6.3")))
