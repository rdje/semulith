;; The Armv7-M architecture, one row per encoding (`ARM-ALL.2`): the instructions of 16 bits, and what holds for all files of this folder.
;; `wide.sexp` and `registers.sexp` have the instructions of 32 bits.
;;
;; HAND-WRITTEN from the Armv7-M Architecture Reference Manual, DDI 0403E.e, and for the cycles from the Cortex-M4 Technical
;; Reference Manual, 100166_0001 (r0p1), table 3-1. `source` and `cycles-source` name the two in `materials/catalog.sexp`.
;; `scripts/gen_thumb2.py` reads this file, checks it and writes the engine's decoder and one function per row.
;; `schema/instructions-armv7m.sexp` declares the forms.
;;
;; What `definitions/arm/v6m.sexp` says of its rows holds here too: the encoding is the manual's diagram, `(see ROW)` names a narrower
;; row that wins, the effect happens in the order in which it is written, all values have 32 bits, `pc` is the address of the
;; instruction plus 4, and an access to memory stands before the first change of a register. What is new:
;;
;; THE IT BLOCK. IT makes up to four instructions depend on a condition (§A7.3.2). The engine asks for the condition before it runs a row,
;; so that no row speaks of it. `(outside-it)` is the manual's `!InITBlock()`: most 16-bit instructions change the flags only there.
;; `(inside-it)` is `InITBlock()`, `(mid-it)` is `InITBlock() && !LastInITBlock()`; an instruction that may not stand there is UNPREDICTABLE.
;;
;; CONSTANTS. `(expand X)` is `ThumbExpandImm` of the twelve bits i:imm3:imm8 (§A5.3.2), `(expand-carry X)` the carry that goes with
;; it, and `(no-constant X)` says that the manual gives the twelve bits no meaning.
;;
;; SHIFTS. `(shift TYPE N V)` is `Shift(V, DecodeImmShift(TYPE, N))` (§A7.4.2): N is five bits, and 0 means 32, or RRX for type 3.
;;
;; MEMORY. `(load N A)` and `(store N A V)` may have any address, unless a program forbids it with CCR.UNALIGN_TRP. The `-aligned` ones
;; are the manual's `MemA`: an address that is not a multiple of N is a fault. The `-user` ones have the rights of a program without privilege.
;;
;; ONE ENCODING, TWO ROWS. The forms with P, U and W mean something else, or nothing, for some of the eight values of the three bits. Such an
;; encoding is written as a row for `P U W = 1 0 0` (`-below`) and one for `W = 1` (`-back`, which changes the base register).
;;
;; UNPREDICTABLE is treated as UNDEFINED, which the manual allows, and is reported (decision `v7m-what-the-architecture-leaves-open`).
;;
;; CYCLES are those of table 3-1 with memory that never waits. `(refill)` is its P, "the number of cycles required for a pipeline refill",
;; 1 to 3, which the processor's options say. Neighbouring loads that overlap, and an IT that takes no time, are not modelled.
;; The manual of revision r0p0 (DDI 0439B) gave MLA and MLS two cycles; its errata sheet of 2010 and the later manual say one.
;; Where the table says "1 or 2" (CPS, MRS, MSR), it is 2 here. DSB and DMB take their one cycle; ISB fills the pipeline again.

