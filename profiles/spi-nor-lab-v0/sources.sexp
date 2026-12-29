;; sources.sexp — the pinned source of `spi-nor-lab-v0` (MCU-FE310.3, 2026-12-29).
;; Validate:
;;   python3 scripts/check_sexp_schema.py profiles/spi-nor-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: the data sheet of a memory of this kind, the W25Q128JV. Sections 4, 6, 7.1, 8.1, 8.2 and 9.6 were read for the"
         "commands that the model has. It came through the materials corpus (chipdoc), not over HTTP, so its `http_status` is 0."
         "The digest was checked against the file on 2026-12-29."
         ""
         "It is NOT the data sheet of the memory on the HiFive1 Rev B, an IS25LP032D, which the corpus does not have yet"
         "(REQ-FLASH-IS25LP032D). What two makers may do differently is therefore marked as open here."
         ""
         "Terms: the document states none beside its trademarks. Nothing of it is redistributed: the dossier states facts in its"
         "own words, by locator, with short attributed quotations where a wording matters.")

(sources (publication "Winbond W25Q128JV, 3V 128M-bit serial flash memory with dual/quad SPI, revision F, 2018-03-27")
  (not_this_publication "the data sheet of the W25Q128JV-DTR, and those of other sizes and other makers")
  (revision "F")
  (base_url "chipdoc corpus: peripherals/spi-nor-w25q128jv/current/W25Q128JV_RevF_2018-03-27_datasheet.pdf")
  (retrieved "2026-12-29")
  (work_dir ".materials")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "WINBOND-W25Q128JV") (file "peripherals/w25q128jv-revf.pdf")
    (title "W25Q128JV serial flash memory") (chapter_version "revision F")
    (sha256 "809f066e62bcde10b12c2202daf05f4776929ad7dc5f9d3b5131cdcc84502bc1")
    (bytes 2462647) (http_status 0)
    (supplies "§4.1, §6, §7.1, §8 and §9.6: how a command begins and ends, seventeen commands with their lines and pauses, the write enable latch, the status, the reset, and the times of the writes. It does NOT supply: what the memory of the HiFive1 Rev B does where makers differ, how large that one is, or its identification.")))
