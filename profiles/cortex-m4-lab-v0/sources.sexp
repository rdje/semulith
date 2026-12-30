;; sources.sexp — the pinned sources of `cortex-m4-lab-v0` (ARM-ALL.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/cortex-m4-lab-v0/sources.sexp schema/sources.sexp

(comment "Three documents, from the general to the particular: the architecture, one processor of it, and the chip that has it."
         "They came through the materials corpus (chipdoc), not over HTTP, so their http_status is 0. The digests were checked"
         "against the files on 2026-12-30."
         ""
         "Terms: Arm and Nordic reserve all rights. Nothing of the three is redistributed: the dossier states facts in its own"
         "words, by locator, with short attributed quotations where a wording matters.")

(sources (publication "Arm DDI 0403E.e (Armv7-M), Arm 100166_0001_04 (Cortex-M4 r0p1), and the nRF52833 Product Specification v1.6")
  (not_this_publication "the manuals of Armv6-M and Armv8-M, which number their sections alike and say other things; the manual of the first revision, DDI 0439B, whose cycles its own errata sheet corrects")
  (revision "DDI 0403E.e of February 2021")
  (base_url "chipdoc corpus: arm/processors/cortex-m/armv7-m, arm/processors/cortex-m/cortex-m4, network/rfic-nrf52833")
  (retrieved "2026-12-30")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "ARM-ARMV7M-DDI0403E") (file "mcu/armv7-m-arm.pdf")
    (title "Armv7-M Architecture Reference Manual, DDI 0403E.e")
    (sha256 "76500176d20f897eaf05eeadb5a6202cef641e332073b107905c8898e0ee0747")
    (bytes 5957561) (http_status 0)
    (supplies "the architecture: every instruction with its encodings and its operation, the registers, the two stacks, exceptions, priorities and faults, the floating-point unit, the interrupt controller, the timer, the protected regions, and the address map of the processor's own registers"))
  (source (id "ARM-CORTEX-M4-100166-0001") (file "mcu/cortex-m4-trm-r0p1.pdf")
    (title "Arm Cortex-M4 Processor Technical Reference Manual, revision r0p1, 100166_0001_04")
    (sha256 "7415b77eeff5d0bfa1f8f43eb4fe3e97b22b34fe76baed21d0b791f3a238eb94")
    (bytes 821467) (http_status 0)
    (supplies "the processor: which options it can have, the cycles of each instruction, the time until an interrupt is served, and the number by which it names itself"))
  (source (id "NORDIC-NRF52833-PS-1V6") (file "nordic/nrf52833-ps.pdf")
    (title "nRF52833 Product Specification v1.6")
    (sha256 "5526bedcab2fd4f9d5894bfc77f1877b018252ac86ffe9e7841b66fed4389848")
    (bytes 10573924) (http_status 0)
    (supplies "the options of the processor in this chip: 48 interrupts, three bits of priority, the protected regions, the floating-point unit, little-endian, and no addresses for single bits")))
