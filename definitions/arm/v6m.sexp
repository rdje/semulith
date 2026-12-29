;; v6m.sexp: every instruction of the Armv6-M architecture, one row per encoding (`MCU-RP2040.1`).
;;
;; HAND-WRITTEN from the Armv6-M Architecture Reference Manual, DDI 0419E, and for the cycles from the Cortex-M0+ Technical
;; Reference Manual, DDI 0484C, table 3-1. `source` and `cycles-source` name the two in `materials/catalog.sexp`.
;; `scripts/gen_thumb.py` reads this file, checks it and writes the engine's decoder and one function per row.
;; `schema/instructions.sexp` declares the forms.
;;
;; THE ENCODING is the manual's diagram, from bit 15 down. `Rm:3` is a field of three bits. `(0)` and `(1)` are the manual's own
;; "should be" bits: an instruction with the other value is UNPREDICTABLE (§A5.1.2). `/` separates the two halfwords of a 32-bit
;; instruction. Where the manual says SEE, the narrower row wins, and the wider row names it: `(see mov-register-2)`.
;;
;; THE EFFECT happens in the order in which it is written, as in the manual's pseudocode: a `(r N)` after a `(set N ...)` reads the
;; new value. All values are 32 bits wide and unsigned. A name is a field of the encoding, or bound by `let`. `pc` is the address
;; of the instruction plus 4, which is what R15 reads as (§A5.1.2). A memory access can fail, and an instruction that fails must
;; be repeatable (§B1.5.9, §B1.5.10): the generator refuses a row that changes a register before its last access.
;;
;; UNPREDICTABLE: the condition under which the manual gives no meaning. The laboratory's processor treats such an instruction
;; as UNDEFINED, which the manual allows, and reports it (decision `v6m-unpredictable-is-undefined`).
;;
;; CYCLES are those of table 3-1 with memory that never waits, and 2 for a load or store; a load or store of the single-cycle
;; I/O port takes 1, which the chip says, not this file. `cycles-by` is a time that depends on the instruction's fields or flags.
;;
;; `(ignored F)` names a field that has no effect, by the manual's own words: "for assembly/disassembly only and is ignored by
;; hardware", or because the processor does nothing at that point.

