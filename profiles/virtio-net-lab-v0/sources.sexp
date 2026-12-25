;; sources.sexp — the pinned specification source of `virtio-net-lab-v0` (P7-COMPUTER.4, 2026-12-24). Validate with
;;   python3 scripts/check_sexp_schema.py profiles/virtio-net-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: the VIRTIO specification, 282 pages, of which the parts that a network card behind registers in memory needs were"
         "read whole: sections 2.1 to 2.7, 2.9, 2.10, 3, 4.2, 5.1 and 6. It came through the materials corpus (chipdoc), not over"
         "HTTP, so its `http_status` is 0. The digest was checked against the file on 2026-12-24."
         ""
         "The device is a contract between a machine and its programs, and no chip: there is no datasheet beside it. The legacy"
         "interface, the packed queue format and the other transports (PCI, channel I/O) are out of scope."
         ""
         "Terms: OASIS, IPR Non-Assertion Mode. Nothing of it is redistributed: the dossier states facts in its own words, by locator,"
         "with short attributed quotations where a wording matters.")

(sources (publication "Virtual I/O Device (VIRTIO) Version 1.2, OASIS Committee Specification 01")
  (not_this_publication "VIRTIO 0.9.5 and the legacy interface, and any later version of the specification")
  (revision "1.2, Committee Specification 01")
  (base_url "chipdoc corpus: virtio/spec/current/virtio-v1.2-cs01_2022-07-01.pdf")
  (retrieved "2026-12-24")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "VIRTIO-1.2") (file "virtio/virtio-1.2.pdf")
    (title "Virtual I/O Device (VIRTIO) Version 1.2") (chapter_version "1.2")
    (sha256 "42c7d2b9da95b4763e5416e18eab08d9a5d715dd98390cb5fb727205c15f5e45")
    (bytes 1213207) (http_status 0)
    (supplies "The whole device: its registers, the start-up, the queue in memory, notifications in both directions, and the packets of a network card. It does NOT supply: the base address and the interrupt's number, which optional features there are, how large the queues are, the card's address, when a packet is sent or given to the driver, what becomes of a packet that finds no buffer, or what the device does with a driver that breaks the rules.")))
