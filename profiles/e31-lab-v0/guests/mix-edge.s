# Protection and instructions of two bytes: an instruction across the border of a region, one inside it, a branch into it, and compressed loads that trap.
# Traps go to the handler, which reads the cause and goes on four bytes after the instruction that trapped.
auipc x1, 0
addi x1, x1, 64
csrrw x0, mtvec, x1
jal x0, start
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
.word 0
handler:                    # 64 bytes in: mtvec needs that alignment
csrrs x28, mcause, x0
csrrs x29, mtval, x0
csrrs x30, mepc, x0
addi x30, x30, 4
csrrw x0, mepc, x30
mret
start:
lui x8, 0x80001
addi x5, x0, -1
csrrw x0, pmpaddr7, x5
lui x5, 0x1f000
addi x5, x5, 0
csrrw x0, pmpcfg1, x5         # region 7: everything, all rights
addi x5, x0, 5
csrrw x0, mcounteren, x5
srli x6, x8, 2
csrrw x0, pmpaddr1, x6        # region 1: the word at x8, no rights
auipc x6, 0
addi x6, x6, 56
srli x6, x6, 2
csrrw x0, pmpaddr0, x6        # region 0: the word at `hole`, which may be read and not executed
lui x5, 0x1
addi x5, x5, 17
csrrw x0, pmpcfg0, x5
csrrw x0, mstatus, x0         # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
c.nop
addi x20, x0, 1               # over the border of a word, which matters to nobody
addi x21, x0, 1               # its second half is the first of the hole: the fault names the half, mepc the instruction
c.li x22, 1                   # the hole's second half
c.li x13, 1                   # the first instruction behind the hole: reached only by the branch below
c.li x24, 3
c.lw x10, x8, 0               # no right to read, and a parcel of two bytes that traps
c.nop
c.lw x10, x8, 4
addi x9, x8, 18
c.lw x11, x9, 0               # misaligned
c.nop
c.sw x9, x8, 4
lw x12, x8, 4
csrrs x25, instret, x0        # what trapped did not count
c.beqz x13, -32
addi x26, x0, 1
done:
jal x0, done