(instructions
  (id "arm/v6m")
  (source ARM-ARMV6M-DDI0419E)
  (cycles-source ARM-CORTEX-M0P-DDI0484C)

  ;; ---- rules that many rows share: the manual's own functions ------------------------------------------------------------
  ;; N and Z of a result.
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

  ;; ---- §A5.2.1 shift by a number, add, subtract, move, compare ----------------------------------------------------------
  (instruction (name lsl-immediate) (page "A6.7.35") (encoding "00000 imm5:5 Rm:3 Rd:3") (syntax "LSLS Rd,Rm,#imm5") (cycles 1)
    (see mov-register-2)
    (effect (let value (r Rm) result (lsl value imm5)
      (set-flag c (lsl-carry value imm5)) (set Rd result) (set-nz result))))
  (instruction (name mov-register-2) (page "A6.7.40") (encoding "0000000000 Rm:3 Rd:3") (syntax "MOVS Rd,Rm") (cycles 1)
    (effect (let result (r Rm) (set Rd result) (set-nz result))))
  (instruction (name lsr-immediate) (page "A6.7.37") (encoding "00001 imm5:5 Rm:3 Rd:3") (syntax "LSRS Rd,Rm,#imm5") (cycles 1)
    (effect (let value (r Rm) amount (if (eq imm5 0) 32 imm5) result (lsr value amount)
      (set-flag c (lsr-carry value amount)) (set Rd result) (set-nz result))))
  (instruction (name asr-immediate) (page "A6.7.8") (encoding "00010 imm5:5 Rm:3 Rd:3") (syntax "ASRS Rd,Rm,#imm5") (cycles 1)
    (effect (let value (r Rm) amount (if (eq imm5 0) 32 imm5) result (asr value amount)
      (set-flag c (asr-carry value amount)) (set Rd result) (set-nz result))))
  (instruction (name add-register-1) (page "A6.7.3") (encoding "0001100 Rm:3 Rn:3 Rd:3") (syntax "ADDS Rd,Rn,Rm") (cycles 1)
    (effect (let a (r Rn) b (r Rm) (set Rd (add a b)) (sum-flags a b 0))))
  (instruction (name sub-register) (page "A6.7.66") (encoding "0001101 Rm:3 Rn:3 Rd:3") (syntax "SUBS Rd,Rn,Rm") (cycles 1)
    (effect (let a (r Rn) b (not (r Rm)) (set Rd (add a b 1)) (sum-flags a b 1))))
  (instruction (name add-immediate-1) (page "A6.7.2") (encoding "0001110 imm3:3 Rn:3 Rd:3") (syntax "ADDS Rd,Rn,#imm3") (cycles 1)
    (effect (let a (r Rn) (set Rd (add a imm3)) (sum-flags a imm3 0))))
  (instruction (name sub-immediate-1) (page "A6.7.65") (encoding "0001111 imm3:3 Rn:3 Rd:3") (syntax "SUBS Rd,Rn,#imm3") (cycles 1)
    (effect (let a (r Rn) b (not imm3) (set Rd (add a b 1)) (sum-flags a b 1))))
  (instruction (name mov-immediate) (page "A6.7.39") (encoding "00100 Rd:3 imm8:8") (syntax "MOVS Rd,#imm8") (cycles 1)
    (effect (seq (set Rd imm8) (set-nz imm8))))
  (instruction (name cmp-immediate) (page "A6.7.17") (encoding "00101 Rn:3 imm8:8") (syntax "CMP Rn,#imm8") (cycles 1)
    (effect (sum-flags (r Rn) (not imm8) 1)))
  (instruction (name add-immediate-2) (page "A6.7.2") (encoding "00110 Rdn:3 imm8:8") (syntax "ADDS Rdn,#imm8") (cycles 1)
    (effect (let a (r Rdn) (set Rdn (add a imm8)) (sum-flags a imm8 0))))
  (instruction (name sub-immediate-2) (page "A6.7.65") (encoding "00111 Rdn:3 imm8:8") (syntax "SUBS Rdn,#imm8") (cycles 1)
    (effect (let a (r Rdn) b (not imm8) (set Rdn (add a b 1)) (sum-flags a b 1))))

  ;; ---- §A5.2.2 data processing ------------------------------------------------------------------------------------------
  (instruction (name and-register) (page "A6.7.7") (encoding "0100000000 Rm:3 Rdn:3") (syntax "ANDS Rdn,Rm") (cycles 1)
    (effect (let result (and (r Rdn) (r Rm)) (set Rdn result) (set-nz result))))
  (instruction (name eor-register) (page "A6.7.23") (encoding "0100000001 Rm:3 Rdn:3") (syntax "EORS Rdn,Rm") (cycles 1)
    (effect (let result (xor (r Rdn) (r Rm)) (set Rdn result) (set-nz result))))
  (instruction (name lsl-register) (page "A6.7.36") (encoding "0100000010 Rm:3 Rdn:3") (syntax "LSLS Rdn,Rm") (cycles 1)
    (effect (let value (r Rdn) amount (bits 7 0 (r Rm)) result (lsl value amount)
      (set-flag c (lsl-carry value amount)) (set Rdn result) (set-nz result))))
  (instruction (name lsr-register) (page "A6.7.38") (encoding "0100000011 Rm:3 Rdn:3") (syntax "LSRS Rdn,Rm") (cycles 1)
    (effect (let value (r Rdn) amount (bits 7 0 (r Rm)) result (lsr value amount)
      (set-flag c (lsr-carry value amount)) (set Rdn result) (set-nz result))))
  (instruction (name asr-register) (page "A6.7.9") (encoding "0100000100 Rm:3 Rdn:3") (syntax "ASRS Rdn,Rm") (cycles 1)
    (effect (let value (r Rdn) amount (bits 7 0 (r Rm)) result (asr value amount)
      (set-flag c (asr-carry value amount)) (set Rdn result) (set-nz result))))
  (instruction (name adc-register) (page "A6.7.1") (encoding "0100000101 Rm:3 Rdn:3") (syntax "ADCS Rdn,Rm") (cycles 1)
    (effect (let a (r Rdn) b (r Rm) in (flag c) (set Rdn (add a b in)) (sum-flags a b in))))
  (instruction (name sbc-register) (page "A6.7.56") (encoding "0100000110 Rm:3 Rdn:3") (syntax "SBCS Rdn,Rm") (cycles 1)
    (effect (let a (r Rdn) b (not (r Rm)) in (flag c) (set Rdn (add a b in)) (sum-flags a b in))))
  (instruction (name ror-register) (page "A6.7.54") (encoding "0100000111 Rm:3 Rdn:3") (syntax "RORS Rdn,Rm") (cycles 1)
    (effect (let value (r Rdn) amount (bits 7 0 (r Rm)) result (ror value amount)
      (set-flag c (ror-carry value amount)) (set Rdn result) (set-nz result))))
  (instruction (name tst-register) (page "A6.7.71") (encoding "0100001000 Rm:3 Rn:3") (syntax "TST Rn,Rm") (cycles 1)
    (effect (set-nz (and (r Rn) (r Rm)))))
  (instruction (name rsb-immediate) (page "A6.7.55") (encoding "0100001001 Rn:3 Rd:3") (syntax "RSBS Rd,Rn,#0") (cycles 1)
    (effect (let a (not (r Rn)) (set Rd (add a 0 1)) (sum-flags a 0 1))))
  (instruction (name cmp-register-1) (page "A6.7.18") (encoding "0100001010 Rm:3 Rn:3") (syntax "CMP Rn,Rm") (cycles 1)
    (effect (sum-flags (r Rn) (not (r Rm)) 1)))
  (instruction (name cmn-register) (page "A6.7.16") (encoding "0100001011 Rm:3 Rn:3") (syntax "CMN Rn,Rm") (cycles 1)
    (effect (sum-flags (r Rn) (r Rm) 0)))
  (instruction (name orr-register) (page "A6.7.48") (encoding "0100001100 Rm:3 Rdn:3") (syntax "ORRS Rdn,Rm") (cycles 1)
    (effect (let result (or (r Rdn) (r Rm)) (set Rdn result) (set-nz result))))
  (instruction (name mul) (page "A6.7.44") (encoding "0100001101 Rn:3 Rdm:3") (syntax "MULS Rdm,Rn,Rdm") (cycles-by (multiplier))
    (effect (let result (mul (r Rn) (r Rdm)) (set Rdm result) (set-nz result))))
  (instruction (name bic-register) (page "A6.7.11") (encoding "0100001110 Rm:3 Rdn:3") (syntax "BICS Rdn,Rm") (cycles 1)
    (effect (let result (and (r Rdn) (not (r Rm))) (set Rdn result) (set-nz result))))
  (instruction (name mvn-register) (page "A6.7.45") (encoding "0100001111 Rm:3 Rd:3") (syntax "MVNS Rd,Rm") (cycles 1)
    (effect (let result (not (r Rm)) (set Rd result) (set-nz result))))

  ;; ---- §A5.2.3 any register, and branches to a register ------------------------------------------------------------------
  (instruction (name add-register-2) (page "A6.7.3") (encoding "01000100 DN:1 Rm:4 Rdn:3") (syntax "ADD Rdn,Rm")
    (cycles-by (if (eq (concat DN Rdn) 15) 2 1))
    (see add-sp-register-1) (see add-sp-register-2)
    (unpredictable (and (eq (concat DN Rdn) 15) (eq Rm 15)))
    (effect (let d (concat DN Rdn) result (add (r d) (r Rm))
      (if (eq d 15) (branch result) (set d result)))))
  (instruction (name add-sp-register-1) (page "A6.7.5") (encoding "01000100 DM:1 1101 Rdm:3") (syntax "ADD Rdm,SP,Rdm")
    (cycles-by (if (eq (concat DM Rdm) 15) 2 1))
    (effect (let d (concat DM Rdm) result (add (r 13) (r d))
      (if (eq d 15) (branch result) (set d result)))))
  (instruction (name add-sp-register-2) (page "A6.7.5") (encoding "010001001 Rm:4 101") (syntax "ADD SP,Rm") (cycles 1)
    (see add-sp-register-1)
    (effect (set 13 (add (r 13) (r Rm)))))
  (instruction (name cmp-register-2) (page "A6.7.18") (encoding "01000101 N:1 Rm:4 Rn:3") (syntax "CMP Rn,Rm") (cycles 1)
    (unpredictable (or (and (ltu (concat N Rn) 8) (ltu Rm 8)) (eq (concat N Rn) 15) (eq Rm 15)))
    (effect (sum-flags (r (concat N Rn)) (not (r Rm)) 1)))
  (instruction (name mov-register-1) (page "A6.7.40") (encoding "01000110 D:1 Rm:4 Rd:3") (syntax "MOV Rd,Rm")
    (cycles-by (if (eq (concat D Rd) 15) 2 1))
    (effect (let d (concat D Rd) result (r Rm)
      (if (eq d 15) (branch result) (set d result)))))
  (instruction (name bx) (page "A6.7.15") (encoding "010001110 Rm:4 (0)(0)(0)") (syntax "BX Rm") (cycles 2)
    (unpredictable (eq Rm 15))
    (effect (branch-exchange (r Rm))))
  (instruction (name blx-register) (page "A6.7.14") (encoding "010001111 Rm:4 (0)(0)(0)") (syntax "BLX Rm") (cycles 2)
    (unpredictable (eq Rm 15))
    (effect (let target (r Rm) (set 14 (or (sub pc 2) 1)) (branch-link-exchange target))))

  ;; ---- loads from the program and §A5.2.4 loads and stores ---------------------------------------------------------------
  (instruction (name ldr-literal) (page "A6.7.27") (encoding "01001 Rt:3 imm8:8") (syntax "LDR Rt,[PC,#imm8*4]") (cycles 2)
    (effect (set Rt (load 4 (add (and pc 0xFFFFFFFC) (mul imm8 4))))))
  (instruction (name str-register) (page "A6.7.60") (encoding "0101000 Rm:3 Rn:3 Rt:3") (syntax "STR Rt,[Rn,Rm]") (cycles 2)
    (effect (store 4 (add (r Rn) (r Rm)) (r Rt))))
  (instruction (name strh-register) (page "A6.7.64") (encoding "0101001 Rm:3 Rn:3 Rt:3") (syntax "STRH Rt,[Rn,Rm]") (cycles 2)
    (effect (store 2 (add (r Rn) (r Rm)) (bits 15 0 (r Rt)))))
  (instruction (name strb-register) (page "A6.7.62") (encoding "0101010 Rm:3 Rn:3 Rt:3") (syntax "STRB Rt,[Rn,Rm]") (cycles 2)
    (effect (store 1 (add (r Rn) (r Rm)) (bits 7 0 (r Rt)))))
  (instruction (name ldrsb-register) (page "A6.7.33") (encoding "0101011 Rm:3 Rn:3 Rt:3") (syntax "LDRSB Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (sext 8 (load 1 (add (r Rn) (r Rm)))))))
  (instruction (name ldr-register) (page "A6.7.28") (encoding "0101100 Rm:3 Rn:3 Rt:3") (syntax "LDR Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (load 4 (add (r Rn) (r Rm))))))
  (instruction (name ldrh-register) (page "A6.7.32") (encoding "0101101 Rm:3 Rn:3 Rt:3") (syntax "LDRH Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (load 2 (add (r Rn) (r Rm))))))
  (instruction (name ldrb-register) (page "A6.7.30") (encoding "0101110 Rm:3 Rn:3 Rt:3") (syntax "LDRB Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (load 1 (add (r Rn) (r Rm))))))
  (instruction (name ldrsh-register) (page "A6.7.34") (encoding "0101111 Rm:3 Rn:3 Rt:3") (syntax "LDRSH Rt,[Rn,Rm]") (cycles 2)
    (effect (set Rt (sext 16 (load 2 (add (r Rn) (r Rm)))))))
  (instruction (name str-immediate-1) (page "A6.7.59") (encoding "01100 imm5:5 Rn:3 Rt:3") (syntax "STR Rt,[Rn,#imm5*4]") (cycles 2)
    (effect (store 4 (add (r Rn) (mul imm5 4)) (r Rt))))
  (instruction (name ldr-immediate-1) (page "A6.7.26") (encoding "01101 imm5:5 Rn:3 Rt:3") (syntax "LDR Rt,[Rn,#imm5*4]") (cycles 2)
    (effect (set Rt (load 4 (add (r Rn) (mul imm5 4))))))
  (instruction (name strb-immediate) (page "A6.7.61") (encoding "01110 imm5:5 Rn:3 Rt:3") (syntax "STRB Rt,[Rn,#imm5]") (cycles 2)
    (effect (store 1 (add (r Rn) imm5) (bits 7 0 (r Rt)))))
  (instruction (name ldrb-immediate) (page "A6.7.29") (encoding "01111 imm5:5 Rn:3 Rt:3") (syntax "LDRB Rt,[Rn,#imm5]") (cycles 2)
    (effect (set Rt (load 1 (add (r Rn) imm5)))))
  (instruction (name strh-immediate) (page "A6.7.63") (encoding "10000 imm5:5 Rn:3 Rt:3") (syntax "STRH Rt,[Rn,#imm5*2]") (cycles 2)
    (effect (store 2 (add (r Rn) (mul imm5 2)) (bits 15 0 (r Rt)))))
  (instruction (name ldrh-immediate) (page "A6.7.31") (encoding "10001 imm5:5 Rn:3 Rt:3") (syntax "LDRH Rt,[Rn,#imm5*2]") (cycles 2)
    (effect (set Rt (load 2 (add (r Rn) (mul imm5 2))))))
  (instruction (name str-immediate-2) (page "A6.7.59") (encoding "10010 Rt:3 imm8:8") (syntax "STR Rt,[SP,#imm8*4]") (cycles 2)
    (effect (store 4 (add (r 13) (mul imm8 4)) (r Rt))))
  (instruction (name ldr-immediate-2) (page "A6.7.26") (encoding "10011 Rt:3 imm8:8") (syntax "LDR Rt,[SP,#imm8*4]") (cycles 2)
    (effect (set Rt (load 4 (add (r 13) (mul imm8 4))))))

  ;; ---- addresses, and §A5.2.5 the miscellaneous ones ---------------------------------------------------------------------
  (instruction (name adr) (page "A6.7.6") (encoding "10100 Rd:3 imm8:8") (syntax "ADR Rd,PC+imm8*4") (cycles 1)
    (effect (set Rd (add (and pc 0xFFFFFFFC) (mul imm8 4)))))
  (instruction (name add-sp-immediate-1) (page "A6.7.4") (encoding "10101 Rd:3 imm8:8") (syntax "ADD Rd,SP,#imm8*4") (cycles 1)
    (effect (set Rd (add (r 13) (mul imm8 4)))))
  (instruction (name add-sp-immediate-2) (page "A6.7.4") (encoding "101100000 imm7:7") (syntax "ADD SP,SP,#imm7*4") (cycles 1)
    (effect (set 13 (add (r 13) (mul imm7 4)))))
  (instruction (name sub-sp-immediate) (page "A6.7.67") (encoding "101100001 imm7:7") (syntax "SUB SP,SP,#imm7*4") (cycles 1)
    (effect (set 13 (sub (r 13) (mul imm7 4)))))
  (instruction (name sxth) (page "A6.7.70") (encoding "1011001000 Rm:3 Rd:3") (syntax "SXTH Rd,Rm") (cycles 1)
    (effect (set Rd (sext 16 (bits 15 0 (r Rm))))))
  (instruction (name sxtb) (page "A6.7.69") (encoding "1011001001 Rm:3 Rd:3") (syntax "SXTB Rd,Rm") (cycles 1)
    (effect (set Rd (sext 8 (bits 7 0 (r Rm))))))
  (instruction (name uxth) (page "A6.7.74") (encoding "1011001010 Rm:3 Rd:3") (syntax "UXTH Rd,Rm") (cycles 1)
    (effect (set Rd (bits 15 0 (r Rm)))))
  (instruction (name uxtb) (page "A6.7.73") (encoding "1011001011 Rm:3 Rd:3") (syntax "UXTB Rd,Rm") (cycles 1)
    (effect (set Rd (bits 7 0 (r Rm)))))
  (instruction (name push) (page "A6.7.50") (encoding "1011010 M:1 list:8") (syntax "PUSH {list,LR}") (cycles-by (add 1 (count list) M))
    (unpredictable (eq (concat M list) 0))
    (effect (let low (sub (r 13) (mul 4 (add (count list) M)))
      (store-list list low)
      (when M (store 4 (add low (mul 4 (count list))) (r 14)))
      (set 13 low))))
  (instruction (name cps) (page "B4.2.1") (encoding "10110110011 im:1 (0)(0)(1)(0)") (syntax "CPSIE/CPSID i") (cycles 1)
    (effect (mask-interrupts im)))
  (instruction (name rev) (page "A6.7.51") (encoding "1011101000 Rm:3 Rd:3") (syntax "REV Rd,Rm") (cycles 1)
    (effect (let v (r Rm)
      (set Rd (or (mul (bits 7 0 v) 0x1000000) (mul (bits 15 8 v) 0x10000) (mul (bits 23 16 v) 0x100) (bits 31 24 v))))))
  (instruction (name rev16) (page "A6.7.52") (encoding "1011101001 Rm:3 Rd:3") (syntax "REV16 Rd,Rm") (cycles 1)
    (effect (let v (r Rm)
      (set Rd (or (mul (bits 23 16 v) 0x1000000) (mul (bits 31 24 v) 0x10000) (mul (bits 7 0 v) 0x100) (bits 15 8 v))))))
  (instruction (name revsh) (page "A6.7.53") (encoding "1011101011 Rm:3 Rd:3") (syntax "REVSH Rd,Rm") (cycles 1)
    (effect (let v (r Rm) (set Rd (or (mul (sext 8 (bits 7 0 v)) 0x100) (bits 15 8 v))))))
  (instruction (name pop) (page "A6.7.49") (encoding "1011110 P:1 list:8") (syntax "POP {list,PC}")
    (cycles-by (add 1 (count list) (mul P 3)))
    (unpredictable (eq (concat P list) 0))
    (effect (let low (r 13) values (load-list list low) top (add low (mul 4 (count list))) target (if P (load 4 top) 0)
      (set-list list values)
      (set 13 (add top (mul 4 P)))
      (when P (branch-exchange target)))))
  (instruction (name bkpt) (page "A6.7.12") (encoding "10111110 imm8:8") (syntax "BKPT #imm8") (cycles 1)
    (effect (breakpoint imm8)))

  ;; ---- hints -------------------------------------------------------------------------------------------------------------
  (instruction (name nop) (page "A6.7.47") (encoding "1011111100000000") (syntax "NOP") (cycles 1) (effect (nothing)))
  (instruction (name yield) (page "A6.7.77") (encoding "1011111100010000") (syntax "YIELD") (cycles 1) (effect (nothing)))
  (instruction (name wfe) (page "A6.7.75") (encoding "1011111100100000") (syntax "WFE") (cycles 2) (effect (wait-for-event)))
  (instruction (name wfi) (page "A6.7.76") (encoding "1011111100110000") (syntax "WFI") (cycles 2) (effect (wait-for-interrupt)))
  (instruction (name sev) (page "A6.7.57") (encoding "1011111101000000") (syntax "SEV") (cycles 1) (effect (send-event)))
  ;; "Other encodings in this space are unallocated hints. They execute as NOPs" (§A5.2.5).
  (instruction (name hint) (page "A5.2.5") (encoding "10111111 op:4 0000") (syntax "HINT #op") (cycles 1) (ignored op)
    (see nop) (see yield) (see wfe) (see wfi) (see sev) (effect (nothing)))

  ;; ---- several registers at once -----------------------------------------------------------------------------------------
  (instruction (name stm) (page "A6.7.58") (encoding "11000 Rn:3 list:8") (syntax "STM Rn!,{list}") (cycles-by (add 1 (count list)))
    (unpredictable (eq list 0))
    (effect (let low (r Rn) (store-list list low) (set Rn (add low (mul 4 (count list)))))))
  (instruction (name ldm) (page "A6.7.25") (encoding "11001 Rn:3 list:8") (syntax "LDM Rn!,{list}") (cycles-by (add 1 (count list)))
    (unpredictable (eq list 0))
    (effect (let low (r Rn) values (load-list list low)
      (set-list list values)
      (when (eq (bits 0 0 (lsr list Rn)) 0) (set Rn (add low (mul 4 (count list))))))))

  ;; ---- branches, calls, and the instruction that is never defined ----------------------------------------------------------
  (instruction (name b-1) (page "A6.7.10") (encoding "1101 cond:4 imm8:8") (syntax "Bcond label") (cycles-by (if (condition cond) 2 1))
    (see udf-1) (see svc)
    (effect (when (condition cond) (branch (add pc (sext 9 (mul imm8 2)))))))
  (instruction (name udf-1) (page "A6.7.72") (encoding "11011110 imm8:8") (syntax "UDF #imm8") (cycles 1) (ignored imm8) (effect (undefined)))
  (instruction (name svc) (page "A6.7.68") (encoding "11011111 imm8:8") (syntax "SVC #imm8") (cycles 1) (ignored imm8) (effect (supervisor-call)))
  (instruction (name b-2) (page "A6.7.10") (encoding "11100 imm11:11") (syntax "B label") (cycles 2)
    (effect (branch (add pc (sext 12 (mul imm11 2))))))
  (instruction (name bl) (page "A6.7.13") (encoding "11110 S:1 imm10:10 / 11 J1:1 1 J2:1 imm11:11") (syntax "BL label") (cycles 3)
    (effect (let offset (sext 25 (mul (concat S (eq J1 S) (eq J2 S) imm10 imm11) 2))
      (set 14 (or pc 1))
      (branch (add pc offset)))))

  ;; ---- 32 bits: special registers and barriers -----------------------------------------------------------------------------
  (instruction (name msr) (page "B4.2.3") (encoding "11110011100 (0) Rn:4 / 10 (0) 0 (1)(0)(0)(0) SYSm:8") (syntax "MSR SYSm,Rn") (cycles 3)
    (unpredictable (or (eq Rn 13) (eq Rn 15) (not-special SYSm)))
    (effect (set-special SYSm (r Rn))))
  (instruction (name mrs) (page "B4.2.2") (encoding "11110011111 (0) (1)(1)(1)(1) / 10 (0) 0 Rd:4 SYSm:8") (syntax "MRS Rd,SYSm") (cycles 3)
    (unpredictable (or (eq Rd 13) (eq Rd 15) (not-special SYSm)))
    (effect (set Rd (special SYSm))))
  ;; One step finishes before the next one begins, so that a barrier has nothing left to wait for.
  (instruction (name dsb) (page "A6.7.22") (encoding "111100111011 (1)(1)(1)(1) / 10 (0) 0 (1)(1)(1)(1) 0100 option:4") (syntax "DSB #option") (cycles 3) (ignored option) (effect (nothing)))
  (instruction (name dmb) (page "A6.7.21") (encoding "111100111011 (1)(1)(1)(1) / 10 (0) 0 (1)(1)(1)(1) 0101 option:4") (syntax "DMB #option") (cycles 3) (ignored option) (effect (nothing)))
  (instruction (name isb) (page "A6.7.24") (encoding "111100111011 (1)(1)(1)(1) / 10 (0) 0 (1)(1)(1)(1) 0110 option:4") (syntax "ISB #option") (cycles 3) (ignored option) (effect (nothing)))
  (instruction (name udf-2) (page "A6.7.72") (encoding "111101111111 imm4:4 / 1010 imm12:12") (syntax "UDF.W #imm16") (cycles 1) (ignored imm4) (ignored imm12) (effect (undefined))))
