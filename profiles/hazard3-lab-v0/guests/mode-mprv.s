# mstatus.MPRV: machine mode loads and stores with the rights of MPP, fetches with its own, and a return to user mode ends it.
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
csrrw x0, pmpcfg0, x0
auipc x2, 1                  # a page that no region opens to user mode
lui x6, 0x20                 # MPRV
sw x6, 0, x2
lui x7, 2
addi x7, x7, -2048           # MPP
csrrs x0, mstatus, x7
csrrs x0, mstatus, x6
lw x8, x2, 0                 # MPP is machine mode: allowed
csrrc x0, mstatus, x7
lw x9, x2, 0                 # the trap leaves machine mode in MPP
csrrs x10, mstatus, x0
csrrc x0, mstatus, x7
sw x6, 4, x2
csrrc x0, mstatus, x7
amoadd.w x11, x6, (x2)
csrrc x0, mstatus, x7
auipc x26, 0
addi x26, x26, 16
csrrw x0, mepc, x26
mret                         # to user mode, which may not fetch: MPRV is cleared then
csrrs x12, mstatus, x0
done:
jal x0, done
