# Registers that other harts have and the simulators show: time, the triggers', mcountinhibit, menvcfg, mstatush, mconfigptr and a seventeenth region. Here each is an illegal instruction.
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
csrrs x5, 0x7a0, x0       # tselect
csrrs x6, 0x7a1, x0       # tdata1
csrrs x7, 0x320, x0       # mcountinhibit
csrrs x8, 0xc01, x0       # time
csrrs x9, 0xc81, x0       # timeh
csrrs x9, 0x30a, x0       # menvcfg
csrrs x9, 0x310, x0       # mstatush
csrrs x9, 0xf15, x0       # mconfigptr
csrrs x9, 0x3c0, x0       # pmpaddr16
done:
jal x0, done
