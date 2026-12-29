# Physical memory protection in user mode: the three ways to give a region, its rights, and the first region that holds the address decides.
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
# x2 is a page of data; user mode runs from region 7, which holds everything and lets it read and execute
lui x2, 0x80001
addi x5, x0, -1
csrrw x0, pmpaddr7, x5
lui x5, 0x1d000
addi x5, x5, 0
csrrw x0, pmpcfg1, x5
# region 0: four bytes at x2, all rights. Region 1: sixteen bytes at x2+16, asked to be written and not read, which leaves it no right. Region 2: x2+32 up to x2+40, by its two ends, read and write
srli x6, x2, 2
csrrw x0, pmpaddr0, x6
addi x7, x6, 5
csrrw x0, pmpaddr1, x7
addi x7, x6, 8
csrrw x0, pmpaddr2, x7
addi x7, x6, 10
csrrw x0, pmpaddr3, x7
lui x5, 0xb002
addi x5, x5, -1513
csrrw x0, pmpcfg0, x5
csrrs x8, pmpcfg0, x0
addi x9, x0, 77
# machine mode is not bound by regions that are not locked
sw x9, 64, x2
csrrw x0, mstatus, x0         # MPP is user mode
auipc x5, 0
addi x5, x5, 16
csrrw x0, mepc, x5
mret
sw x9, 0, x2                  # region 0
lw x10, x2, 0
sw x9, 4, x2                  # region 7: no right to write
lw x10, x2, 4
lw x10, x2, 16                # region 1 has no rights
lw x10, x2, 28
sw x9, 32, x2                 # region 2 and 3's range
lw x10, x2, 36
sw x9, 40, x2                 # behind it
lw x10, x2, 64
amoadd.w x10, x9, (x2)        # region 0 again
addi x11, x2, 4
amoadd.w x10, x9, (x11)       # an atomic needs the right to write
lr.w x10, (x11)
sc.w x10, x9, (x11)
# a store-conditional needs the right to write, also one that has no reservation and would fail
addi x13, x2, 4
sc.w x12, x9, (x13)
done:
jal x0, done
