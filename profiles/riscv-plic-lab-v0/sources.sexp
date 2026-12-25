;; sources.sexp — the pinned specification source of `riscv-plic-lab-v0` (P7-COMPUTER.2, 2026-12-24). Validate with
;;   python3 scripts/check_sexp_schema.py profiles/riscv-plic-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: the RISC-V specification of the platform-level interrupt controller, 18 pages, read whole. It came"
         "through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0. The digest was checked against the"
         "file on 2026-12-24."
         ""
         "It is a derivative of the RISC-V privileged architecture 1.9.1, and gives the map and the behaviour of any block that"
         "calls itself a standard PLIC. It is ratified (March 2023). It leaves the number of sources, contexts and priority bits to each implementation."
         ""
         "Terms: CC BY 4.0. Nothing of it is redistributed: the dossier states facts in its own words, by locator, with short"
         "attributed quotations where a wording matters.")

(sources (publication "RISC-V Platform-Level Interrupt Controller Specification, version 1.0.0")
  (not_this_publication "the PLIC chapters of SiFive's manuals, the RISC-V AIA (APLIC, IMSIC), and the CLIC")
  (revision "1.0.0")
  (base_url "chipdoc corpus: risc-v/system-ip/plic/current/riscv-plic-1.0.0.pdf")
  (retrieved "2026-12-24")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "RVI-PLIC") (file "riscv/riscv-plic-1.0.0.pdf")
    (title "RISC-V Platform-Level Interrupt Controller Specification") (chapter_version "1.0.0")
    (sha256 "82644c7701601baad8abe8b8c194a6aa89d0c1c26029f590f20818e319ccb21a")
    (bytes 545211) (http_status 0)
    (supplies "The whole block: the memory map, priorities, pending and enable bits, thresholds, claim and completion, and the gateways. It does NOT supply: the base address, how many sources and contexts there are and which is which, how many priority bits, what a reset does, what an access of another width or of a reserved offset does.")))
