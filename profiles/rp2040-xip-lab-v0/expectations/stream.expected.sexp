;; expectations/stream.expected.sexp — reads of `rp2040-xip-lab-v0`, derived from the data sheet by hand (MCU-RP2040.2,
;; 2026-12-30). A step's insn is the stimulus and its writes are the reads that follow. A word of the flash memory takes 20 cycles here. `asks` is 1 if the DMA controller is asked for a read.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2040-xip-lab-v0/expectations/stream.expected.sexp schema/expectations.sexp

(expectations
  (program "three words in the background")
  (step (n 1) (insn "0x10000100 is written to STREAM_ADDR and 3 to STREAM_CTR")
    (writes (write (reg "stat") (value "0x00000003")) (write (reg "asks") (value "0")))
    (derivation "Nothing has come yet.")
    (source "Table 160; Table 161"))
  (step (n 2) (insn "20 cycles")
    (writes (write (reg "stat") (value "0x00000001")) (write (reg "stream_addr") (value "0x10000104")) (write (reg "stream_ctr") (value "0x00000002")) (write (reg "asks") (value "1")))
    (derivation "One word is there: the queue is neither empty nor full.")
    (source "§2.6.3.4; Table 157"))
  (step (n 3) (insn "20 cycles")
    (writes (write (reg "stat") (value "0x00000005")) (write (reg "stream_addr") (value "0x10000108")) (write (reg "stream_ctr") (value "0x00000001")))
    (derivation "The queue is full.")
    (source "Table 157"))
  (step (n 4) (insn "100 cycles")
    (writes (write (reg "stat") (value "0x00000005")) (write (reg "stream_ctr") (value "0x00000001")))
    (derivation "There is no room for the third word, and no word may be lost.")
    (source "Table 157"))
  (step (n 5) (insn "a read of STREAM_FIFO")
    (writes (write (reg "word") (value "0x44332211")) (write (reg "stat") (value "0x00000001")))
    (derivation "The first word comes first.")
    (source "Table 162"))
  (step (n 6) (insn "20 cycles")
    (writes (write (reg "stat") (value "0x00000005")) (write (reg "stream_addr") (value "0x1000010c")) (write (reg "stream_ctr") (value "0x00000000")))
    (derivation "The third one has come, and the stream is over.")
    (source "Table 161")))
