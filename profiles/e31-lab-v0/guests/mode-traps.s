# What a trap does with the interrupt bits: MIE goes to MPIE and is cleared, and MRET brings it back. No interrupt is selected in mie, so none comes.
auipc x1, 0
addi x1, x1, 64
csrrw x0, mtvec, x1
jal x0, start
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
handler:                    # 64 bytes in: mtvec needs that alignment
csrrs x27, mstatus, x0
csrrs x28, mcause, x0
csrrs x30, mepc, x0
addi x30, x30, 4
csrrw x0, mepc, x30
mret
start:
addi x5, x0, -1
csrrw x0, pmpaddr0, x5
addi x5, x0, 0x1f
csrrw x0, pmpcfg0, x5      # one region over everything, all rights
# off, then on; after each return, what is left
ecall
csrrs x6, mstatus, x0
lui x5, 0x2
addi x5, x5, -2040
csrrw x0, mstatus, x5         # MIE; MPP is machine mode
ecall
csrrs x6, mstatus, x0
ecall                         # MPIE is set from here on
csrrci x6, mstatus, 8
ecall
csrrs x6, mstatus, x0
# with a table of handlers: a call goes to its beginning all the same, whatever its cause
csrrsi x6, mtvec, 1
ecall
ebreak
csrrs x6, mtvec, x0
# into user mode with the interrupts on, and a call from there
addi x5, x0, 0x80
csrrw x0, mstatus, x5
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
ecall
addi x7, x0, 1
done:
jal x0, done
