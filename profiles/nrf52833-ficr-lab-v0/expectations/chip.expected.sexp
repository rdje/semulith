;; expectations/chip.expected.sexp — reads of `nrf52833-ficr-lab-v0`, derived from the product specification by hand (MCU-NRF52833.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The chip has the identifier 0x0123456789abcdef, the random address c0:11:22:33:44:55, the letters AAB0 and the package QI. Its encryption root is 0x10 to 0x13, and its identity root 0x20 to 0x23. A0 is 0x326, B5 0x27c and T4 0x50. Its tag has the bytes 1 to 15.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-ficr-lab-v0/expectations/chip.expected.sexp schema/expectations.sexp

(expectations
  (program "a chip as it is made")
  (step (n 1) (insn "the sizes and the names are read")
    (writes (write (reg "codepagesize") (value "0x00001000")) (write (reg "codesize") (value "0x00000080")) (write (reg "part") (value "0x00052833")) (write (reg "variant") (value "0x41414230")) (write (reg "package") (value "0x00002004")) (write (reg "ram") (value "0x00000080")) (write (reg "flash") (value "0x00000200")) (write (reg "prodtest0") (value "0xbb42319f")) (write (reg "prodtest2") (value "0xbb42319f")))
    (derivation "AAB0 is 0x41, 0x41, 0x42, 0x30.")
    (source "§4.4.1.1 to §4.4.1.13"))
  (step (n 2) (insn "what belongs to this chip alone is read")
    (writes (write (reg "deviceid0") (value "0x89abcdef")) (write (reg "deviceid1") (value "0x01234567")) (write (reg "er0") (value "0x00000010")) (write (reg "er3") (value "0x00000013")) (write (reg "ir0") (value "0x00000020")) (write (reg "ir3") (value "0x00000023")) (write (reg "deviceaddrtype") (value "0xffffffff")) (write (reg "deviceaddr0") (value "0x22334455")) (write (reg "deviceaddr1") (value "0xffffc010")))
    (derivation "The lower half is the first word.")
    (source "§4.4.1.3 to §4.4.1.7"))
  (step (n 3) (insn "the values for two devices are read")
    (writes (write (reg "a0") (value "0x00000326")) (write (reg "b5") (value "0x0000027c")) (write (reg "t4") (value "0x00000050")) (write (reg "tagheader0") (value "0x0302015f")) (write (reg "tagheader1") (value "0x07060504")) (write (reg "tagheader3") (value "0x0f0e0d0c")))
    (derivation "The byte of the maker comes first.")
    (source "§4.4.1.14 to §4.4.1.34")))
