;; expectations/counters.expected.sexp — reads of `rp2040-xip-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. The flash memory holds 0x44332211 at its place 0x100. `word` is what the read of the step gives, and `memory` how many words were read from the flash memory in it.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-xip-lab-v0/expectations/counters.expected.sexp schema/expectations.sexp

(expectations
  (program "the example of the data sheet, flash_cache_perfctr.c")
  (step (n 1) (insn "1 is written to FLUSH, 2,000 cycles pass, and 1 is written to CTR_ACC and to CTR_HIT")
    (writes (write (reg "stat") (value "0x00000003")) (write (reg "ctr_hit") (value "0x00000000")) (write (reg "ctr_acc") (value "0x00000000")))
    (derivation "The flush is over, and the queue of the stream is empty.")
    (source "§2.6.3.2; Table 157"))
  (step (n 2) (insn "a read at 0x10000100")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "ctr_hit") (value "0x00000000")) (write (reg "ctr_acc") (value "0x00000001")) (write (reg "memory") (value "2")))
    (derivation "'First access to data should miss'. A line has two words.")
    (source "§2.6.3.2, flash_cache_perfctr.c"))
  (step (n 3) (insn "the same")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "ctr_hit") (value "0x00000001")) (write (reg "ctr_acc") (value "0x00000002")) (write (reg "memory") (value "0")))
    (derivation "'Second access to data should hit'.")
    (source "§2.6.3.2, flash_cache_perfctr.c"))
  (step (n 4) (insn "0 is written at 0x10000100, and it is read")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "ctr_hit") (value "0x00000001")) (write (reg "ctr_acc") (value "0x00000003")) (write (reg "memory") (value "2")))
    (derivation "'Should miss after invalidation'. The flash memory is as before.")
    (source "§2.6.3.2, flash_cache_perfctr.c"))
  (step (n 5) (insn "it is read again")
    (writes (write (reg "ctr_hit") (value "0x00000002")) (write (reg "ctr_acc") (value "0x00000004")) (write (reg "memory") (value "0")))
    (derivation "'Second access after invalidation should hit again'.")
    (source "§2.6.3.2, flash_cache_perfctr.c")))
