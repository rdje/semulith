# The control and status registers: the six instructions, and what each register keeps.
# the six instructions on mscratch, each way of not writing and of not reading
addi x5, x0, 0x3c
csrrw x6, mscratch, x5
csrrs x6, mscratch, x5
csrrc x6, mscratch, x5
csrrwi x6, mscratch, 21
csrrsi x6, mscratch, 10
csrrci x6, mscratch, 5
csrrs x6, mscratch, x0
csrrw x5, mscratch, x5
csrrw x0, mscratch, x0
csrrs x6, mscratch, x0
# what each register keeps of all ones, and of zero
addi x7, x0, -1
csrrw x8, mie, x7
csrrw x9, mie, x0
csrrw x8, mepc, x7
csrrw x9, mepc, x0
csrrw x8, mtval, x7
csrrw x9, mtval, x0
csrrw x8, mcounteren, x7
csrrw x9, mcounteren, x0
lui x7, 0x80000
addi x7, x7, 11
csrrw x8, mcause, x7
csrrw x9, mcause, x0
addi x7, x0, -1
csrrw x0, mip, x7            # the lines of the interrupt controllers: a write changes nothing
# mstatus: the two interrupt bits and the mode to return to
lui x10, 0x2
addi x10, x10, -1912
lui x11, 0x2
addi x11, x11, -2040
csrrw x8, mstatus, x10
csrrc x8, mstatus, x11
csrrw x8, mstatus, x11
csrrw x8, mstatus, x0
csrrs x8, mstatus, x0
# the registers that say what the hart is
csrrs x8, misa, x0
csrrs x8, mvendorid, x0
csrrs x8, marchid, x0
csrrs x8, mimpid, x0
csrrs x8, mhartid, x0
auipc x1, 0
addi x1, x1, 0
done:
jal x0, done
