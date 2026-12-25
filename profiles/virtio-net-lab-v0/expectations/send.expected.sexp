;; expectations/send.expected.sexp — reads of `virtio-net-lab-v0`, derived from the specification and not from a model
;; (P7-COMPUTER.4, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. A name with a capital is a register.
;; `sends-idx` and `sends-n` are the used ring's index in queue 1, and the head and length of its entry n; `receives-…` are those of queue 0.
;; `packets` is how many packets went on the wire, `sent` the last one's length and its first and last byte. `got` is the packet in the
;; buffer that was used last, `flags`, `gso_type` and `num_buffers` are its header's fields, and `line` is the interrupt line.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/virtio-net-lab-v0/expectations/send.expected.sexp schema/expectations.sexp

(expectations
  (program "packets that the driver sends")
  (step (n 1) (insn "bit 32 accepted; two queues of 4 entries, everything in them 0; DRIVER_OK; a packet of 60 bytes of 0x11 in descriptor 1 of queue 1, behind a header of zeros in descriptor 0, head 0, and a notification")
    (writes (write (reg "sends-idx") (value "1")) (write (reg "sends-0") (value "0 0")) (write (reg "packets") (value "1")) (write (reg "sent") (value "60 0x11 0x11")) (write (reg "InterruptStatus") (value "0x1")) (write (reg "line") (value "1")))
    (derivation "The header does not go on the wire. The device has written nothing into the chain. The flags of the available ring are 0, so the driver is notified.")
    (source "§5.1.6; §5.1.6.2; §2.7.8; §2.7.7.2"))
  (step (n 2) (insn "1 is written to InterruptACK")
    (writes (write (reg "InterruptStatus") (value "0x0")) (write (reg "line") (value "0")))
    (derivation "The only event is acknowledged.")
    (source "§4.2.2"))
  (step (n 3) (insn "1 is written to the flags of the available ring; a packet of 1514 bytes of 0x22, the longest: 10 bytes of its header in descriptor 3, the other 2 and 100 bytes of the packet in 0, the rest in 1, head 3, and a notification")
    (writes (write (reg "sends-idx") (value "2")) (write (reg "sends-1") (value "3 0")) (write (reg "packets") (value "2")) (write (reg "sent") (value "1514 0x22 0x22")) (write (reg "InterruptStatus") (value "0x0")) (write (reg "line") (value "0")))
    (derivation "The cuts have no meaning. The driver wants no notification.")
    (source "§2.7.4.1; §5.1.6.3; §2.7.7.2"))
  (step (n 4) (insn "a notification with nothing new in the ring")
    (writes (write (reg "sends-idx") (value "2")) (write (reg "packets") (value "2")))
    (derivation "There may be nothing to do.")
    (source "§2.7.10.2"))
  (step (n 5) (insn "a packet of 60 bytes of 0x33 whose header has the flags 0x80, and ones in csum_start and csum_offset, head 0")
    (writes (write (reg "sends-idx") (value "3")) (write (reg "sends-2") (value "0 0")) (write (reg "packets") (value "3")) (write (reg "sent") (value "60 0x33 0x33")))
    (derivation "The flag has no meaning, and flag 1 is not set.")
    (source "§5.1.6.2.2")))
