# Interrupts that interrupt each other (RP2350-DS §3.8.6.1.5). Line 46, priority 2, forces line 47, priority 5, and line 48,
# priority 2: the first comes at once, and the second waits for the return. An exception inside a handler keeps the priorities.
auipc x1, 0
addi x1, x1, 16
csrrw x0, mtvec, x1
jal x0, start
handler:
csrrs x5, mcause, x0
bge x5, x0, exception
addi x20, x20, 1           # how deep
csrrsi x6, 0xbe5, 2        # the context is saved, and timer and software are kept away
csrrs x7, mepc, x0
csrrs x8, mstatus, x0
addi x2, x2, -16
sw x6, 0, x2
sw x7, 4, x2
sw x8, 8, x2
csrrsi x9, 0xbe4, 1        # which line is it
sw x9, 12, x2
addi x10, x0, 184          # line 46
bne x9, x10, served
lui x11, 0x80000
addi x11, x11, 2
csrrs x0, 0xbe2, x11       # forces line 47
lui x11, 0x00010
addi x11, x11, 3
csrrs x0, 0xbe2, x11       # and line 48
csrrs x12, mip, x0
csrrsi x0, mstatus, 8      # interrupts are let in: line 47 comes here
csrrs x13, 0xbe5, x0
ecall                      # an exception in a handler
csrrs x14, 0xbe5, x0
served:
csrrci x0, mstatus, 8
lw x6, x2, 0
lw x7, x2, 4
lw x8, x2, 8
addi x2, x2, 16
csrrw x0, mstatus, x8
csrrw x0, mepc, x7
csrrw x0, 0xbe5, x6
addi x20, x20, -1
mret
exception:
csrrs x21, 0xbe5, x0       # the flag for the return is off
csrrs x22, mepc, x0
addi x22, x22, 4
csrrw x0, mepc, x22
mret
start:
lui x2, 0x80001
lui x5, 0xc0000
addi x5, x5, 2
csrrw x0, 0xbe0, x5        # lines 46 and 47
lui x5, 0x00010
addi x5, x5, 3
csrrw x0, 0xbe0, x5        # line 48
lui x5, 0x52000
addi x5, x5, 11
csrrw x0, 0xbe3, x5
lui x5, 0x00020
addi x5, x5, 12
csrrw x0, 0xbe3, x5
lui x5, 0x00001
addi x5, x5, -1920         # the external interrupt and the timer's: 0x880
csrrw x0, mie, x5
lui x5, 0x40000
addi x5, x5, 2
csrrw x0, 0xbe2, x5        # forces line 46
csrrs x15, mip, x0
csrrsi x0, mstatus, 8
csrrs x16, 0xbe5, x0       # both have been served, and the context is as it was but for the number
csrrs x17, mie, x0
csrrs x18, mip, x0
csrrs x19, mepc, x0
done:
jal x0, done
