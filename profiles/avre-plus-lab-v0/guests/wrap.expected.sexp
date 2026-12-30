;; wrap.expected.sexp — The end of the program memory is beside its beginning.
;; Worked out by hand from Microchip's manuals, before the program ran (MCU-AVR.1, 2026-12-29). `writes` has everything that a step changes.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/avre-plus-lab-v0/guests/wrap.expected.sexp schema/expectations.sexp

(expectations
  (program "guests/wrap.s")
  (entry "0x0")
  (instructions 3)
  (step (n 1) (insn "rjmp 0x1fffe")
    (writes (write (reg "pc") (value "0x3fff")) (write (reg "cycles") (value "2")))
    (derivation "Two words back from the next instruction, and so one word before address 0. The program counter has 14 bits, and that is the last of the 16,384 words.")
    (source "§6.90, C §8.2"))
  (step (n 2) (insn "inc r16")
    (writes (write (reg "r16") (value "0x01")) (write (reg "sreg") (value "0x00")) (write (reg "pc") (value "0x0000")) (write (reg "cycles") (value "1")))
    (derivation "And behind the last word comes the first one.")
    (source "C §8.2"))
  (step (n 3) (insn "rjmp 0x1fffe")
    (writes (write (reg "pc") (value "0x3fff")) (write (reg "cycles") (value "2")))
    (derivation "Once more.")
    (source "§6.90, C §8.2")))
