;; system.sexp — the schema for one whole software system that runs on a modelled board (systems/<id>/system.sexp).
;;
;; Every byte that reaches the board's memory comes from here: each download is named by address, size and SHA-256, and so is the file taken out of it;
;; the authored files beside the document (the board's description for the kernel, the first program, and what is typed on the serial port) are named by path. `scripts/linux_system.py`
;; fetches, builds and runs it, and refuses a byte that differs. What a run must show is stated here too, before it runs (P6-LINUX.1).

(schema (id "system"))

(construct (name system)
  (field (name id) (type string) (min-length 1))
  (field (name board) (type string) (min-length 1))
  (field (name purpose) (type string) (min-length 1))
  (field (name download) (type form) (head download) (repeat yes))
  (field (name device_tree) (type string) (min-length 1))
  (field (name first_program) (type string) (min-length 1))
  (field (name session) (type string) (optional yes) (min-length 1))
  (field (name boot_arguments) (type string) (min-length 1))
  (field (name place) (type form) (head place))
  (field (name image_sha256) (type string) (pattern "^[0-9a-f]{64}\\Z"))
  (field (name expect) (type form) (head expect)))

;; `member`: the file taken out of the archive; `packing gzip`: that file is itself compressed. A download that is used whole names no member.
(construct (name download)
  (field (name role) (type symbol) (values firmware) (values kernel) (values root))
  (field (name title) (type string) (min-length 1))
  (field (name licence) (type string) (min-length 1))
  (field (name url) (type string) (min-length 1))
  (field (name byte_size) (type integer))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z"))
  (field (name member) (type string) (optional yes) (min-length 1))
  (field (name packing) (type symbol) (values gzip) (optional yes))
  (field (name content_sha256) (type string) (optional yes) (pattern "^[0-9a-f]{64}\\Z")))

;; Where each part goes in memory: the kernel at the address its own header asks for, the rest above it.
(construct (name place)
  (field (name kernel) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z"))
  (field (name root) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z"))
  (field (name start) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z"))
  (field (name device_tree) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z")))

;; `line`: text the console must show, each at least once and in this order. `never`: text it must not show. `shared_least`: how often, at least, the timer must take the processor
;; from a program so that another goes on. The board's command counts that on the processor itself.
(construct (name expect)
  (field (name line) (type string) (repeat yes) (min-length 1))
  (field (name never) (type string) (repeat yes) (min-length 1))
  (field (name exit_status) (type integer))
  (field (name restarts) (type integer) (optional yes))
  (field (name shared_least) (type integer) (optional yes))
  (field (name step_bound) (type integer)))
