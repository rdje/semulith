;; sources.sexp — the pinned source of `nrf52833-twim-lab-v0` (MCU-NRF52833.2, 2026-12-30).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/nrf52833-twim-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: section 6.29 (TWIM) of Nordic's product specification of the nRF52833, read whole, with section 6.1, which says what all"
         "devices of the chip have in common. It came through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0. The"
         "digest was checked against the file on 2026-12-30. The table of registers was compared with the maker's register description,"
         "nrf52833.svd."
         ""
         "Terms: Nordic Semiconductor reserves all rights. Nothing of it is redistributed: the dossier states facts in its own words, by"
         "locator, with short attributed quotations where a wording matters.")

(sources (publication "Nordic Semiconductor nRF52833 Product Specification v1.6, section 6.29 (TWIM)")
  (not_this_publication "the product specifications of the nRF52832 and of the nRF52840, and the documents of the board micro:bit")
  (revision "4452_021 v1.6, 2023")
  (base_url "chipdoc corpus: network/rfic-nrf52833/current/nRF52833_PS_v1.6_Product_Specification.pdf")
  (retrieved "2026-12-30")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "NORDIC-NRF52833-PS-1V6") (file "nordic/nrf52833-ps.pdf")
    (title "nRF52833 Product Specification") (chapter_version "v1.6")
    (sha256 "5526bedcab2fd4f9d5894bfc77f1877b018252ac86ffe9e7841b66fed4389848")
    (bytes 10573924) (http_status 0)
    (supplies "§6.29, the two-wire master: writing, reading, repeated starts, suspending, errors, three speeds, the least times on the lines, and 30 registers. §4.6: buffers in the memory, and lists of them. §6.1: tasks, events, shortcuts and interrupts, for all devices. It does NOT supply: when the buffers are read, what is on the lines while the master waits, what a STOP does at each moment, and whether the rest is sent after an error.")))
