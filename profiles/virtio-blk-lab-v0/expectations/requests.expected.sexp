;; expectations/requests.expected.sexp — reads of `virtio-blk-lab-v0`, derived from the specification before a model existed
;; (P7-COMPUTER.2, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. A name with a capital is a register;
;; `used-idx` and `used-n` are the used ring's index and the head and length of its entry n; `answer` is the status byte of the
;; request, `first` and `last` are its data's first and last byte, and `line` is the interrupt line.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/virtio-blk-lab-v0/expectations/requests.expected.sexp schema/expectations.sexp

(expectations
  (program "the other requests, and the queue going round")
  (step (n 1) (insn "a disk of 8 sectors, each byte of sector s being 0xa0 + s; bits 9 and 32 accepted; a queue of 4 entries, everything in it 0; DRIVER_OK; a request of type 8 with 20 bytes for its data, head 0, and a notification")
    (writes (write (reg "used-idx") (value "1")) (write (reg "used-0") (value "0 21")) (write (reg "answer") (value "0x0")))
    (derivation "The identification and the status. What it says is not specified.")
    (source "§5.2.6"))
  (step (n 2) (insn "a request of type 11, a discard, with 16 bytes of data to read, head 0")
    (writes (write (reg "used-idx") (value "2")) (write (reg "used-1") (value "0 1")) (write (reg "answer") (value "0x2")))
    (derivation "Its feature is not offered, so the device does not support it. Only the status is written.")
    (source "§5.2.3; §5.2.6"))
  (step (n 3) (insn "a request of type 4 without data, head 0")
    (writes (write (reg "used-idx") (value "3")) (write (reg "used-2") (value "0 1")) (write (reg "answer") (value "0x0")))
    (derivation "A flush with nothing to do.")
    (source "§5.2.6"))
  (step (n 4) (insn "a write of 512 bytes of 0x5a to sector 1, head 0")
    (writes (write (reg "used-idx") (value "4")) (write (reg "used-3") (value "0 1")) (write (reg "answer") (value "0x0")))
    (derivation "The device reads the data and writes only the status.")
    (source "§5.2.6; §2.7.8"))
  (step (n 5) (insn "a read of 512 bytes from sector 1, head 0")
    (writes (write (reg "used-idx") (value "5")) (write (reg "used-0") (value "0 513")) (write (reg "first") (value "0x5a")) (write (reg "last") (value "0x5a")) (write (reg "answer") (value "0x0")))
    (derivation "Entry number 4 of a ring of 4 is its first one again. The index goes on counting.")
    (source "§2.7.8; §5.2.6")))
