;; registers.sexp — the schema for the registers of a device and where they are (profiles/<device>/registers.sexp, BOARD-COMPOSE.2).
;;
;; `state.sexp` says what a register holds. This file says how a program reaches it: its distance from the device's base, the widths of access that its
;; source gives, and the direction. An offset that no register here covers is reserved. A requirement of the same unit states each fact in words.

(schema (id "registers"))

(construct (name registers)
  (field (name profile_id) (type string) (min-length 1))
  (field (name note) (type string) (min-length 1))
  (field (name register) (type form) (head register) (repeat yes) (min 1)))

;; `at` is the first one's distance. `width_bits` is the register's size and `access_bits` each width in which a program may reach it.
;; `each` makes an array of it, and a second `each` an array of arrays. `when` names a bit of another register that decides whether this one is there.
(construct (name register)
  (field (name id) (type string) (pattern "^[a-z][a-z0-9_]*\\Z"))
  (field (name at) (type integer))
  (field (name width_bits) (type integer))
  (field (name access_bits) (type integer) (repeat yes) (min 1) (unique yes))
  (field (name access) (type symbol) (values read) (values write) (values read-write))
  (field (name each) (type form) (head each) (repeat yes) (optional yes))
  (field (name when) (type form) (head when) (optional yes))
  (field (name requirement) (type string) (pattern "^REQ-[A-Z0-9-]+\\Z")))

;; One for each `of`, numbered from `first`, `apart` bytes from one to the next. A count is a number, or what the board has: its harts, or the shape of its controller.
(construct (name each)
  (field (name of) (type string) (min-length 1))
  (field (name first) (type integer))
  (field (name apart) (type integer))
  (field (name count) (type integer) (optional yes))
  (field (name count-of) (type symbol) (values harts) (values sources) (values source-words) (values contexts) (optional yes)))

(construct (name when)
  (field (name register) (type string) (min-length 1))
  (field (name bit) (type integer))
  (field (name is) (type integer)))
