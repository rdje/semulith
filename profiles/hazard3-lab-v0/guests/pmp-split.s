# An instruction that lies in two regions cannot be fetched, though both allow it, unless a lower region holds it whole.
auipc x1, 0
addi x1, x1, 16
csrrw x0, mtvec, x1
jal x0, start
handler:                    # goes on at x26 in machine mode after a call or a refused fetch, and else four bytes later
csrrs x28, mcause, x0
csrrs x30, mepc, x0
addi x27, x0, 8
beq x28, x27, stay
addi x27, x0, 1
beq x28, x27, stay
addi x30, x30, 4
csrrw x0, mepc, x30
mret
stay:
jalr x0, x26, 0
start:
jal x0, over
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
over:
auipc x2, 0
addi x2, x2, 64
srli x2, x2, 5
slli x2, x2, 5               # a multiple of 32 among the words above the next label
addi x3, x0, 0x13            # addi x0, x0, 0 over the edge, then a call
sh x3, -2, x2
sh x0, 0, x2
addi x3, x0, 0x73
sh x3, 2, x2
sh x0, 4, x2
jal x0, on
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
.word 0
.word 0
.word 0
.word 0
on:
srli x4, x2, 2
csrrw x0, pmpaddr2, x4       # the 32 bytes from x2 on
addi x4, x4, -8
csrrw x0, pmpaddr1, x4       # the 32 bytes before it
lui x8, 0x1f2
addi x8, x8, -256
csrrw x0, pmpcfg0, x8
addi x9, x2, -2
lui x5, 2
addi x5, x5, -2048
csrrc x0, mstatus, x5
csrrw x0, mepc, x9
auipc x26, 0
addi x26, x26, 12
mret                         # refused
addi x10, x28, 0
srli x4, x4, 5
slli x4, x4, 5
addi x4, x4, 15
csrrw x0, pmpaddr0, x4       # 128 bytes around both
addi x8, x8, 0x1f
csrrw x0, pmpcfg0, x8
csrrc x0, mstatus, x5
csrrw x0, mepc, x9
auipc x26, 0
addi x26, x26, 12
mret                         # both run: the cause is the call's
addi x11, x28, 0
done:
jal x0, done
