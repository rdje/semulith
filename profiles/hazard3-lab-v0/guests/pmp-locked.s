# A region with a lock binds machine mode as well, and neither its address nor its configuration can be changed.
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
auipc x2, 1
srli x2, x2, 12
slli x2, x2, 12
srli x3, x2, 2
sw x3, 0, x2
csrrw x0, pmpaddr1, x3
lui x8, 0xa
addi x8, x8, -1024
csrrw x0, pmpcfg0, x8        # region 1: locked, R
lw x9, x2, 0
sw x9, 0, x2
sw x9, 32, x2
csrrw x10, pmpcfg0, x0
csrrs x11, pmpcfg0, x0
csrrw x12, pmpaddr1, x0
csrrs x13, pmpaddr1, x0
addi x14, x3, 8
csrrw x0, pmpaddr0, x14      # the one below it is free: no range of this chip starts at the address before
csrrs x15, pmpaddr0, x0
csrrw x0, pmpaddr2, x14
lui x8, 0x9a9a0
csrrw x0, pmpcfg0, x8        # region 2: locked, W
csrrs x16, pmpcfg0, x0
lw x17, x2, 32
sw x2, 32, x2
done:
jal x0, done
