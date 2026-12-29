# The event counters have 40 bits in two registers, 0xb83 is the upper one of the first; the others read zero.
addi x12, x0, -1
csrrw x0, 0xb83, x12
csrrs x13, 0xb83, x0
csrrw x0, mhpmcounter3, x12
csrrs x13, 0xb03, x0
csrrs x13, 0xc83, x0
csrrs x13, hpmcounter4, x0
csrrw x14, 0xb05, x12
csrrs x14, 0xb05, x0
csrrw x14, 0xb9f, x12
csrrs x14, 0xb9f, x0
csrrw x14, mhpmevent3, x12
csrrs x14, mhpmevent3, x0
csrrw x14, mhpmevent4, x12
csrrw x14, 0x33f, x12
csrrs x14, 0x33f, x0
done:
jal x0, done
