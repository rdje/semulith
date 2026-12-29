;; instructions.sexp: the schema for a set of instructions whose rows hold encoding and effect together (definitions/arm/v6m.sexp, MCU-RP2040.1).
;;
;; An architecture whose manual gives each encoding a diagram, an effect and a time has all three in one row here. `scripts/gen_thumb.py`
;; validates the file against this schema, checks what a schema cannot say (two rows with one encoding, a name that nothing binds, a register
;; that changes before a memory access) and writes one function for each row.
;;
;; VALUES are 32 bits wide and unsigned. A bare name is a field of the encoding, a name bound by `let`, or `pc`. Operators are positional.

(schema (id "instructions"))

(construct (name instructions)
  (field (name id) (type string) (min-length 1))
  (field (name source) (type symbol))
  (field (name cycles-source) (type symbol))
  (field (name rule) (type form) (head rule) (repeat yes) (optional yes))
  (field (name instruction) (type form) (head instruction) (repeat yes) (min 1)))

;; An effect that many rows share, with names for what it takes. A row uses it like an operator, so its name is declared as one below.
(construct (name rule)
  (field (name name) (type symbol))
  (field (name takes) (type symbol) (repeat yes) (min 1) (unique yes))
  (field (name effect) (type form) (head let) (head seq)))

(construct (name instruction)
  (field (name name) (type symbol))
  (field (name page) (type string) (pattern "^[AB][0-9]\\.[0-9]\\.[0-9]+\\Z"))     ; the manual's section
  (field (name encoding) (type string) (pattern "^[01][A-Za-z0-9:()/ ]*\\Z"))     ; the manual's diagram, from the highest bit down
  (field (name syntax) (type string) (min-length 1))
  (field (name cycles) (type integer) (optional yes))                            ; one of these two
  (field (name cycles-by) (type form) (optional yes) (head add) (head if) (head multiplier))
  (field (name see) (type symbol) (repeat yes) (optional yes) (unique yes))      ; a narrower row that wins
  (field (name ignored) (type symbol) (repeat yes) (optional yes) (unique yes))  ; a field without effect
  (field (name unpredictable) (type form) (optional yes) (head eq) (head and) (head or))
  (field (name effect) (type form)
         (head let) (head seq) (head nothing) (head set) (head set-special) (head set-nz) (head sum-flags) (head when) (head store)
         (head branch) (head branch-exchange) (head mask-interrupts) (head breakpoint) (head undefined) (head supervisor-call)
         (head wait-for-event) (head wait-for-interrupt) (head send-event)))

;; ---- values -------------------------------------------------------------------------------------------------------------------
(operator (name r) (fixed 1))                 ; the register with this number
(operator (name special) (fixed 1))           ; the special register with this number
(operator (name flag) (fixed 1) (arg symbol))
(operator (name add) (variadic) (min 2))
(operator (name sub) (fixed 2))
(operator (name mul) (variadic) (min 2))
(operator (name and) (variadic) (min 2))      ; of values bit by bit, of conditions both
(operator (name or) (variadic) (min 2))
(operator (name xor) (variadic) (min 2))
(operator (name not) (fixed 1))
(operator (name count) (fixed 1))             ; how many bits are 1
(operator (name bits) (fixed 3))              ; (bits high low value)
(operator (name concat) (variadic) (min 2))   ; fields and conditions side by side, the first one on top
(operator (name sext) (fixed 2))              ; (sext width value)
(operator (name if) (fixed 3))                ; also an effect: (if condition then else)
(operator (name lsl) (fixed 2))               ; shifts by any amount from 0 up
(operator (name lsr) (fixed 2))
(operator (name asr) (fixed 2))
(operator (name ror) (fixed 2))
(operator (name lsl-carry) (fixed 2))         ; the bit that such a shift leaves in C, which is the old C for a shift by 0
(operator (name lsr-carry) (fixed 2))
(operator (name asr-carry) (fixed 2))
(operator (name ror-carry) (fixed 2))
(operator (name carry) (fixed 3))             ; C and V of the sum of two values and a carry
(operator (name overflow) (fixed 3))
(operator (name load) (fixed 2))              ; (load bytes address)
(operator (name load-list) (fixed 2))         ; (load-list registers address): a word for each bit that is 1; only in a `let`
(operator (name multiplier) (fixed 0))        ; the cycles of a multiplication, which the processor's maker chooses

;; ---- conditions ----------------------------------------------------------------------------------------------------------------
(operator (name eq) (fixed 2))
(operator (name ltu) (fixed 2))
(operator (name condition) (fixed 1))         ; whether the flags fulfil the condition with this number
(operator (name not-special) (fixed 1))       ; whether no special register has this number

;; ---- effects, in the order in which they are written ------------------------------------------------------------------------------
(operator (name nothing) (fixed 0))
(operator (name seq) (variadic) (min 2))
(operator (name let) (variadic) (min 3))      ; (let name value ... effect ...): each value may use the names before it
(operator (name when) (variadic) (min 2))     ; (when condition effect ...)
(operator (name set) (fixed 2))               ; (set number value)
(operator (name set-special) (fixed 2))
(operator (name set-flag) (fixed 2))          ; (set-flag n|z|c|v condition)
(operator (name set-list) (fixed 2))          ; (set-list registers values)
(operator (name store) (fixed 3))             ; (store bytes address value)
(operator (name store-list) (fixed 2))        ; (store-list registers address)
(operator (name branch) (fixed 1))
(operator (name branch-exchange) (fixed 1))   ; a branch that may be the return from an exception
(operator (name branch-link-exchange) (fixed 1))
(operator (name mask-interrupts) (fixed 1))
(operator (name breakpoint) (fixed 1))
(operator (name undefined) (fixed 0))
(operator (name supervisor-call) (fixed 0))
(operator (name wait-for-event) (fixed 0))
(operator (name wait-for-interrupt) (fixed 0))
(operator (name send-event) (fixed 0))

;; ---- the rules that definitions/arm/v6m.sexp declares ---------------------------------------------------------------------------------
(operator (name set-nz) (fixed 1))
(operator (name sum-flags) (fixed 3))
