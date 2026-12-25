;; expectations/start.expected.sexp — reads of `virtio-net-lab-v0`, derived from the specification and not from a model
;; (P7-COMPUTER.4, 2026-12-24). A step's insn is the stimulus and its writes are the reads that follow. A name with a capital is a register.
;; `sends-idx` and `sends-n` are the used ring's index in queue 1, and the head and length of its entry n; `receives-…` are those of queue 0.
;; `packets` is how many packets went on the wire, `sent` the last one's length and its first and last byte. `got` is the packet in the
;; buffer that was used last, `flags`, `gso_type` and `num_buffers` are its header's fields, and `line` is the interrupt line.
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/virtio-net-lab-v0/expectations/start.expected.sexp schema/expectations.sexp

(expectations
  (program "the start-up of a card, as far as its driver goes")
  (step (n 1) (insn "the card after its power came")
    (writes (write (reg "MagicValue") (value "0x74726976")) (write (reg "Version") (value "0x2")) (write (reg "DeviceID") (value "0x1")) (write (reg "Status") (value "0x0")) (write (reg "InterruptStatus") (value "0x0")) (write (reg "QueueReady") (value "0x0")) (write (reg "line") (value "0")))
    (derivation "What a driver looks at first.")
    (source "§4.2.2.1; §5.1.1; §2.1"))
  (step (n 2) (insn "1, then 3 is written to Status")
    (writes (write (reg "Status") (value "0x3")))
    (derivation "ACKNOWLEDGE and DRIVER.")
    (source "§2.1; §3.1.1"))
  (step (n 3) (insn "1 is written to DeviceFeaturesSel")
    (writes (write (reg "feature-32") (value "1")))
    (derivation "VIRTIO_F_VERSION_1 is bit 0 of word 1, and must be offered.")
    (source "§4.2.2; §6.2"))
  (step (n 4) (insn "bit 32 alone is accepted, and 11 is written to Status")
    (writes (write (reg "Status") (value "0xb")))
    (derivation "It was offered, and a driver may accept less than that. So FEATURES_OK stays.")
    (source "§2.2.2; §3.1.1"))
  (step (n 5) (insn "2 is written to QueueSel")
    (writes (write (reg "QueueNumMax") (value "0x0")))
    (derivation "Without the features for more there are two queues, number 0 and number 1.")
    (source "§4.2.2; §5.1.2"))
  (step (n 6) (insn "queue 0 and queue 1 each get a size and three addresses, and 1 is written to QueueReady; 15 is written to Status")
    (writes (write (reg "QueueReady") (value "0x1")) (write (reg "Status") (value "0xf")) (write (reg "InterruptStatus") (value "0x0")))
    (derivation "The card is live.")
    (source "§4.2.3.2; §3.1.1; §5.1.5"))
  (step (n 7) (insn "0 is written to Status")
    (writes (write (reg "Status") (value "0x0")) (write (reg "QueueReady") (value "0x0")) (write (reg "InterruptStatus") (value "0x0")) (write (reg "line") (value "0")))
    (derivation "A reset.")
    (source "§2.4.1; §4.2.2.1"))
  (step (n 8) (insn "bits 4 and 32 are accepted, and 11 is written to Status")
    (writes (write (reg "Status") (value "0x3")))
    (derivation "No feature of a network device has the number 4, so it was not offered, and FEATURES_OK does not stay.")
    (source "§2.2.2; §5.1.3")))
