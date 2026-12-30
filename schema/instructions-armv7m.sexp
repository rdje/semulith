;; instructions-armv7m.sexp: the schema of definitions/arm/v7m.sexp (`CPU-ARMV7M.1`), the instructions of Armv7-M.
;;
;; It declares what `schema/instructions.sexp` declares for Armv6-M, and besides it what only Armv7-M has. A schema has a closed set of operators, so
;; that each language has a file of its own. `scripts/gen_thumb2.py` validates the definition against it, checks what a schema cannot say, and writes
;; one function for each row.
;;
;; VALUES are 32 bits wide and unsigned. A bare name is a field of the encoding, a name bound by `let`, or `pc`. Operators are positional.

(schema (id "instructions-armv7m"))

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
  (field (name effect) (type form) (head let) (head seq) (head if)))

(construct (name instruction)
  (field (name name) (type symbol))
  (field (name page) (type string) (pattern "^[AB][0-9]\\.[0-9]\\.[0-9]+\\Z"))     ; the manual's section
  (field (name encoding) (type string) (pattern "^[01][A-Za-z0-9:()/ ]*\\Z"))     ; the manual's diagram, from the highest bit down
  (field (name syntax) (type string) (min-length 1))
  (field (name cycles) (type integer) (optional yes))                            ; one of these two
  (field (name cycles-by) (type form) (optional yes) (head add) (head if) (head divide-cycles) (head divide-signed-cycles))
  (field (name see) (type symbol) (repeat yes) (optional yes) (unique yes))      ; a narrower row that wins
  (field (name ignored) (type symbol) (repeat yes) (optional yes) (unique yes))  ; a field without effect
  (field (name extension) (type symbol) (optional yes) (values dsp) (values fp))   ; UNDEFINED on a processor without DSP; a usage fault without the unit
  (field (name unpredictable) (type form) (optional yes)
         (head eq) (head ltu) (head and) (head or) (head bad) (head inside-it) (head mid-it) (head no-constant) (head not-special))
  (field (name effect) (type form)
         (head let) (head seq) (head if) (head when) (head nothing) (head set) (head set-special) (head set-s) (head set-float-status) (head store) (head store-user) (head branch) (head branch-exchange)
         (head mask-interrupts) (head start-it) (head clear-exclusive) (head breakpoint) (head undefined) (head supervisor-call) (head coprocessor)
         (head wait-for-event) (head wait-for-interrupt) (head send-event)
         (head set-nz) (head sum-flags) (head narrow-sum) (head narrow-logic) (head narrow-shift) (head wide-sum) (head wide-logic) (head test) (head add-long)))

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
(operator (name s) (fixed 1))                 ; the floating-point register with this number, 0 to 31
(operator (name float-status) (fixed 0))      ; FPSCR
(operator (name float-add) (fixed 2))         ; the manual's FPAdd and so on, as FPSCR says; what happened stands there afterwards
(operator (name float-sub) (fixed 2))
(operator (name float-mul) (fixed 2))
(operator (name float-div) (fixed 2))
(operator (name float-mul-add) (fixed 3))     ; (float-mul-add addend a b): one rounding
(operator (name float-sqrt) (fixed 1))
(operator (name float-constant) (fixed 1))    ; of eight bits (table A6-6)
(operator (name float-compare) (fixed 3))     ; (float-compare a b strict): the flags in bits 31 to 28; strict: a quiet NaN is an operation without meaning too
(operator (name float-to-fixed) (fixed 5))    ; (float-to-fixed value bits places unsigned towards-zero)
(operator (name float-from-fixed) (fixed 5))  ; (float-from-fixed value bits places unsigned nearest)
(operator (name float-from-half) (fixed 1))
(operator (name float-to-half) (fixed 1))
(operator (name load-singles) (fixed 2))      ; (load-singles count address): so many words; only in a `let`
(operator (name load-list) (fixed 2))         ; (load-list registers address): a word for each bit that is 1; only in a `let`
(operator (name refill) (fixed 0))            ; the cycles until a branch goes on, 1 to 3
(operator (name expand) (fixed 1))            ; the constant of twelve bits i:imm3:imm8, and the carry that goes with it
(operator (name expand-carry) (fixed 1))
(operator (name shift) (fixed 3))             ; (shift type number value): a number of 0 means 32, or a rotation through C
(operator (name shift-carry) (fixed 3))
(operator (name halves) (fixed 2))            ; (halves low high): the lower half of each
(operator (name bytes) (fixed 4))             ; the lowest byte of each, the lowest first
(operator (name byte) (fixed 2))              ; (byte number value), and as a signed number
(operator (name signed-byte) (fixed 2))
(operator (name half) (fixed 2))
(operator (name signed-half) (fixed 2))
(operator (name saturating-add) (fixed 2))    ; of signed numbers of 32 bits
(operator (name saturating-sub) (fixed 2))
(operator (name select) (fixed 2))            ; (select a b): a byte of a where GE has a 1, else that of b
(operator (name byte-differences) (fixed 2))  ; the sum of the four distances
(operator (name reverse-bytes) (fixed 1))
(operator (name reverse-bits) (fixed 1))
(operator (name leading-zeros) (fixed 1))
(operator (name mul-high) (fixed 2))          ; the upper 32 bits of a product of 64
(operator (name mul-high-signed) (fixed 2))
(operator (name signed-saturate) (fixed 2))   ; (signed-saturate bits value): the nearest value that fits
(operator (name unsigned-saturate) (fixed 2))
(operator (name divide) (fixed 2))            ; can fail: a division by 0 is a fault if the program asks for it
(operator (name divide-signed) (fixed 2))
(operator (name divide-cycles) (fixed 2))
(operator (name divide-signed-cycles) (fixed 2))
(operator (name load-aligned) (fixed 2))
(operator (name load-user) (fixed 2))
(operator (name load-exclusive) (fixed 2))
(operator (name store-exclusive) (fixed 3))   ; (store-exclusive bytes address value): 0 if it stored, else 1

