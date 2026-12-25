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
;; `step` is how many steps have passed when the access is made, counted from the program's text. On a
;; board with a clock each access states it, because a processor that is late sees other answers, and
;; the devices are not to blame for them.
;; An access to RAM is not listed: RAM returns what was stored, and the judge follows the stores itself.
;;
;; `signal` is an interrupt level that the board hands the processor: `line` is `level` (1 or 0) from the
;; moment when `after` steps have passed. A line is low until its first signal. One step is one
;; instruction, one interrupt taken, or one step waited. A board that drives no line lists none.
;;
;; `interrupt` is the same for the interrupt line of the device in a region, as the board's interrupt
;; controller hears it. `written` is what a device writes to RAM by itself: `bytes` in hexadecimal, and
;; `zeros` more bytes that are 0, are at `address` when `after` steps have passed. `disk` is the board's
;; disk: how many sectors it has, and each `sector` that is not empty before the run or after it, when
;; the power has gone. Its bytes are in hexadecimal, and the rest of a sector is 0.
;;
;; `passage` is a packet at the board's end of a network whose card acts by itself: `way arrives` is an input of the
;; run, and `way leaves` what the card must send, when `after` steps have passed. `bytes` is the Ethernet frame in
;; hexadecimal, without a check sequence, because such a card never sees one.
;;
;; `asks` is what the last access asks of the machine, on a board with a device for that: to end the run
;; as passed or failed, with a code, or to reset. The program executes nothing after it.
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
  (field (name signal) (type form) (head signal) (repeat yes) (optional yes))
  (field (name interrupt) (type form) (head interrupt) (repeat yes) (optional yes))
  (field (name written) (type form) (head written) (repeat yes) (optional yes))
  (field (name disk) (type form) (head disk) (optional yes))
  (field (name passage) (type form) (head passage) (repeat yes) (optional yes))
  (field (name asks) (type form) (head asks) (optional yes))
  (field (name register) (type form) (head register) (repeat yes) (min 1))
  (field (name console) (type string) (optional yes))
  (field (name sent) (type string) (repeat yes) (optional yes)))

(construct (name access)
  (field (name region) (type string) (min-length 1))
  (field (name kind) (type symbol) (values load) (values store) (values atomic-load))
  (field (name offset) (type string) (min-length 1))
  (field (name step) (type integer) (optional yes))
  (field (name width) (type symbol) (values B) (values H) (values W) (values D) (optional yes))
  (field (name value) (type string) (repeat yes) (optional yes))
  (field (name refused) (type symbol) (values access-fault) (optional yes))
  (field (name derivation) (type string) (min-length 1))
  (field (name source) (type string) (min-length 1)))

(construct (name signal)
  (field (name line) (type symbol) (values machine-software) (values machine-timer) (values machine-external) (values supervisor-external))
  (field (name level) (type integer))
  (field (name after) (type integer))
  (field (name derivation) (type string) (min-length 1))
  (field (name source) (type string) (min-length 1)))

(construct (name interrupt)
  (field (name region) (type string) (min-length 1))
  (field (name level) (type integer))
  (field (name after) (type integer))
  (field (name derivation) (type string) (min-length 1))
  (field (name source) (type string) (min-length 1)))

(construct (name written)
  (field (name region) (type string) (min-length 1))
  (field (name after) (type integer))
  (field (name address) (type string) (min-length 1))
  (field (name bytes) (type string) (min-length 1))
  (field (name zeros) (type integer) (optional yes))
  (field (name derivation) (type string) (min-length 1))
  (field (name source) (type string) (min-length 1)))

(construct (name passage)
  (field (name way) (type symbol) (values arrives) (values leaves))
  (field (name after) (type integer))
  (field (name bytes) (type string) (min-length 1))
  (field (name derivation) (type string) (min-length 1))
  (field (name source) (type string) (min-length 1)))

(construct (name disk)
  (field (name sectors) (type integer))
  (field (name sector) (type form) (head sector) (repeat yes) (optional yes)))

(construct (name sector)
  (field (name number) (type integer))
  (field (name before) (type string) (optional yes))
  (field (name after) (type string) (optional yes))
  (field (name derivation) (type string) (min-length 1)))

(construct (name asks)
  (field (name status) (type symbol) (values pass) (values fail) (values reset))
  (field (name code) (type integer) (optional yes))
  (field (name derivation) (type string) (min-length 1))
  (field (name source) (type string) (min-length 1)))

(construct (name register)
  (field (name reg) (type string) (min-length 1))
  (field (name value) (type string) (min-length 1))
  (field (name derivation) (type string) (min-length 1)))
