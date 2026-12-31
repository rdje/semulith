# Zcmp: a stack pointer that is no multiple of 4, a list that runs out of memory, and the lists that are reserved.
# A c.nop follows each, for the handler goes on four bytes later.
auipc x1, 0
addi x1, x1, 16
csrrw x0, mtvec, x1
jal x0, start
handler:                    # reads the cause and goes on four bytes after the instruction that trapped
csrrs x28, mcause, x0
csrrs x30, mepc, x0
addi x30, x30, 4
csrrw x0, mepc, x30
mret
start:
auipc x2, 1
addi x2, x2, 2
addi x8, x0, 0x81
addi x9, x0, 0x82
cm.push 6, 0
c.nop
cm.pop 6, 0
c.nop
cm.popret 6, 0
c.nop
# the memory starts at 0x80000000: x9 is stored at the second word, x8 at the first, and x1 has no place
lui x2, 0x80000
lw x5, x2, 0
lw x6, x2, 4
addi x2, x2, 8
cm.push 6, 0
c.nop
lui x3, 0x80000
lw x7, x3, 4
lw x7, x3, 0
sw x5, 0, x3
sw x6, 4, x3
# a frame that starts below the memory: x9 is loaded from its first word, and then there is no place for x8
lui x2, 0x80000
addi x2, x2, -12
cm.pop 6, 0
c.nop
addi x12, x9, 0
addi x9, x0, 0x83
cm.popretz 6, 0
c.nop
addi x13, x9, 0
.half 0xb802      # cm.push with list 0
c.nop
.half 0xb832      # cm.push with list 3
c.nop
.half 0xba12      # cm.pop with list 1
c.nop
.half 0xbe22      # cm.popret with list 2
c.nop
.half 0xbc32      # cm.popretz with list 3
c.nop
.half 0xac22      # cm.mvsa01 with x8 twice
c.nop
done:
jal x0, done