;; ---- conditions ----------------------------------------------------------------------------------------------------------------
(operator (name eq) (fixed 2))
(operator (name ltu) (fixed 2))
(operator (name condition) (fixed 1))         ; whether the flags fulfil the condition with this number
(operator (name not-special) (fixed 1))       ; whether no special register has this number
(operator (name outside-it) (fixed 0))
(operator (name inside-it) (fixed 0))
(operator (name mid-it) (fixed 0))            ; inside, and not the last one
(operator (name bad) (variadic) (min 1))      ; whether one of these register numbers is 13 or 15
(operator (name no-constant) (fixed 1))
(operator (name no-dsp) (fixed 0))
(operator (name not-negative) (fixed 1))
(operator (name no-room) (fixed 3))           ; whether the sum of three signed numbers needs more than 32 bits
(operator (name signed-overflow) (fixed 2))   ; whether saturation changes the value
(operator (name unsigned-overflow) (fixed 2))

;; ---- effects, in the order in which they are written ------------------------------------------------------------------------------
(operator (name nothing) (fixed 0))
(operator (name seq) (variadic) (min 2))
(operator (name let) (variadic) (min 3))      ; (let name value ... effect ...): each value may use the names before it
(operator (name when) (variadic) (min 2))     ; (when condition effect ...)
(operator (name set) (fixed 2))               ; (set number value)
(operator (name set-special) (fixed 3))       ; (set-special number mask value)
(operator (name set-flag) (fixed 2))          ; (set-flag n|z|c|v condition)
(operator (name set-s) (fixed 2))             ; (set-s number value)
(operator (name set-float-flags) (fixed 1))   ; N, Z, C and V of FPSCR, from bits 31 to 28
(operator (name set-float-status) (fixed 1))
(operator (name set-singles) (fixed 3))       ; (set-singles first count values)
(operator (name store-singles) (fixed 3))     ; (store-singles first count address)
(operator (name set-list) (fixed 2))          ; (set-list registers values)
(operator (name store) (fixed 3))             ; (store bytes address value)
(operator (name store-list) (fixed 2))        ; (store-list registers address)
(operator (name branch) (fixed 1))
(operator (name branch-exchange) (fixed 1))   ; a branch that may be the return from an exception
(operator (name branch-link-exchange) (fixed 1))
(operator (name mask-interrupts) (fixed 3))   ; (mask-interrupts value PRIMASK? FAULTMASK?)
(operator (name start-it) (fixed 1))
(operator (name clear-exclusive) (fixed 0))
(operator (name set-q) (fixed 0))
(operator (name set-ge) (fixed 1))
(operator (name store-aligned) (fixed 3))
(operator (name store-user) (fixed 3))
(operator (name coprocessor) (fixed 1))       ; stands alone: the instruction ends here
(operator (name breakpoint) (fixed 1))
(operator (name undefined) (fixed 0))
(operator (name supervisor-call) (fixed 0))
(operator (name wait-for-event) (fixed 0))
(operator (name wait-for-interrupt) (fixed 0))
(operator (name send-event) (fixed 0))

;; ---- the rules that definitions/arm/v7m.sexp declares ---------------------------------------------------------------------------------
(operator (name set-nz) (fixed 1))
(operator (name sum-flags) (fixed 3))
(operator (name narrow-sum) (fixed 4))
(operator (name narrow-logic) (fixed 2))
(operator (name narrow-shift) (fixed 3))
(operator (name wide-sum) (fixed 5))
(operator (name wide-logic) (fixed 4))
(operator (name test) (fixed 2))
(operator (name load-word) (fixed 2))
(operator (name marked-halves) (fixed 5))
(operator (name marked-bytes) (fixed 9))
(operator (name saturated-halves) (fixed 3))
(operator (name saturated-bytes) (fixed 5))
(operator (name unsigned-saturated-halves) (fixed 3))
(operator (name unsigned-saturated-bytes) (fixed 5))
(operator (name halved-halves) (fixed 3))
(operator (name halved-bytes) (fixed 5))
(operator (name add-long) (fixed 4))
