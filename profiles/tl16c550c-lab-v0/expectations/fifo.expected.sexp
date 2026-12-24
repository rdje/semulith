;; expectations/fifo.expected.sexp — register reads of `tl16c550c-lab-v0`, derived from the data sheet before a model exists
;; (P5-BOARD.15, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/tl16c550c-lab-v0/expectations/fifo.expected.sexp schema/expectations.sexp

(expectations
  (program "the receiver FIFO, its trigger level and its interrupt")
  (step (n 1) (insn "write 0x03 to LCR (8 data bits), 0x41 to FCR (FIFOs on, trigger level 4) and 0x01 to IER; read IIR")
    (writes (write (reg "iir") (value "0xc1")))
    (derivation "The FIFOs are enabled, so bits 6 and 7 read 1; nothing is pending.")
    (source "SLLS177I §7.7.6, bits 6 and 7"))
  (step (n 2) (insn "three characters arrive (0x41, 0x42, 0x43); read LSR and IIR")
    (writes (write (reg "lsr") (value "0x61")) (write (reg "iir") (value "0xc1")))
    (derivation "Data is ready, and three is under the trigger level of 4. The four character times of the time-out have not passed.")
    (source "SLLS177I §7.7.2, Table 7-4; §7.7.3"))
  (step (n 3) (insn "a fourth arrives (0x44); read IIR")
    (writes (write (reg "iir") (value "0xc4")))
    (derivation "The trigger level is reached: received data available, 010 in bits 3 to 1.")
    (source "SLLS177I §7.7.3, item 1; Table 7-5"))
  (step (n 4) (insn "read RBR; read IIR")
    (writes (write (reg "rbr") (value "0x41")) (write (reg "iir") (value "0xc1")))
    (derivation "The oldest character comes first, and three left are under the trigger level, which clears the interrupt.")
    (source "SLLS177I §7.7.12; §7.7.3, item 1"))
  (step (n 5) (insn "read RBR three times; read LSR")
    (writes (write (reg "rbr") (value "0x42 0x43 0x44")) (write (reg "lsr") (value "0x60")))
    (derivation "The FIFO is empty, so data ready is cleared.")
    (source "SLLS177I §7.7.3, item 4")))
