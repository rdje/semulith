;; expectations/read-only.expected.sexp — reads of `virtio-blk-lab-v0`, derived from the specification before a model existed
;; (P7-COMPUTER.2, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. A name with a capital is a register;
;; `used-idx` and `used-n` are the used ring's index and the head and length of its entry n; `answer` is the status byte of the
;; request, `first` and `last` are its data's first and last byte, and `line` is the interrupt line.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/virtio-blk-lab-v0/expectations/read-only.expected.sexp schema/expectations.sexp

(expectations
  (program "a disk that can only be read")
  (step (n 1) (insn "a disk of 8 sectors, each byte of sector s being 0xa0 + s, that can only be read; 1, then 3 is written to Status, and 0 to DeviceFeaturesSel")
    (writes (write (reg "feature-5") (value "1")) (write (reg "feature-9") (value "1")))
    (derivation "VIRTIO_BLK_F_RO is bit 5. The rest is offered as before.")
    (source "§5.2.3; §5.2.5.2"))
  (step (n 2) (insn "bits 5, 9 and 32 accepted; a queue of 4 entries, everything in it 0; DRIVER_OK; a write of 512 bytes of 0x33 to sector 2, head 0, and a notification")
    (writes (write (reg "Status") (value "0xf")) (write (reg "used-idx") (value "1")) (write (reg "used-0") (value "0 1")) (write (reg "answer") (value "0x1")) (write (reg "InterruptStatus") (value "0x1")))
    (derivation "VIRTIO_BLK_S_IOERR. The request is given back like any other, and only its status was written.")
    (source "§5.2.6.2; §2.7.8"))
  (step (n 3) (insn "a read of 512 bytes from sector 2, head 0")
    (writes (write (reg "used-idx") (value "2")) (write (reg "used-1") (value "0 513")) (write (reg "first") (value "0xa2")) (write (reg "last") (value "0xa2")) (write (reg "answer") (value "0x0")))
    (derivation "No data was written to the disk.")
    (source "§5.2.6.2")))
