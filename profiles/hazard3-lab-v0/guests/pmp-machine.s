# pmpcfgm0 (RP2350-DS §3.8.6.2): a region binds machine mode without a lock, and stays open to changes. msleep keeps three bits.
auipc x1, 0
addi x1, x1, 16
csrrw x0, mtvec, x1
jal x0, start
handler:
csrrs x28, mcause, x0
csrrs x30, mepc, x0
addi x30, x30, 4
csrrw x0, mepc, x30
mret
start:
lui x2, 0x80001
sw x2, -32, x2
sw x1, -64, x2
# region 1 is the 32 bytes at 0x80000fe0, for reading, and region 2 the 32 bytes below, with no right
lui x5, 0x20000
addi x5, x5, 0x3fb
csrrw x0, pmpaddr1, x5
addi x5, x5, -8
csrrw x0, pmpaddr2, x5
lui x5, 0x00182
addi x5, x5, -1024         # 0x181c00
csrrw x0, pmpcfg0, x5
csrrs x6, pmpcfg0, x0
lw x7, x2, -32             # nothing binds machine mode yet
sw x7, -28, x2
lw x7, x2, -64
addi x5, x0, -1
csrrw x8, 0xbd0, x5
csrrwi x9, 0xbd0, 2        # region 1 alone
lw x10, x2, -32
sw x10, -28, x2            # refused
lw x11, x2, -64            # region 2 is not named
csrrsi x12, 0xbd0, 4
lw x13, x2, -64            # refused
csrrw x14, pmpcfg0, x0     # no lock: the regions go off
lw x15, x2, -64
csrrs x16, 0xbd0, x0
addi x5, x0, -1
csrrw x17, 0xbf0, x5
csrrwi x18, 0xbf0, 5
csrrs x19, 0xbf0, x0
done:
jal x0, done
