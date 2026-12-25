;; entry.sexp — the schema for an entry contract: what a program expects of the machine at its first instruction (systems/<id>.sexp).
;;
;; Each requirement cites the program's own documentation, or says that it is this laboratory's. `scripts/linux_entry.py` has one check for each value of `check` (P6-LINUX.3).

(schema (id "entry"))

(construct (name entry)
  (field (name id) (type string) (min-length 1))
  (field (name purpose) (type string) (min-length 1))
  (field (name source) (type form) (head source) (repeat yes))
  (field (name requirement) (type form) (head requirement) (repeat yes))
  (field (name outside) (type string) (repeat yes) (min-length 1)))

(construct (name source)
  (field (name id) (type string) (min-length 1))
  (field (name title) (type string) (min-length 1))
  (field (name url) (type string) (min-length 1))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z")))

;; `source` names one of the document's sources and `at` a heading of it. A requirement without them is `authority laboratory`.
(construct (name requirement)
  (field (name id) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1))
  (field (name authority) (type symbol) (values documentation) (values laboratory))
  (field (name source) (type string) (optional yes) (min-length 1))
  (field (name at) (type string) (optional yes) (min-length 1))
  (field (name check) (type symbol) (values hart-id) (values device-tree) (values no-translation) (values firmware-reserved) (values placement) (values supervisor)))
