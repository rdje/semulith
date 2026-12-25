;; services.sexp — the schema for a firmware contract: the calls a program makes to the firmware below it, and what each must answer (systems/<id>.sexp).
;;
;; `scripts/linux_firmware.py` makes the calls in their order, from supervisor mode, on the board and with the firmware of a system of systems/ (P6-LINUX.2).

(schema (id "services"))

(construct (name services)
  (field (name id) (type string) (min-length 1))
  (field (name purpose) (type string) (min-length 1))
  (field (name source) (type form) (head source) (repeat yes))
  (field (name call) (type form) (head call) (repeat yes))
  (field (name outside) (type string) (repeat yes) (min-length 1)))

(construct (name source)
  (field (name id) (type string) (min-length 1))
  (field (name title) (type string) (min-length 1))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z")))

;; `at` is a section of the source. An `argument` is a number, or a word for one that is known only at the call: `soon` is the time then plus 20,000 ticks, `text` and `buffer` are
;; addresses. `value` is the exact value returned; `least` and `below` bound it. `then` names what must be seen after the call.
(construct (name call)
  (field (name id) (type string) (min-length 1))
  (field (name service) (type symbol) (values base) (values timer) (values console) (values interrupt) (values hart) (values reset))
  (field (name at) (type string) (min-length 1))
  (field (name statement) (type string) (min-length 1))
  (field (name extension) (type string) (pattern "^0x[0-9A-F]{2,8}\\Z"))
  (field (name function) (type integer))
  (field (name argument) (type string) (repeat yes) (optional yes) (pattern "^(0x[0-9A-F]{1,16}|soon|text|buffer|length)\\Z"))
  (field (name error) (type integer))
  (field (name value) (type string) (optional yes) (pattern "^0x[0-9A-F]{1,16}\\Z"))
  (field (name least) (type string) (optional yes) (pattern "^0x[0-9A-F]{1,16}\\Z"))
  (field (name below) (type string) (optional yes) (pattern "^0x[0-9A-F]{1,16}\\Z"))
  (field (name then) (type symbol) (optional yes) (values timer-fires) (values timer-quiet) (values software-fires) (values time-passed) (values text-shown) (values byte-shown) (values input-read) (values run-ends)))
