# Locked regions: they bind machine mode, and nothing but a reset changes them.
# Traps go to the handler, which reads the cause and goes on four bytes after the instruction that trapped.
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
csrrs x28, mcause, x0
csrrs x29, mtval, x0
csrrs x30, mepc, x0
addi x30, x30, 4
csrrw x0, mepc, x30
mret
start:
lui x2, 0x80001
srli x6, x2, 2
csrrw x0, pmpaddr0, x6
addi x5, x0, 0x91
csrrw x0, pmpcfg0, x5         # region 0: four bytes, read only, locked
addi x9, x0, 5
lw x10, x2, 0
sw x9, 0, x2                  # a locked region binds machine mode
sw x9, 4, x2
# a locked region keeps its configuration and its address
csrrw x0, pmpcfg0, x0
csrrs x8, pmpcfg0, x0
csrrw x0, pmpaddr0, x0
csrrs x8, pmpaddr0, x0
# a locked range keeps the address below it as well
addi x7, x6, 4
csrrw x0, pmpaddr1, x7
addi x7, x6, 6
csrrw x0, pmpaddr2, x7
lui x5, 0x890
addi x5, x5, 0
csrrw x0, pmpcfg0, x5
csrrs x8, pmpcfg0, x0
csrrw x0, pmpaddr1, x0
csrrs x8, pmpaddr1, x0
csrrw x0, pmpaddr2, x0
csrrs x8, pmpaddr2, x0
sw x9, 16, x2
lw x10, x2, 20
sw x9, 24, x2
# the address registers of regions 8 to 15 read zero
addi x5, x0, -1
csrrw x0, 0x3b8, x5
csrrs x8, 0x3b8, x0
csrrw x0, 0x3a2, x5
csrrs x8, 0x3a2, x0
# a locked region in another form leaves the address below it open
addi x7, x6, 64
csrrw x0, pmpaddr4, x7
addi x5, x0, 0x99
csrrw x0, pmpcfg1, x5
csrrw x0, pmpaddr4, x0
csrrs x8, pmpaddr4, x0
csrrw x0, pmpaddr3, x7
csrrs x8, pmpaddr3, x0
done:
jal x0, done
