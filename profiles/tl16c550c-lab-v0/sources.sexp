;; sources.sexp — the pinned specification source of `tl16c550c-lab-v0` (P5-BOARD.15, 2026-12-24). Validate with
;;   python3 scripts/check_sexp_schema.py profiles/tl16c550c-lab-v0/sources.sexp schema/sources.sexp

(comment "One source: TI's data sheet of the TL16C550C, issue SLLS177I. It came through the materials corpus (chipdoc,"
         "corpus-path peripherals/uart-tl16c550c), not over HTTP, so `http_status` is 0: no fetch was made here. Its"
         "digest was checked against the corpus's own SHA256SUMS and against the bytes on 2026-12-24."
         ""
         "The tables were read from the page images (pages 22, 23 and 26). The text layer puts the rows of Tables 7-2 and"
         "7-5 out of order, and prints LSR bit 1 as `Bit 12`, with a footnote mark run into the number."
         ""
         "The part's name here is the data sheet's: ACE, asynchronous communications element. What boards and drivers call"
         "a 16550 or a 16550A is this register set; a machine that says `ns16550a` is described by its own document."
         ""
         "Terms: TI's Important Notice (last page) permits use for developing an application with TI's products, and"
         "prohibits other reproduction and display. The sheet is read here and nothing of it is redistributed: this"
         "dossier states facts in its own words, by locator, with short attributed quotations where a wording matters.")

(sources (publication "TL16C550C Asynchronous Communications Element With Autoflow Control — Texas Instruments (chipdoc materials corpus)")
  (not_this_publication "the 16450, 16750 and 16950 parts, and the UARTs that other makers call 16550-compatible")
  (revision "SLLS177I")
  (base_url "chipdoc corpus: peripherals/uart-tl16c550c/current/TL16C550C_SLLS177I_2021-03.pdf")
  (retrieved "2026-12-24")
  (work_dir ".materials/peripherals")
  (comment "repo-volume, untracked; scripts/materials.py owns the cache")
  (source (id "TI-TL16C550C") (file "tl16c550c-slls177i.pdf")
    (title "TL16C550C Asynchronous Communications Element With Autoflow Control, SLLS177I") (chapter_version "SLLS177I")
    (sha256 "3ef2d68733a8599cc2d0d7300b69c3530bc714de3ebb0fcfda03df60a4c7694e")
    (bytes 2353954) (http_status 0)
    (supplies "the 16550 register contract: the register map (Tables 7-1 and 7-3), the reset states (Table 7-2), the two 16-byte FIFOs and their trigger levels (§7.7.2, §7.7.3), the four interrupt levels and what clears each (§7.7.6, Table 7-5), the line and modem registers, the loop-back (§7.7.9), autoflow control (§7.1 to §7.5) and the baud divisor (§7.7.11). It does NOT supply: the registers' distance in a memory map, the value of a read from an empty receiver or the effect of a write to a full transmitter, the power-on contents of the registers that a reset leaves alone, or which enable bit the character time-out has.")))
