;; expectations/read.expected.sexp — reads of `virtio-blk-lab-v0`, derived from the specification before a model existed
;; (P7-COMPUTER.2, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. A name with a capital is a register;
;; `used-idx` and `used-n` are the used ring's index and the head and length of its entry n; `answer` is the status byte of the
;; request, `first` and `last` are its data's first and last byte, and `line` is the interrupt line.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/virtio-blk-lab-v0/expectations/read.expected.sexp schema/expectations.sexp

(expectations
  (program "reads from a disk")
  (step (n 1) (insn "a disk of 8 sectors, each byte of sector s being 0xa0 + s; bits 9 and 32 accepted; a queue of 4 entries, everything in it 0; DRIVER_OK; a read of 1024 bytes from sector 2 in the descriptors 0 (the header), 1 (the data) and 2 (the status), head 0, and a notification")
    (writes (write (reg "used-idx") (value "1")) (write (reg "used-0") (value "0 1025")) (write (reg "first") (value "0xa2")) (write (reg "last") (value "0xa3")) (write (reg "answer") (value "0x0")) (write (reg "InterruptStatus") (value "0x1")) (write (reg "line") (value "1")))
    (derivation "Two sectors and the status were written. The flags of the available ring are 0, so the driver is notified.")
    (source "§2.7.7.2; §2.7.8; §5.2.6"))
  (step (n 2) (insn "1 is written to InterruptACK")
    (writes (write (reg "InterruptStatus") (value "0x0")) (write (reg "line") (value "0")))
    (derivation "The only event is acknowledged.")
    (source "§4.2.2"))
  (step (n 3) (insn "1 is written to the flags of the available ring; a read of 512 bytes from sector 5 in the descriptors 3 (10 bytes of the header), 0 (its other 6) and 1 (513 bytes, the data and the status), head 3, and a notification")
    (writes (write (reg "used-idx") (value "2")) (write (reg "used-1") (value "3 513")) (write (reg "first") (value "0xa5")) (write (reg "last") (value "0xa5")) (write (reg "answer") (value "0x0")) (write (reg "InterruptStatus") (value "0x0")) (write (reg "line") (value "0")))
    (derivation "The cuts have no meaning. The driver wants no notification.")
    (source "§2.7.4.1; §2.7.7.2"))
  (step (n 4) (insn "0 is written to the flags; a notification with nothing new in the ring")
    (writes (write (reg "used-idx") (value "2")) (write (reg "InterruptStatus") (value "0x0")))
    (derivation "There may be nothing to do.")
    (source "§2.7.10.2"))
  (step (n 5) (insn "a read of 1024 bytes from sector 7, in the descriptors 0, 1 and 2, head 0, and a notification")
    (writes (write (reg "used-idx") (value "3")) (write (reg "answer") (value "0x1")) (write (reg "InterruptStatus") (value "0x1")))
    (derivation "Its second sector is beyond the disk's end: the driver's error. How much of it was carried out is not specified, so neither the data nor the length is pinned.")
    (source "§5.2.6; §5.2.6.1")))