(instructions
  (id "arm/v7m")
  (source ARM-ARMV7M-DDI0403E)
  (cycles-source ARM-CORTEX-M4-100166-0001)

  ;; ---- rules that many rows share ------------------------------------------------------------------------------------------------
  (rule (name set-nz) (takes result)
    (effect (seq
      (set-flag n (bits 31 31 result))
      (set-flag z (eq result 0)))))
  ;; The four flags of AddWithCarry (§A2.2.1).
  (rule (name sum-flags) (takes a) (takes b) (takes carry-in)
    (effect (seq
      (set-nz (add a b carry-in))
      (set-flag c (carry a b carry-in))
      (set-flag v (overflow a b carry-in)))))
  ;; A 16-bit instruction: its flags change outside an IT block only.
  (rule (name narrow-sum) (takes d) (takes a) (takes b) (takes carry-in)
    (effect (seq
      (set d (add a b carry-in))
      (when (outside-it) (sum-flags a b carry-in)))))
  (rule (name narrow-logic) (takes d) (takes result)
    (effect (seq
      (set d result)
      (when (outside-it) (set-nz result)))))
  (rule (name narrow-shift) (takes d) (takes result) (takes carry-out)
    (effect (seq
      (set d result)
      (when (outside-it) (set-nz result) (set-flag c carry-out)))))
  ;; A 32-bit instruction: its bit S says whether the flags change.
  (rule (name wide-sum) (takes d) (takes s) (takes a) (takes b) (takes carry-in)
    (effect (seq
      (set d (add a b carry-in))
      (when s (sum-flags a b carry-in)))))
  (rule (name wide-logic) (takes d) (takes s) (takes result) (takes carry-out)
    (effect (seq
      (set d result)
      (when s (set-nz result) (set-flag c carry-out)))))
  (rule (name test) (takes result) (takes carry-out)
    (effect (seq
      (set-nz result)
      (set-flag c carry-out))))
  ;; A loaded word reaches its register, or is where the program goes on (LoadWritePC, §A2.3.1).
  (rule (name load-word) (takes t) (takes value)
    (effect (if (eq t 15) (branch-exchange value) (set t value))))

  ;; ---- §A5.2.1 shift by a number, add, subtract, move, compare --------------------------------------------------------------------
  (instruction (name lsl-immediate-1) (page "A7.7.68") (encoding "00000 imm5:5 Rm:3 Rd:3") (syntax "LSLS Rd,Rm,#imm5") (cycles 1)
    (see mov-register-2)
    (effect (let value (r Rm) (narrow-shift Rd (shift 0 imm5 value) (shift-carry 0 imm5 value)))))
  (instruction (name mov-register-2) (page "A7.7.77") (encoding "0000000000 Rm:3 Rd:3") (syntax "MOVS Rd,Rm") (cycles 1)
    (unpredictable (inside-it))
    (effect (let result (r Rm) (set Rd result) (set-nz result))))
  (instruction (name lsr-immediate-1) (page "A7.7.70") (encoding "00001 imm5:5 Rm:3 Rd:3") (syntax "LSRS Rd,Rm,#imm5") (cycles 1)
    (effect (let value (r Rm) (narrow-shift Rd (shift 1 imm5 value) (shift-carry 1 imm5 value)))))
  (instruction (name asr-immediate-1) (page "A7.7.10") (encoding "00010 imm5:5 Rm:3 Rd:3") (syntax "ASRS Rd,Rm,#imm5") (cycles 1)
    (effect (let value (r Rm) (narrow-shift Rd (shift 2 imm5 value) (shift-carry 2 imm5 value)))))
  (instruction (name add-register-1) (page "A7.7.4") (encoding "0001100 Rm:3 Rn:3 Rd:3") (syntax "ADDS Rd,Rn,Rm") (cycles 1)
    (effect (narrow-sum Rd (r Rn) (r Rm) 0)))
  (instruction (name sub-register-1) (page "A7.7.175") (encoding "0001101 Rm:3 Rn:3 Rd:3") (syntax "SUBS Rd,Rn,Rm") (cycles 1)
    (effect (narrow-sum Rd (r Rn) (not (r Rm)) 1)))
  (instruction (name add-immediate-1) (page "A7.7.3") (encoding "0001110 imm3:3 Rn:3 Rd:3") (syntax "ADDS Rd,Rn,#imm3") (cycles 1)
    (effect (narrow-sum Rd (r Rn) imm3 0)))
  (instruction (name sub-immediate-1) (page "A7.7.174") (encoding "0001111 imm3:3 Rn:3 Rd:3") (syntax "SUBS Rd,Rn,#imm3") (cycles 1)
    (effect (narrow-sum Rd (r Rn) (not imm3) 1)))
  (instruction (name mov-immediate-1) (page "A7.7.76") (encoding "00100 Rd:3 imm8:8") (syntax "MOVS Rd,#imm8") (cycles 1)
    (effect (narrow-logic Rd imm8)))
  (instruction (name cmp-immediate-1) (page "A7.7.27") (encoding "00101 Rn:3 imm8:8") (syntax "CMP Rn,#imm8") (cycles 1)
    (effect (sum-flags (r Rn) (not imm8) 1)))
  (instruction (name add-immediate-2) (page "A7.7.3") (encoding "00110 Rdn:3 imm8:8") (syntax "ADDS Rdn,#imm8") (cycles 1)
    (effect (narrow-sum Rdn (r Rdn) imm8 0)))
  (instruction (name sub-immediate-2) (page "A7.7.174") (encoding "00111 Rdn:3 imm8:8") (syntax "SUBS Rdn,#imm8") (cycles 1)
    (effect (narrow-sum Rdn (r Rdn) (not imm8) 1)))

  ;; ---- §A5.2.2 data processing ----------------------------------------------------------------------------------------------------
  (instruction (name and-register-1) (page "A7.7.9") (encoding "0100000000 Rm:3 Rdn:3") (syntax "ANDS Rdn,Rm") (cycles 1)
    (effect (narrow-logic Rdn (and (r Rdn) (r Rm)))))
  (instruction (name eor-register-1) (page "A7.7.36") (encoding "0100000001 Rm:3 Rdn:3") (syntax "EORS Rdn,Rm") (cycles 1)
    (effect (narrow-logic Rdn (xor (r Rdn) (r Rm)))))
  (instruction (name lsl-register-1) (page "A7.7.69") (encoding "0100000010 Rm:3 Rdn:3") (syntax "LSLS Rdn,Rm") (cycles 1)
    (effect (let value (r Rdn) amount (bits 7 0 (r Rm)) (narrow-shift Rdn (lsl value amount) (lsl-carry value amount)))))
  (instruction (name lsr-register-1) (page "A7.7.71") (encoding "0100000011 Rm:3 Rdn:3") (syntax "LSRS Rdn,Rm") (cycles 1)
    (effect (let value (r Rdn) amount (bits 7 0 (r Rm)) (narrow-shift Rdn (lsr value amount) (lsr-carry value amount)))))
  (instruction (name asr-register-1) (page "A7.7.11") (encoding "0100000100 Rm:3 Rdn:3") (syntax "ASRS Rdn,Rm") (cycles 1)
    (effect (let value (r Rdn) amount (bits 7 0 (r Rm)) (narrow-shift Rdn (asr value amount) (asr-carry value amount)))))
  (instruction (name adc-register-1) (page "A7.7.2") (encoding "0100000101 Rm:3 Rdn:3") (syntax "ADCS Rdn,Rm") (cycles 1)
    (effect (narrow-sum Rdn (r Rdn) (r Rm) (flag c))))
  (instruction (name sbc-register-1) (page "A7.7.125") (encoding "0100000110 Rm:3 Rdn:3") (syntax "SBCS Rdn,Rm") (cycles 1)
    (effect (narrow-sum Rdn (r Rdn) (not (r Rm)) (flag c))))
  (instruction (name ror-register-1) (page "A7.7.117") (encoding "0100000111 Rm:3 Rdn:3") (syntax "RORS Rdn,Rm") (cycles 1)
    (effect (let value (r Rdn) amount (bits 7 0 (r Rm)) (narrow-shift Rdn (ror value amount) (ror-carry value amount)))))
  (instruction (name tst-register-1) (page "A7.7.189") (encoding "0100001000 Rm:3 Rn:3") (syntax "TST Rn,Rm") (cycles 1)
    (effect (set-nz (and (r Rn) (r Rm)))))
  (instruction (name rsb-immediate-1) (page "A7.7.119") (encoding "0100001001 Rn:3 Rd:3") (syntax "RSBS Rd,Rn,#0") (cycles 1)
    (effect (narrow-sum Rd (not (r Rn)) 0 1)))
  (instruction (name cmp-register-1) (page "A7.7.28") (encoding "0100001010 Rm:3 Rn:3") (syntax "CMP Rn,Rm") (cycles 1)
    (effect (sum-flags (r Rn) (not (r Rm)) 1)))
  (instruction (name cmn-register-1) (page "A7.7.26") (encoding "0100001011 Rm:3 Rn:3") (syntax "CMN Rn,Rm") (cycles 1)
    (effect (sum-flags (r Rn) (r Rm) 0)))
  (instruction (name orr-register-1) (page "A7.7.92") (encoding "0100001100 Rm:3 Rdn:3") (syntax "ORRS Rdn,Rm") (cycles 1)
    (effect (narrow-logic Rdn (or (r Rdn) (r Rm)))))
  (instruction (name mul-1) (page "A7.7.84") (encoding "0100001101 Rn:3 Rdm:3") (syntax "MULS Rdm,Rn,Rdm") (cycles 1)
    (effect (narrow-logic Rdm (mul (r Rn) (r Rdm)))))
  (instruction (name bic-register-1) (page "A7.7.16") (encoding "0100001110 Rm:3 Rdn:3") (syntax "BICS Rdn,Rm") (cycles 1)
    (effect (narrow-logic Rdn (and (r Rdn) (not (r Rm))))))
  (instruction (name mvn-register-1) (page "A7.7.86") (encoding "0100001111 Rm:3 Rd:3") (syntax "MVNS Rd,Rm") (cycles 1)
    (effect (narrow-logic Rd (not (r Rm)))))

  ;; ---- §A5.2.3 any register, and branches to a register ----------------------------------------------------------------------------
  (instruction (name add-register-2) (page "A7.7.4") (encoding "01000100 DN:1 Rm:4 Rdn:3") (syntax "ADD Rdn,Rm")
    (cycles-by (if (eq (concat DN Rdn) 15) (add 1 (refill)) 1))
    (see add-sp-register-1) (see add-sp-register-2)
    (unpredictable (and (eq (concat DN Rdn) 15) (or (eq Rm 15) (mid-it))))
    (effect (let d (concat DN Rdn) result (add (r d) (r Rm))
      (if (eq d 15) (branch result) (set d result)))))
  (instruction (name add-sp-register-1) (page "A7.7.6") (encoding "01000100 DM:1 1101 Rdm:3") (syntax "ADD Rdm,SP,Rdm")
    (cycles-by (if (eq (concat DM Rdm) 15) (add 1 (refill)) 1))
    (unpredictable (and (eq (concat DM Rdm) 15) (mid-it)))
    (effect (let d (concat DM Rdm) result (add (r 13) (r d))
      (if (eq d 15) (branch result) (set d result)))))
  (instruction (name add-sp-register-2) (page "A7.7.6") (encoding "010001001 Rm:4 101") (syntax "ADD SP,Rm") (cycles 1)
    (see add-sp-register-1)
    (effect (set 13 (add (r 13) (r Rm)))))
  (instruction (name cmp-register-2) (page "A7.7.28") (encoding "01000101 N:1 Rm:4 Rn:3") (syntax "CMP Rn,Rm") (cycles 1)
    (unpredictable (or (and (ltu (concat N Rn) 8) (ltu Rm 8)) (eq (concat N Rn) 15) (eq Rm 15)))
    (effect (sum-flags (r (concat N Rn)) (not (r Rm)) 1)))
  (instruction (name mov-register-1) (page "A7.7.77") (encoding "01000110 D:1 Rm:4 Rd:3") (syntax "MOV Rd,Rm")
    (cycles-by (if (eq (concat D Rd) 15) (add 1 (refill)) 1))
    (unpredictable (and (eq (concat D Rd) 15) (mid-it)))
    (effect (let d (concat D Rd) result (r Rm)
      (if (eq d 15) (branch result) (set d result)))))
  (instruction (name bx) (page "A7.7.20") (encoding "010001110 Rm:4 (0)(0)(0)") (syntax "BX Rm") (cycles-by (add 1 (refill)))
    (unpredictable (mid-it))
    (effect (branch-exchange (r Rm))))
  (instruction (name blx-register) (page "A7.7.19") (encoding "010001111 Rm:4 (0)(0)(0)") (syntax "BLX Rm") (cycles-by (add 1 (refill)))
    (unpredictable (or (eq Rm 15) (mid-it)))
    (effect (let target (r Rm) (set 14 (or (sub pc 2) 1)) (branch-link-exchange target))))

  ;; ---- 16-bit loads and stores (§A5.2.4) and addresses -------------------------------------------------------------------------------
  (instruction (name ldr-literal-1) (page "A7.7.44") (encoding "01001 Rt:3 imm8:8") (syntax "LDR Rt,[PC,#imm8*4]") (cycles 2)
    (effect (set Rt (load 4 (add (and pc 0xFFFFFFFC) (mul imm8 4))))))
  (instruction (name str-register-1) (page "A7.7.162") (encoding "0101000 Rm:3 Rn:3 Rt:3") (syntax "STR Rt,[Rn,Rm]") (cycles 2)
    (effect (store 4 (add (r Rn) (r Rm)) (r Rt))))
  (instruction (name strh-register-1) (page "A7.7.171") (encoding "0101001 Rm:3 Rn:3 Rt:3") (syntax "STRH Rt,[Rn,Rm]") (cycles 2)
    (effect (store 2 (add (r Rn) (r Rm)) (bits 15 0 (r Rt)))))
  (instruction (name strb-register-1) (page "A7.7.164") (encoding "0101010 Rm:3 Rn:3 Rt:3") (syntax "STRB Rt,[Rn,Rm]") (cycles 2)
    (effect (store 1 (add (r Rn) (r Rm)) (bits 7 0 (r Rt)))))
  (instruction (name ldrsb-register-1) (page "A7.7.61") (encoding "0101011 Rm:3 Rn:3 Rt:3") (syntax "LDRSB Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (sext 8 (load 1 (add (r Rn) (r Rm)))))))
  (instruction (name ldr-register-1) (page "A7.7.45") (encoding "0101100 Rm:3 Rn:3 Rt:3") (syntax "LDR Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (load 4 (add (r Rn) (r Rm))))))
  (instruction (name ldrh-register-1) (page "A7.7.57") (encoding "0101101 Rm:3 Rn:3 Rt:3") (syntax "LDRH Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (load 2 (add (r Rn) (r Rm))))))
  (instruction (name ldrb-register-1) (page "A7.7.48") (encoding "0101110 Rm:3 Rn:3 Rt:3") (syntax "LDRB Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (load 1 (add (r Rn) (r Rm))))))
  (instruction (name ldrsh-register-1) (page "A7.7.65") (encoding "0101111 Rm:3 Rn:3 Rt:3") (syntax "LDRSH Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (sext 16 (load 2 (add (r Rn) (r Rm)))))))
  (instruction (name str-immediate-1) (page "A7.7.161") (encoding "01100 imm5:5 Rn:3 Rt:3") (syntax "STR Rt,[Rn,#imm5*4]") (cycles 2)
    (effect (store 4 (add (r Rn) (mul imm5 4)) (r Rt))))
  (instruction (name ldr-immediate-1) (page "A7.7.43") (encoding "01101 imm5:5 Rn:3 Rt:3") (syntax "LDR Rt,[Rn,#imm5*4]") (cycles 2)
    (effect (set Rt (load 4 (add (r Rn) (mul imm5 4))))))
  (instruction (name strb-immediate-1) (page "A7.7.163") (encoding "01110 imm5:5 Rn:3 Rt:3") (syntax "STRB Rt,[Rn,#imm5]") (cycles 2)
    (effect (store 1 (add (r Rn) imm5) (bits 7 0 (r Rt)))))
  (instruction (name ldrb-immediate-1) (page "A7.7.46") (encoding "01111 imm5:5 Rn:3 Rt:3") (syntax "LDRB Rt,[Rn,#imm5]") (cycles 2)
    (effect (set Rt (load 1 (add (r Rn) imm5)))))
  (instruction (name strh-immediate-1) (page "A7.7.170") (encoding "10000 imm5:5 Rn:3 Rt:3") (syntax "STRH Rt,[Rn,#imm5*2]") (cycles 2)
    (effect (store 2 (add (r Rn) (mul imm5 2)) (bits 15 0 (r Rt)))))
  (instruction (name ldrh-immediate-1) (page "A7.7.55") (encoding "10001 imm5:5 Rn:3 Rt:3") (syntax "LDRH Rt,[Rn,#imm5*2]") (cycles 2)
    (effect (set Rt (load 2 (add (r Rn) (mul imm5 2))))))
  (instruction (name str-immediate-2) (page "A7.7.161") (encoding "10010 Rt:3 imm8:8") (syntax "STR Rt,[SP,#imm8*4]") (cycles 2)
    (effect (store 4 (add (r 13) (mul imm8 4)) (r Rt))))
  (instruction (name ldr-immediate-2) (page "A7.7.43") (encoding "10011 Rt:3 imm8:8") (syntax "LDR Rt,[SP,#imm8*4]") (cycles 2)
    (effect (set Rt (load 4 (add (r 13) (mul imm8 4))))))
  (instruction (name adr-1) (page "A7.7.7") (encoding "10100 Rd:3 imm8:8") (syntax "ADR Rd,PC+imm8*4") (cycles 1)
    (effect (set Rd (add (and pc 0xFFFFFFFC) (mul imm8 4)))))
  (instruction (name add-sp-immediate-1) (page "A7.7.5") (encoding "10101 Rd:3 imm8:8") (syntax "ADD Rd,SP,#imm8*4") (cycles 1)
    (effect (set Rd (add (r 13) (mul imm8 4)))))

  ;; ---- §A5.2.5 the miscellaneous 16-bit instructions --------------------------------------------------------------------------------
  (instruction (name add-sp-immediate-2) (page "A7.7.5") (encoding "101100000 imm7:7") (syntax "ADD SP,SP,#imm7*4") (cycles 1)
    (effect (set 13 (add (r 13) (mul imm7 4)))))
  (instruction (name sub-sp-immediate-1) (page "A7.7.176") (encoding "101100001 imm7:7") (syntax "SUB SP,SP,#imm7*4") (cycles 1)
    (effect (set 13 (sub (r 13) (mul imm7 4)))))
  (instruction (name cbz) (page "A7.7.21") (encoding "1011 op:1 0 i:1 1 imm5:5 Rn:3") (syntax "CBZ/CBNZ Rn,label")
    (cycles-by (if (eq (ltu 0 (r Rn)) op) (add 1 (refill)) 1))
    (unpredictable (inside-it))
    (effect (when (eq (ltu 0 (r Rn)) op) (branch (add pc (mul (concat i imm5) 2))))))
  (instruction (name sxth-1) (page "A7.7.184") (encoding "1011001000 Rm:3 Rd:3") (syntax "SXTH Rd,Rm") (cycles 1)
    (effect (set Rd (sext 16 (bits 15 0 (r Rm))))))
  (instruction (name sxtb-1) (page "A7.7.182") (encoding "1011001001 Rm:3 Rd:3") (syntax "SXTB Rd,Rm") (cycles 1)
    (effect (set Rd (sext 8 (bits 7 0 (r Rm))))))
  (instruction (name uxth-1) (page "A7.7.223") (encoding "1011001010 Rm:3 Rd:3") (syntax "UXTH Rd,Rm") (cycles 1)
    (effect (set Rd (bits 15 0 (r Rm)))))
  (instruction (name uxtb-1) (page "A7.7.221") (encoding "1011001011 Rm:3 Rd:3") (syntax "UXTB Rd,Rm") (cycles 1)
    (effect (set Rd (bits 7 0 (r Rm)))))
  (instruction (name push-1) (page "A7.7.101") (encoding "1011010 M:1 list:8") (syntax "PUSH {list,LR}") (cycles-by (add 1 (count list) M))
    (unpredictable (eq (concat M list) 0))
    (effect (let all (or (mul M 0x4000) list) low (sub (r 13) (mul 4 (count all)))
      (store-list all low)
      (set 13 low))))
  (instruction (name cps) (page "B5.2.1") (encoding "10110110011 im:1 (0)(0) I:1 F:1") (syntax "CPSIE/CPSID if") (cycles 2)
    (unpredictable (or (eq (concat I F) 0) (inside-it)))
    (effect (mask-interrupts im I F)))
  (instruction (name rev-1) (page "A7.7.113") (encoding "1011101000 Rm:3 Rd:3") (syntax "REV Rd,Rm") (cycles 1)
    (effect (set Rd (reverse-bytes (r Rm)))))
  (instruction (name rev16-1) (page "A7.7.114") (encoding "1011101001 Rm:3 Rd:3") (syntax "REV16 Rd,Rm") (cycles 1)
    (effect (set Rd (ror (reverse-bytes (r Rm)) 16))))
  (instruction (name revsh-1) (page "A7.7.115") (encoding "1011101011 Rm:3 Rd:3") (syntax "REVSH Rd,Rm") (cycles 1)
    (effect (set Rd (sext 16 (bits 31 16 (reverse-bytes (r Rm)))))))
  (instruction (name pop-1) (page "A7.7.99") (encoding "1011110 P:1 list:8") (syntax "POP {list,PC}")
    (cycles-by (add 1 (count list) (if P (add 1 (refill)) 0)))
    (unpredictable (or (eq (concat P list) 0) (and P (mid-it))))
    (effect (let low (r 13) values (load-list list low) top (add low (mul 4 (count list))) target (if P (load-aligned 4 top) 0)
      (set-list list values)
      (set 13 (add top (mul 4 P)))
      (when P (branch-exchange target)))))
  (instruction (name bkpt) (page "A7.7.17") (encoding "10111110 imm8:8") (syntax "BKPT #imm8") (cycles 1)
    (effect (breakpoint imm8)))
  (instruction (name it) (page "A7.7.38") (encoding "10111111 firstcond:4 mask:4") (syntax "IT firstcond,mask") (cycles 1)
    (see nop-1) (see yield-1) (see wfe-1) (see wfi-1) (see sev-1) (see hint-1)
    (unpredictable (or (eq firstcond 15) (and (eq firstcond 14) (ltu 1 (count mask))) (inside-it)))
    (effect (start-it (concat firstcond mask))))
  (instruction (name nop-1) (page "A7.7.88") (encoding "1011111100000000") (syntax "NOP") (cycles 1) (effect (nothing)))
  (instruction (name yield-1) (page "A7.7.263") (encoding "1011111100010000") (syntax "YIELD") (cycles 1) (effect (nothing)))
  (instruction (name wfe-1) (page "A7.7.261") (encoding "1011111100100000") (syntax "WFE") (cycles 1) (effect (wait-for-event)))
  (instruction (name wfi-1) (page "A7.7.262") (encoding "1011111100110000") (syntax "WFI") (cycles 1) (effect (wait-for-interrupt)))
  (instruction (name sev-1) (page "A7.7.129") (encoding "1011111101000000") (syntax "SEV") (cycles 1) (effect (send-event)))
  ;; "Other encodings in this space are unallocated hints. They execute as NOPs" (§A5.2.5).
  (instruction (name hint-1) (page "A5.2.5") (encoding "10111111 op:4 0000") (syntax "HINT #op") (cycles 1) (ignored op)
    (see nop-1) (see yield-1) (see wfe-1) (see wfi-1) (see sev-1) (effect (nothing)))

  ;; ---- several registers at once, branches, calls: 16 bits ---------------------------------------------------------------------------
  (instruction (name stm-1) (page "A7.7.159") (encoding "11000 Rn:3 list:8") (syntax "STM Rn!,{list}") (cycles-by (add 1 (count list)))
    (unpredictable (eq list 0))
    (effect (let low (r Rn) (store-list list low) (set Rn (add low (mul 4 (count list)))))))
  (instruction (name ldm-1) (page "A7.7.41") (encoding "11001 Rn:3 list:8") (syntax "LDM Rn!,{list}") (cycles-by (add 1 (count list)))
    (unpredictable (eq list 0))
    (effect (let low (r Rn) values (load-list list low)
      (set-list list values)
      (when (eq (bits 0 0 (lsr list Rn)) 0) (set Rn (add low (mul 4 (count list))))))))
  (instruction (name b-1) (page "A7.7.12") (encoding "1101 cond:4 imm8:8") (syntax "Bcond label") (cycles-by (if (condition cond) (add 1 (refill)) 1))
    (see udf-1) (see svc)
    (unpredictable (inside-it))
    (effect (when (condition cond) (branch (add pc (sext 9 (mul imm8 2)))))))
  (instruction (name udf-1) (page "A7.7.194") (encoding "11011110 imm8:8") (syntax "UDF #imm8") (cycles 1) (ignored imm8) (effect (undefined)))
  (instruction (name svc) (page "A7.7.178") (encoding "11011111 imm8:8") (syntax "SVC #imm8") (cycles 1) (ignored imm8) (effect (supervisor-call)))
  (instruction (name b-2) (page "A7.7.12") (encoding "11100 imm11:11") (syntax "B label") (cycles-by (add 1 (refill)))
    (unpredictable (mid-it))
    (effect (branch (add pc (sext 12 (mul imm11 2)))))))
