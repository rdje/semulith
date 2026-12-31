# Protected regions in user mode: 32 bytes or a power of two above, the rights R, W and X of this chip's order, and the lowest
# number decides. x2 is a page of data; region 7 opens everything.
auipc x1, 0
addi x1, x1, 16
csrrw x0, mtvec, x1
jal x0, start
handler:                    # reads the cause and goes on four bytes later; after a call from user mode it stays in machine mode
csrrs x28, mcause, x0
csrrs x30, mepc, x0
addi x30, x30, 4
addi x27, x0, 8
beq x28, x27, stay
csrrw x0, mepc, x30
mret
stay:
jalr x0, x30, 0
start:
addi x5, x0, -1
csrrw x0, pmpaddr7, x5
lui x5, 0x1f000
csrrw x0, pmpcfg1, x5        # region 7: everything, all rights
auipc x2, 1
srli x2, x2, 12
slli x2, x2, 12
srli x3, x2, 2
csrrw x0, pmpaddr0, x3       # 32 bytes at x2, whatever the lowest two bits are
addi x4, x3, 15
csrrw x0, pmpaddr1, x4       # 128 bytes at x2
csrrs x6, pmpaddr0, x0       # its region is off: three zeros
csrrs x7, pmpaddr1, x0
lui x8, 0x2
addi x8, x8, -1508
csrrw x0, pmpcfg0, x8        # region 0: R; region 1: W
csrrs x6, pmpaddr0, x0       # on: two ones
csrrs x7, pmpaddr1, x0
csrrs x9, pmpcfg0, x0
lui x5, 2
addi x5, x5, -2048
csrrc x0, mstatus, x5        # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
lw x10, x2, 28
sw x10, 28, x2
lw x10, x2, 32
sw x2, 32, x2
sw x2, 124, x2
lw x10, x2, 128
sw x2, 128, x2
amoadd.w x11, x2, (x2)
lbu x10, x2, 31
sb x10, 31, x2
ecall
lui x8, 0x2
addi x8, x8, -1767
csrrw x0, pmpcfg0, x8        # X alone: neither read nor written
lui x5, 2
addi x5, x5, -2048
csrrc x0, mstatus, x5        # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
lw x10, x2, 0
sw x10, 0, x2
ecall
lui x8, 0x1
addi x8, x8, 1810
csrrw x0, pmpcfg0, x8        # four bytes, and the top of a range: this chip has neither, and both regions are off
csrrs x9, pmpcfg0, x0
lui x5, 2
addi x5, x5, -2048
csrrc x0, mstatus, x5        # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
lw x10, x2, 0
sw x10, 0, x2
ecall
lw x10, x2, 32               # machine mode is not bound
done:
jal x0, done
