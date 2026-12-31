# Lists of registers in user mode at the edge of a protected region, with the counters running: what was done before the refused
# access stays, and the refused instruction is not counted.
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
addi x4, x3, 47
csrrw x0, pmpaddr0, x4       # 128 bytes from x2 + 128 on: all rights
addi x4, x3, 511
csrrw x0, pmpaddr1, x4       # the page: none
lui x8, 0x2
addi x8, x8, -2017
csrrw x0, pmpcfg0, x8
csrrwi x0, mcountinhibit, 0
csrrwi x0, mcounteren, 5
addi x3, x2, 0
lui x5, 2
addi x5, x5, -2048
csrrc x0, mstatus, x5        # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
addi x8, x0, 0x81
addi x9, x0, 0x91
addi x18, x0, 0x121
addi x2, x3, 136
csrrs x10, instret, x0
cm.push 7, 0                 # x18 and x9 have a place, x8 has none
c.nop
csrrs x11, instret, x0
lw x12, x3, 132
lw x13, x3, 128
addi x9, x0, 0
addi x18, x0, 0
addi x2, x3, 120
cm.pop 7, 0                  # and the same on the way back
c.nop
csrrs x14, instret, x0
addi x15, x18, 0
addi x16, x9, 0
addi x2, x3, 248
cm.pop 7, 0                  # the first access is behind the region
c.nop
addi x2, x3, 256
auipc x1, 0
addi x1, x1, 12
cm.push 7, 3
cm.popretz 7, 3              # all of it inside: it comes back to the next line
csrrs x17, cycle, x0
ecall
csrrs x19, minstret, x0
done:
jal x0, done
