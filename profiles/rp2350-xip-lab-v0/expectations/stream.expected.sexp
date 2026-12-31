;; expectations/stream.expected.sexp — reads of `rp2350-xip-lab-v0`, derived from the data sheet by hand (MCU-RP2350.2,
;; 2026-12-31). A step's insn is the stimulus and its writes are the reads that follow. Four bytes of a memory take 12 cycles here. `asks` is 1 if the DMA controller is asked for a read.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/rp2350-xip-lab-v0/expectations/stream.expected.sexp schema/expectations.sexp

(expectations
  (program "three words in the background")
  (step (n 1) (insn "0x10000100 is written to STREAM_ADDR and 3 to STREAM_CTR")
    (writes (write (reg "stat") (value "0x00000002")) (write (reg "asks") (value "0")))
    (derivation "Nothing has come yet.")
    (source "Tables 444 and 445"))
  (step (n 2) (insn "12 cycles")
    (writes (write (reg "stat") (value "0x00000000")) (write (reg "stream_addr") (value "0x10000104")) (write (reg "stream_ctr") (value "0x00000002")) (write (reg "asks") (value "1")))
    (derivation "One word is there: the queue is neither empty nor full.")
    (source "§4.4.3; Table 441"))
  (step (n 3) (insn "100 cycles")
    (writes (write (reg "stat") (value "0x00000004")) (write (reg "stream_addr") (value "0x10000108")) (write (reg "stream_ctr") (value "0x00000001")))
    (derivation "The queue is full, and there is no room for the third word.")
    (source "Table 441"))
  (step (n 4) (insn "nothing")
    (writes (write (reg "stream_fifo") (value "0x44332211")) (write (reg "stat") (value "0x00000000")))
    (derivation "The first word comes first.")
    (source "Table 446"))
  (step (n 5) (insn "12 cycles")
    (writes (write (reg "stat") (value "0x00000004")) (write (reg "stream_addr") (value "0x1000010c")) (write (reg "stream_ctr") (value "0x00000000")))
    (derivation "The third one has come, and the stream is over.")
    (source "Table 445")))
