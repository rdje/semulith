# The cycle counter written: a write takes the place of the instruction's own tick, and the carry goes into the upper half, 0xb80.
addi x7, x0, -2
csrrw x0, 0xb80, x0
csrrw x0, mcycle, x7
csrrs x8, mcycle, x0
csrrs x9, 0xb80, x0
csrrs x8, mcycle, x0
csrrs x9, 0xb80, x0
csrrs x10, 0xc80, x0
csrrs x10, cycle, x0
# all bits of the upper half are there
lui x6, 0x92345
csrrw x0, 0xb80, x6
csrrs x9, 0xb80, x0
csrrs x10, 0xc80, x0
done:
jal x0, done
