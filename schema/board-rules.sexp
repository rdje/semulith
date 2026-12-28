;; board-rules.sexp — the schema for the rules that every board keeps (systems/board-rules-v0.sexp, BOARD-COMPOSE.1).
;;
;; A rule says what holds, why, and where that comes from. `kept-by` says who refuses a board that breaks it, and with it comes the proof:
;;   rules, reader   a control: the frozen board changed in that one point, which is refused by the rule's name (`scripts/board_rules.py --self-test`)
;;   tool            the control of the tool that refuses it, by file and name
;;   nothing         an open rule: the leaf that will keep it, and what a broken board does today

(schema (id "board-rules"))

(construct (name board-rules)
  (field (name id) (type string) (min-length 1))
  (field (name purpose) (type string) (min-length 1))
  (field (name board) (type string) (min-length 1))
  (field (name outside) (type string) (repeat yes) (min-length 1)))

(construct (name rule)
  (field (name id) (type string) (pattern "^BR-[A-Z0-9-]+\\Z"))
  (field (name of) (type symbol) (values description) (values processor) (values part) (values start))
  (field (name statement) (type string) (min-length 1))
  (field (name reason) (type string) (min-length 1))
  (field (name authority) (type symbol) (values specification) (values contract) (values laboratory))
  (field (name source) (type string) (min-length 1))
  (field (name kept-by) (type symbol) (values rules) (values reader) (values tool) (values nothing))
  (field (name control) (type form) (head control) (repeat yes) (optional yes))
  (field (name controlled-in) (type form) (head controlled-in) (optional yes))
  (field (name open) (type form) (head open) (optional yes)))

(construct (name control)
  (field (name change) (type form) (head change) (repeat yes) (min 1)))

(construct (name change)
  (field (name from) (type string) (min-length 1))
  (field (name to) (type string)))

(construct (name controlled-in)
  (field (name file) (type string) (min-length 1))
  (field (name name) (type string) (min-length 1)))

(construct (name open)
  (field (name owner) (type string) (pattern "^[A-Z0-9-]+\\.[0-9]+\\Z"))
  (field (name today) (type string) (min-length 1)))
