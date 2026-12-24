;; probe.sexp — the schema for a firmware probe's expectations (*.probe.sexp), P5-BOARD.5 d.
;;
;; A probe is a small program that finds a board's devices and uses them, `probes/<name>.s`, and this
;; document beside it: every access the program makes outside RAM, in order, with the answer the
;; datasheet or a board decision requires, and what the program leaves behind. The values were derived
;; before the program ran (EVD-05); `derivation` carries the reasoning and `source` the locator.
;;
;; `access` is one access, or several of the same kind at the same place in a row: one `value` each. The
;; value is what a load returns or what a store writes, in raw bits. `refused` replaces the answer when
;; the board must refuse; a refused load has no value. `region` is a region of board.sexp, and `offset`
;; is from its base; "none" is an address that belongs to no region, and `offset` is then that address.
;; A misaligned access is not listed: the processor traps before it asks the board.
;; An access to RAM is not listed: RAM returns what was stored, and the judge follows the stores itself.
;;
;; `steps` bounds the run: the program must reach its one jump to itself within that many. `arrives` and
;; `sent` are whole Ethernet frames in hexadecimal, check sequence included.

(schema (id "probe"))

(construct (name probe)
  (field (name program) (type string) (min-length 1))
  (field (name steps) (type integer))
  (field (name serial_input) (type string) (optional yes))
  (field (name arrives) (type string) (repeat yes) (optional yes))
  (field (name access) (type form) (head access) (repeat yes) (min 1))
  (field (name register) (type form) (head register) (repeat yes) (min 1))
  (field (name console) (type string) (optional yes))
  (field (name sent) (type string) (repeat yes) (optional yes)))

(construct (name access)
  (field (name region) (type string) (min-length 1))
  (field (name kind) (type symbol) (values load) (values store) (values atomic-load))
  (field (name offset) (type string) (min-length 1))
  (field (name width) (type symbol) (values B) (values H) (values W) (values D) (optional yes))
  (field (name value) (type string) (repeat yes) (optional yes))
  (field (name refused) (type symbol) (values access-fault) (optional yes))
  (field (name derivation) (type string) (min-length 1))
  (field (name source) (type string) (min-length 1)))

(construct (name register)
  (field (name reg) (type string) (min-length 1))
  (field (name value) (type string) (min-length 1))
  (field (name derivation) (type string) (min-length 1)))
