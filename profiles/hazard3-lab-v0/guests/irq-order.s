# Which line comes next (RP2350-DS §3.8.6.1.3 and .4): the highest priority, then the lowest number. A read ends the force of the
# line that it names, and bit 0 of a write tells the context. Interrupts stay off here.
lui x5, 0x00e60
csrrw x0, 0xbe0, x5        # lines 5, 6, 9, 10 and 11
lui x5, 0x07300
addi x5, x5, 1
csrrw x0, 0xbe3, x5        # line 5 has priority 0, line 6 has 3, line 7 has 7
lui x5, 0x07730
addi x5, x5, 2
csrrw x0, 0xbe3, x5        # line 9 has 3, the lines 10 and 11 have 7 and 0
csrrs x6, 0xbe4, x0        # nothing is pending: bit 31
csrrsi x7, 0xbe4, 1        # which the context learns as well
csrrs x8, 0xbe5, x0
csrrs x9, mip, x0
csrrw x0, 0xbe5, x0
lui x5, 0x0fff0
csrrw x0, 0xbe2, x5        # everything from 0 to 11 is forced
csrrs x10, mip, x0
csrrw x0, 0xbe4, x0        # no read: the force stays
csrrsi x11, 0xbe2, 0
csrrs x12, 0xbe4, x0
csrrsi x13, 0xbe2, 0
csrrsi x14, 0xbe4, 1
csrrs x15, 0xbe5, x0
csrrs x16, mip, x0         # what is left has no higher priority than the line that is served
csrrci x17, 0xbe4, 1       # bit 0 of the new value is zero: no update
csrrs x18, 0xbe5, x0
lui x5, 0x01000
csrrw x0, 0xbe5, x5        # ppreempt is 1: line 11 and line 5 with priority 0 are not to be seen
csrrs x19, 0xbe4, x0
csrrs x20, 0xbe4, x0
csrrw x0, 0xbe5, x0
csrrwi x21, 0xbe4, 1
csrrs x22, 0xbe5, x0
csrrwi x23, 0xbe4, 1
csrrwi x24, 0xbe4, 1
csrrs x25, 0xbe5, x0
csrrsi x26, 0xbe1, 0
# the context keeps its fields, and carries two enables of mie
addi x5, x0, -15
csrrw x0, 0xbe5, x5
csrrs x27, 0xbe5, x0
addi x5, x0, 0x88
csrrs x0, mie, x5
csrrwi x28, 0xbe5, 2
csrrs x29, mie, x0
csrrwi x30, 0xbe5, 8
csrrs x31, mie, x0
csrrwi x30, 0xbe5, 4
csrrs x31, mie, x0
csrrsi x30, 0xbe5, 14
csrrs x31, mie, x0
done:
jal x0, done
