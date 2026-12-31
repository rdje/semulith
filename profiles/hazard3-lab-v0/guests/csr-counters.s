# The two counters stand still after reset. The instruction that starts one is not counted, and the one that stops it is.
csrrs x5, mcycle, x0
csrrs x6, minstret, x0
csrrwi x7, mcountinhibit, 4
csrrs x8, mcycle, x0
csrrs x9, minstret, x0
csrrs x10, cycle, x0
csrrwi x7, mcountinhibit, 1
csrrs x11, mcycle, x0
csrrs x12, minstret, x0
csrrs x13, instret, x0
csrrwi x7, mcountinhibit, 0
# a write takes the place of the count, and the carry goes to the upper half
addi x14, x0, -2
csrrw x0, mcycle, x14
csrrw x0, minstret, x14
addi x0, x0, 0
addi x0, x0, 0
csrrs x15, mcycle, x0
csrrs x16, minstret, x0
csrrs x17, 0xb80, x0
csrrs x18, 0xb82, x0
csrrs x19, 0xc80, x0
csrrs x20, 0xc82, x0
csrrw x21, 0xb80, x14
csrrw x22, 0xb82, x14
csrrwi x7, mcountinhibit, 5
csrrs x23, 0xb80, x0
csrrs x24, 0xb82, x0
csrrs x25, mcycle, x0
csrrs x26, minstret, x0
done:
jal x0, done
