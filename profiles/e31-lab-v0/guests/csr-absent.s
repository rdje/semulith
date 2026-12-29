# Accesses to registers that are read-only or do not exist: each is an illegal instruction with its word in mtval.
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
# read-only registers written, by value and with x0 as the source of a CSRRW
csrrw x5, mhartid, x0
csrrs x5, mvendorid, x1
csrrwi x5, cycle, 0
csrrs x5, cycle, x0
csrrs x6, minstret, x0
# registers of supervisor mode, of floating point, of later versions, of the debugger, and time: the hart has none
csrrs x5, 0x100, x0       # sstatus
csrrs x5, 0x180, x0       # satp
csrrs x5, 0x302, x0       # medeleg
csrrs x5, 0x303, x0       # mideleg
csrrs x5, 0x106, x0       # scounteren
csrrs x5, 0x747, x0       # mseccfg
csrrs x5, 0x003, x0       # fcsr
csrrs x5, 0x7b0, x0       # dcsr
done:
jal x0, done
