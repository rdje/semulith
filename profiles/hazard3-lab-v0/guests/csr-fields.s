# What the registers keep of ones and of zeros where the standard leaves this hart no choice, or its choice is the usual one.
addi x5, x0, -1
csrrw x0, mstatus, x5
csrrs x6, mstatus, x0
csrrw x7, mstatus, x0
csrrs x8, mstatus, x0
csrrw x0, mie, x5
csrrs x6, mie, x0
csrrw x7, mie, x0
csrrs x8, mie, x0
csrrw x0, mcounteren, x5
csrrs x6, mcounteren, x0
csrrw x7, mcounteren, x0
csrrs x8, mcounteren, x0
csrrw x0, mcountinhibit, x5
csrrs x6, mcountinhibit, x0
csrrw x7, mcountinhibit, x0
csrrs x8, mcountinhibit, x0
csrrw x0, mscratch, x5
csrrs x6, mscratch, x0
csrrw x7, mscratch, x0
csrrs x8, mscratch, x0
csrrw x0, mepc, x5
csrrs x6, mepc, x0
csrrw x7, mepc, x0
csrrs x8, mepc, x0
csrrw x0, 0x310, x5
csrrs x6, 0x310, x0
csrrw x7, 0x310, x0
csrrs x8, 0x310, x0
addi x5, x0, -3              # every bit that mtvec has
csrrw x0, mtvec, x5
csrrs x6, mtvec, x0
csrrw x7, mtvec, x0
csrrs x8, mtvec, x0
done:
jal x0, done
