# The arrays of the core's own interrupt controller (RP2350-DS §3.8.6.1.1 and .2): the operand of an instruction names the window
# that it reads and changes, for a set, a clear and an immediate as well. Only software makes a line pending here.
lui x5, 0xa5a50
addi x5, x5, 2
csrrw x6, 0xbe0, x5        # the data sheet's example: 0xa5a5 to the bits 47 to 32
csrrs x7, 0xbe0, x0        # nothing is written: window 0
csrrsi x8, 0xbe0, 2
lui x5, 0x00f00
addi x5, x5, 2
csrrc x9, 0xbe0, x5
csrrs x10, 0xbe0, x5
csrrci x11, 0xbe0, 2       # clears nothing in the window, and reads it
csrrwi x12, 0xbe0, 2       # writes zeros to it
csrrsi x13, 0xbe0, 2
lui x5, 0xffff0
addi x5, x5, 3
csrrw x0, 0xbe0, x5        # four lines stand in the last window
csrrsi x14, 0xbe0, 3
addi x5, x5, 1
csrrw x15, 0xbe0, x5       # and none in the next
csrrsi x16, 0xbe0, 4
csrrsi x17, 0xbe0, 31
csrrw x0, 0xbe2, x5
csrrsi x18, 0xbe2, 4
lui x5, 0x81000
addi x5, x5, 1
csrrw x19, 0xbe2, x5       # lines 24 and 31 are forced
csrrsi x20, 0xbe1, 1       # and pending
csrrw x21, 0xbe1, x0       # which nobody can write
csrrwi x21, 0xbe1, 1
csrrsi x22, 0xbe1, 1
lui x5, 0x80000
addi x5, x5, 1
csrrc x23, 0xbe2, x5
csrrsi x24, 0xbe1, 1
lui x5, 0x43210
addi x5, x5, 12
csrrw x25, 0xbe3, x5       # the priorities of the lines 48 to 51
csrrsi x26, 0xbe3, 12
lui x5, 0x00300
addi x5, x5, 12
csrrc x27, 0xbe3, x5
csrrsi x28, 0xbe3, 12
lui x5, 0xffff0
addi x5, x5, 13
csrrw x0, 0xbe3, x5
csrrsi x29, 0xbe3, 13
csrrsi x30, 0xbe3, 0
done:
jal x0, done
