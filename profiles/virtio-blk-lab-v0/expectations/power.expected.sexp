;; expectations/power.expected.sexp — reads of `virtio-blk-lab-v0`, derived from the specification before a model existed
;; (P7-COMPUTER.2, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. A name with a capital is a register;
;; `used-idx` and `used-n` are the used ring's index and the head and length of its entry n; `answer` is the status byte of the
;; request, `first` and `last` are its data's first and last byte, and `line` is the interrupt line.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/virtio-blk-lab-v0/expectations/power.expected.sexp schema/expectations.sexp

(expectations
  (program "what outlasts a loss of power")
  (step (n 1) (insn "a disk of 8 sectors, each byte of sector s being 0xa0 + s; bits 9 and 32 accepted; a queue of 4 entries, everything in it 0; DRIVER_OK; a write of 512 bytes of 0x11 to sector 3, and a read of it")
    (writes (write (reg "first") (value "0x11")) (write (reg "last") (value "0x11")) (write (reg "answer") (value "0x0")))
    (derivation "A read returns what was written last, stable or not.")
    (source "§5.2.6"))
  (step (n 2) (insn "a flush; the power goes and comes back; the same start-up; a read of 512 bytes from sector 3")
    (writes (write (reg "first") (value "0x11")) (write (reg "last") (value "0x11")) (write (reg "answer") (value "0x0")))
    (derivation "The write was completed before the flush was sent, and the flush has completed.")
    (source "§5.2.6.2"))
  (step (n 3) (insn "a reset, and a start-up that accepts bit 32 alone; a write of 512 bytes of 0x22 to sector 4; the power goes and comes back; the first start-up; a read of 512 bytes from sector 4")
    (writes (write (reg "first") (value "0x22")) (write (reg "last") (value "0x22")) (write (reg "answer") (value "0x0")))
    (derivation "A flush was offered and not accepted, so a write is stable once it has completed.")
    (source "§5.2.6.2"))
  (step (n 4) (insn "a read of 512 bytes from sector 5")
    (writes (write (reg "first") (value "0xa5")) (write (reg "last") (value "0xa5")) (write (reg "answer") (value "0x0")))
    (derivation "Nothing was written there.")
    (source "§5.2.6")))
