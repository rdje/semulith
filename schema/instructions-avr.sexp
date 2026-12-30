;; instructions-avr.sexp: the schema for the instructions of an AVR core (definitions/avr/avre-plus.sexp, MCU-AVR.1).
;;
;; The form is that of `instructions.sexp`: a row holds the encoding, the effect and the time of one instruction. The words are other ones, because an
;; AVR has registers of eight bits and pairs of them, two memories, and flags that the manual defines bit by bit. `scripts/gen_avr.py` validates the
;; file against this schema, checks what a schema cannot say, and writes one function for each row.
;;
;; VALUES are 32 bits wide and unsigned; a register takes the lowest eight of them. A bare name is a field of the encoding, a name bound by `let`, or
;; `next`, the address of the word after the instruction. Operators are positional.

(schema (id "instructions-avr"))

(construct (name instructions)
  (field (name id) (type string) (min-length 1))
  (field (name source) (type symbol))
  (field (name rule) (type form) (head rule) (repeat yes) (optional yes))
  (field (name instruction) (type form) (head instruction) (repeat yes) (min 1))
  (field (name alias) (type form) (head alias) (repeat yes) (optional yes)))

;; An effect that many rows share, with names for what it takes. A row uses it like an operator, so its name is declared as one below.
(construct (name rule)
  (field (name name) (type symbol))
  (field (name takes) (type symbol) (repeat yes) (min 1) (unique yes))
  (field (name effect) (type form) (head let) (head seq)))

(construct (name instruction)
  (field (name name) (type symbol))
  (field (name page) (type string) (pattern "^6\\.[0-9]+\\Z"))                   ; the manual's section
  (field (name encoding) (type string) (pattern "^[01][A-Za-z01 /]*\\Z"))        ; the manual's opcode, four bits to a group
  (field (name syntax) (type string) (min-length 1))
  (field (name cycles) (type integer))
  (field (name undefined-result) (type form) (optional yes) (head one-of))
  (field (name effect) (type form)
         (head let) (head seq) (head nothing) (head set) (head set-pair) (head set-bit) (head set-flag) (head set-status) (head set-io-bit) (head when)
         (head store) (head push) (head jump) (head store-program) (head break) (head sleep) (head watchdog-reset)))

;; Another name that the manual gives to a row with some of its operands fixed.
(construct (name alias)
  (field (name page) (type string) (pattern "^6\\.[0-9]+\\Z"))
  (field (name syntax) (type string) (min-length 1))
  (field (name is) (type string) (min-length 1)))

;; ---- values -------------------------------------------------------------------------------------------------------------------
(operator (name reg) (fixed 1))               ; the register with this number
(operator (name pair) (fixed 1))              ; the register above this one, and this one, as sixteen bits
(operator (name flag) (fixed 1) (arg symbol))
(operator (name add) (variadic) (min 2))
(operator (name sub) (fixed 2))
(operator (name mul) (variadic) (min 2))
(operator (name and) (variadic) (min 2))      ; of values bit by bit, of conditions both
(operator (name or) (variadic) (min 2))
(operator (name xor) (variadic) (min 2))
(operator (name low) (fixed 2))               ; (low width value): the lowest bits
(operator (name bits) (fixed 3))              ; (bits high low value)
(operator (name sext) (fixed 2))              ; (sext width value)
(operator (name load) (fixed 1))              ; a byte of the data space, where registers and devices are too
(operator (name program) (fixed 1))           ; a byte of the program memory
(operator (name pop) (fixed 0))
(operator (name pop-address) (fixed 0))

;; ---- conditions ----------------------------------------------------------------------------------------------------------------
(operator (name eq) (fixed 2))
(operator (name ne) (fixed 2))
(operator (name bit) (fixed 2))               ; (bit number value): it is 1
(operator (name clear) (fixed 2))             ; (clear number value): it is 0
(operator (name status) (fixed 1))            ; the bit of the status register with this number is 1
(operator (name no-status) (fixed 1))
(operator (name one-of) (fixed 3))            ; (one-of value number number)

;; ---- effects, in the order in which they are written ------------------------------------------------------------------------------
(operator (name nothing) (fixed 0))
(operator (name seq) (variadic) (min 2))
(operator (name let) (variadic) (min 3))      ; (let name value ... effect ...): each value may use the names before it
(operator (name when) (variadic) (min 2))     ; (when condition effect ...)
(operator (name set) (fixed 2))               ; (set number value)
(operator (name set-pair) (fixed 2))
(operator (name set-bit) (fixed 3))           ; (set-bit register bit value)
(operator (name set-flag) (fixed 2))          ; (set-flag c|z|n|v|s|h|t condition)
(operator (name set-status) (fixed 2))        ; (set-status bit value): I among them, which has a rule of its own
(operator (name set-io-bit) (fixed 3))        ; (set-io-bit register bit value): one of the first 32 registers of the devices
(operator (name store) (fixed 2))             ; (store address value)
(operator (name push) (fixed 1))
(operator (name push-address) (fixed 1))
(operator (name jump) (fixed 1))
(operator (name branch) (fixed 1))            ; a jump of a conditional branch, which takes a cycle more
(operator (name skip) (fixed 0))              ; over the next instruction, a cycle for each of its words
(operator (name store-program) (fixed 2))     ; what SPM does with an address and a word, which the chip decides
(operator (name break) (fixed 0))
(operator (name sleep) (fixed 0))
(operator (name watchdog-reset) (fixed 0))

;; ---- the rules that definitions/avr/avre-plus.sexp declares ---------------------------------------------------------------------------
(operator (name signs) (fixed 1))
(operator (name add-flags) (fixed 3))
(operator (name subtract-flags) (fixed 3))
(operator (name subtract-carry-flags) (fixed 3))
(operator (name logic-flags) (fixed 1))
(operator (name shift-flags) (fixed 2))
(operator (name multiply-flags) (fixed 2))
