# Protected regions that give all rights or none: how far each reaches, which one counts, and what a lock does. These two sets of
# rights read the same in this chip's order of the bits and in the standard one.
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
addi x5, x0, -1
csrrw x0, pmpaddr7, x5
lui x5, 0x1f000
csrrw x0, pmpcfg1, x5        # region 7: everything, all rights
auipc x2, 1
srli x2, x2, 12
slli x2, x2, 12
srli x3, x2, 2
csrrw x0, pmpaddr0, x3       # 32 bytes
addi x4, x3, 23
csrrw x0, pmpaddr1, x4       # 64 bytes from x2 + 64 on
addi x4, x3, 31
csrrw x0, pmpaddr2, x4       # 256 bytes
lui x8, 0x182
addi x8, x8, -232
csrrw x0, pmpcfg0, x8        # region 0: nothing; region 1: all; region 2: nothing
csrrs x9, pmpcfg0, x0
lui x5, 2
addi x5, x5, -2048
csrrc x0, mstatus, x5        # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
lw x10, x2, -4
lw x10, x2, 0
lw x10, x2, 28
lw x10, x2, 32
lw x10, x2, 60
lw x10, x2, 64
lw x10, x2, 96
lw x10, x2, 124
lw x10, x2, 128
lw x10, x2, 252
lw x10, x2, 256
sw x3, 0, x2
sw x3, 64, x2
sb x3, 127, x2
sb x3, 128, x2
amoadd.w x11, x3, (x2)
auipc x26, 0
addi x26, x26, 12
jalr x0, x2, 0               # and no instruction is fetched from there
lw x10, x2, 0                # machine mode is not bound
lui x8, 0x18a
addi x8, x8, -104
csrrw x0, pmpcfg0, x8        # regions 0 and 1 are locked now
lw x10, x2, 0
sw x3, 4, x2
lw x10, x2, 64
lw x10, x2, 32
csrrw x0, pmpcfg0, x0
csrrw x0, pmpaddr0, x0
csrrs x12, pmpcfg0, x0
lw x10, x2, 28
done:
jal x0, done
