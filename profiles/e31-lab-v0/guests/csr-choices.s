# Where the architecture leaves a register's behaviour open, this is the unit's choice (profile.sexp); the simulators choose otherwise in places.
addi x7, x0, -1
addi x6, x0, -3
# mtvec: 4 bytes for a handler, 64 for a table; of the reserved modes 3 becomes 1 and 2 becomes 0, whatever the mode was
csrrw x8, mtvec, x7
csrrw x8, mtvec, x0
csrrw x8, mtvec, x7
csrrw x8, mtvec, x6
addi x5, x0, 0x7e
csrrw x8, mtvec, x5
csrrw x8, mtvec, x5
csrrw x8, mtvec, x0
# mstatus: one bit is stored for MPP, so 1 becomes machine mode and 2 user mode, whatever it was; and only MIE, MPIE, MPP and MPRV can be set
lui x10, 0x1
addi x10, x10, 0
lui x11, 0x1
addi x11, x11, -2048
csrrw x8, mstatus, x11
csrrw x8, mstatus, x11
csrrw x8, mstatus, x10
csrrw x8, mstatus, x10
csrrw x8, mstatus, x7
csrrw x8, mstatus, x0
# mcause holds ten bits and the sign; misa cannot be changed; an address of a region holds 30 bits
csrrw x8, mcause, x7
csrrw x8, mcause, x0
csrrw x8, misa, x0
csrrw x8, misa, x7
csrrw x8, pmpaddr6, x7
csrrs x8, pmpaddr6, x0
# no region is written and not read: the right to write is dropped, and the one to execute stays, whatever the region had
addi x5, x0, 0x1a
csrrw x8, pmpcfg0, x5
addi x6, x0, 0x1d
csrrw x8, pmpcfg0, x6
csrrw x8, pmpcfg0, x5
addi x5, x0, 0x0e
csrrw x8, pmpcfg0, x5
csrrw x8, pmpcfg0, x6
csrrw x8, pmpcfg0, x5
csrrs x8, pmpcfg0, x0
# the two bits of a region that have no meaning stay zero
addi x5, x0, 0x78
csrrw x8, pmpcfg0, x5
csrrs x8, pmpcfg0, x0
done:
jal x0, done
