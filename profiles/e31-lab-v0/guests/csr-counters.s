# Counters of 64 and 40 bits in two registers. The assembler knows no names for the upper halves: 0xb80 is mcycleh, 0xb82 minstreth, 0xb83 mhpmcounter3h.
csrrs x5, mcycle, x0
csrrs x6, minstret, x0
add x0, x0, x0
csrrs x5, cycle, x0
csrrs x6, instret, x0
csrrs x6, 0xb80, x0
# a carry from the low half into the high one
addi x7, x0, -2
csrrw x0, minstret, x7
csrrs x11, minstret, x0
csrrs x11, 0xb82, x0
csrrs x11, 0xc82, x0
csrrs x11, instret, x0
csrrw x0, 0xb82, x7
csrrs x11, 0xc82, x0
csrrs x11, minstret, x0
done:
jal x0, done
