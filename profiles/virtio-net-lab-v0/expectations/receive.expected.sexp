;; expectations/receive.expected.sexp — reads of `virtio-net-lab-v0`, derived from the specification and not from a model
;; (P7-COMPUTER.4, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. A name with a capital is a register.
;; `sends-idx` and `sends-n` are the used ring's index in queue 1, and the head and length of its entry n; `receives-…` are those of queue 0.
;; `packets` is how many packets went on the wire, `sent` the last one's length and its first and last byte. `got` is the packet in the
;; buffer that was used last, `flags`, `gso_type` and `num_buffers` are its header's fields, and `line` is the interrupt line.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/virtio-net-lab-v0/expectations/receive.expected.sexp schema/expectations.sexp

(expectations
  (program "packets that arrive")
  (step (n 1) (insn "bit 32 accepted; two queues of 4 entries, everything in them 0; DRIVER_OK; buffers of 1526 bytes in the descriptors 2 and 0 of queue 0, heads 2 and then 0, and a notification")
    (writes (write (reg "receives-idx") (value "0")) (write (reg "InterruptStatus") (value "0x0")))
    (derivation "Nothing has arrived.")
    (source "§5.1.6.3"))
  (step (n 2) (insn "a packet of 60 bytes of 0x44 arrives")
    (writes (write (reg "receives-idx") (value "1")) (write (reg "receives-0") (value "2 72")) (write (reg "flags") (value "0x0")) (write (reg "gso_type") (value "0x0")) (write (reg "num_buffers") (value "1")) (write (reg "got") (value "60 0x44 0x44")) (write (reg "InterruptStatus") (value "0x1")) (write (reg "line") (value "1")))
    (derivation "It lies in the first buffer, behind 12 bytes of header, and the length counts both.")
    (source "§5.1.6; §5.1.6.4; §5.1.6.4.1; §2.7.8"))
  (step (n 3) (insn "1 is written to InterruptACK, and 1 to the flags of the available ring of queue 0; a packet of 1514 bytes of 0x55 arrives")
    (writes (write (reg "receives-idx") (value "2")) (write (reg "receives-1") (value "0 1526")) (write (reg "flags") (value "0x0")) (write (reg "gso_type") (value "0x0")) (write (reg "num_buffers") (value "1")) (write (reg "got") (value "1514 0x55 0x55")) (write (reg "InterruptStatus") (value "0x0")) (write (reg "line") (value "0")))
    (derivation "The longest packet fills the buffer to its last byte. The driver wants no notification.")
    (source "§5.1.6.3; §2.7.7.2"))
  (step (n 4) (insn "a third buffer in descriptor 1, 5 bytes of it, which goes on in descriptor 3 with 1521, head 1; a packet of 100 bytes of 0x66 arrives")
    (writes (write (reg "receives-idx") (value "3")) (write (reg "receives-2") (value "1 112")) (write (reg "num_buffers") (value "1")) (write (reg "got") (value "100 0x66 0x66")))
    (derivation "One chain is one buffer, however it is cut.")
    (source "§2.7.4.1; §5.1.6.3.1; §5.1.6.4.1")))
