;; nothing.expected.sexp — A word that is no instruction.
;; Worked out by hand from Microchip's manuals, before the program ran (MCU-AVR.1, 2026-12-29). `writes` has everything that a step changes.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/avre-plus-lab-v0/guests/nothing.expected.sexp schema/expectations.sexp

(expectations
  (program "guests/nothing.s")
  (entry "0x0")
  (instructions 3)
  (step (n 1) (insn "inc r16")
    (writes (write (reg "r16") (value "0x01")) (write (reg "sreg") (value "0x00")) (write (reg "cycles") (value "1")))
    (derivation "An instruction before it.")
    (source "§6.61"))
  (step (n 2) (insn ".word 0x0001")
    (writes (write (reg "state") (value "stands before a word that is no instruction")) (write (reg "cycles") (value "1")))
    (derivation "The table of the opcodes has nothing for it. The model does not guess.")
    (source "§6"))
  (step (n 3) (insn ".word 0x0001")
    (writes (write (reg "state") (value "stands before a word that is no instruction")) (write (reg "cycles") (value "1")))
    (derivation "It stays there.")
    (source "§6")))
