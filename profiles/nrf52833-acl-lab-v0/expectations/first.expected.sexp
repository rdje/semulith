;; expectations/first.expected.sexp — reads of `nrf52833-acl-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. `read` and `write` are accesses of the processor to 0x1ffc, `debug_read` and `debug_write` are those of a debugger: 0 if it is allowed, 1 for a bus fault, 2 if it reads 0, and 3 if it changes nothing.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-acl-lab-v0/expectations/first.expected.sexp schema/expectations.sexp

(expectations
  (program "the first two pages are locked")
  (step (n 1) (insn "0 is written to SIZE of region 3, then 0x2000, and 6 to PERM; two cycles")
    (writes (write (reg "addr3") (value "0x00000000")) (write (reg "size3") (value "0x00002000")) (write (reg "perm3") (value "0x00000006")) (write (reg "read") (value "0")) (write (reg "write") (value "0")))
    (derivation "A 0 has no effect on SIZE, and no address has been written.")
    (source "§6.3; §6.3.1.2"))
  (step (n 2) (insn "0 is written to ADDR; two cycles")
    (writes (write (reg "addr3") (value "0x00000000")) (write (reg "read") (value "1")) (write (reg "write") (value "1")) (write (reg "debug_read") (value "2")) (write (reg "debug_write") (value "3")))
    (derivation "0 is the address of the first page.")
    (source "§6.3; §6.3, Table 26")))
