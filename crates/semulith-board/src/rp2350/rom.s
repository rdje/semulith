# A boot program for the RP2350 with its RISC-V processors, after sections 5.2 to 5.4 and 5.9 of the data sheet. `rom.rs` says what it leaves out.
        .equ SIO, 0xD0000000
        .equ WATCHDOG, 0x400D8000
        .equ RESETS, 0x40020000
        .equ IO, 0x40030000             # the pins of the flash memory
        .equ PADS, 0x40040000
        .equ QMI, 0x400D0000
        .equ BOOTRAM, 0x400E0000
        .equ FLASH, 0x10000000
        .equ PAST, 0x4000000            # past the cache
        .equ UPKEEP, 0x18000000         # the window for the cache's maintenance
        .equ CLEAR, 0x3000
        .equ MAGIC, 0xB007C0D3
        .equ STACK, 0x20082000

        .org 0x10
        .byte 0x4D, 0x75, 2, 2          # "Mu", 2, and a version: the only one that the data sheet names
        .half 0, 0, 0                   # nothing here for Arm processors
        .org 0x40

# Both processors come here.
start:  csrr  a0, mhartid
        bnez  a0, second

# A program can have left a place to go on at, in the watchdog's words (5.2.4).
        li    t0, WATCHDOG
        li    t2, MAGIC
        lw    t1, 0x1C(t0)
        bne   t1, t2, flash
        lw    a0, 0x20(t0)
        lw    a1, 0x24(t0)
        lw    a2, 0x28(t0)
        neg   t3, t2
        xor   t3, t3, a2
        bne   t3, a0, flash
        sw    zero, 0x1C(t0)
        beq   a2, t2, special
        mv    sp, a1
        jalr  a2                        # it may come back
        j     flash
special: li   t1, 2
        beq   a1, t1, usb
        li    t1, 3
        bne   a1, t1, flash
        lw    a0, 0x14(t0)              # a program in the memories: where, and how much
        lw    a1, 0x18(t0)
        mv    s1, a0
        call  find
        bnez  a0, enter
        j     usb

# The flash memory (5.2.7): four ways to read, each with four clocks, until its first 4 KiB have a header.
flash:  call  connect
        li    t0, IO + 0x1C             # the button BOOTSEL pulls the line that selects the memory
        li    t1, 0x1F
        sw    t1, (t0)
        li    t2, SIO
        lw    t1, 8(t2)
        sw    zero, (t0)
        bexti t1, t1, 27
        beqz  t1, usb
        li    s2, 3
clock:  li    s3, 3
way:    mv    a0, s3
        mv    a1, s2
        call  read_mode
        li    a0, FLASH + PAST
        li    a1, 0x1000
        li    s1, FLASH
        call  find
        bnez  a0, keep
        addi  s3, s3, -1
        bgez  s3, way
        slli  s2, s2, 1
        li    t1, 48
        bne   s2, t1, clock

# Nothing to run: a real chip shows itself as a drive on USB now.
usb:    j     usb

# A program for the Arm processors: a real chip begins again with them.
arm:    j     arm

# The program can set this way to read again with what stands at the beginning of the boot RAM, once it has copied it to where it can run.
keep:   la    t0, setup
        li    t1, BOOTRAM
        lw    t2, (t0)
        slli  t3, s3, 20
        or    t2, t2, t3
        sw    t2, (t1)
        lw    t2, 4(t0)
        slli  t3, s2, 20
        or    t2, t2, t3
        sw    t2, 4(t1)
        lw    t2, 8(t0)
        sw    t2, 8(t1)
enter:  mv    sp, a1
        mv    s0, a0
        call  flush
        li    t0, 0x7FFC
        csrw  mtvec, t0
        jr    s0

# Look for a header in the a1 bytes from a0 on, for a program that begins at s1. The entry comes back in a0 and the stack in a1, or 0 in a0.
find:   add   a2, a0, a1
        la    t0, bad
        csrw  mtvec, t0
look:   bgeu  a0, a2, none
        lw    t0, (a0)
        addi  a0, a0, 4
        li    t1, 0xFFFFDED3
        bne   t0, t1, look
        addi  a3, a0, -4                # the first block of the loop
        mv    a4, a3                    # and the one that is read
        li    a5, 0                     # bit 0: there is a program for the Arm processors; bit 1: one for these, with its entry in a6 and its stack in a7
        li    s4, 32                    # so many blocks at most
block:  lw    t0, (a4)
        li    t1, 0xFFFFDED3
        bne   t0, t1, look
        addi  t3, a4, 4
        li    s5, 0                     # the words of its items
        li    s6, 0                     # what its first item says of a program
        li    s7, 0
        li    s8, STACK
item:   lw    t0, (t3)
        andi  t1, t0, 0xFF
        srli  t2, t0, 8
        andi  t4, t1, 0x80              # a size of two bytes, or of one
        bnez  t4, wide
        andi  t2, t2, 0xFF
wide:   pack  t2, t2, zero            # two bytes of it
        li    t4, 0xFF
        beq   t1, t4, last
        beqz  t2, look
        li    t4, 0x42
        bne   t1, t4, not_kind
        bnez  s5, not_kind
        srli  s6, t0, 16
not_kind: li  t4, 0x44
        bne   t1, t4, not_entry
        lw    s7, 4(t3)
        lw    s8, 8(t3)
not_entry: add s5, s5, t2
        li    t4, 156                   # 640 bytes, with the four words around the items: no longer block is read
        bgtu  s5, t4, look
        sh2add t3, t2, t3
        j     item
last:   bne   t2, s5, look              # the size of all items
        lw    t0, 8(t3)
        li    t1, 0xAB123579
        bne   t0, t1, look
        li    t4, 92                    # 384 bytes: that of a program is no longer
        bgtu  s5, t4, follow
        li    t1, 0x770F                # it runs, on which processors, and on which chip
        and   t0, s6, t1
        li    t1, 0x1001
        bne   t0, t1, not_arm
        ori   a5, a5, 1
not_arm: li   t1, 0x1101
        bne   t0, t1, follow
        ori   a5, a5, 2                 # the last one of its kind is the one that runs
        mv    a6, s7
        mv    a7, s8
follow: lw    t0, 4(t3)
        add   a4, a4, t0
        beq   a4, a3, whole
        addi  s4, s4, -1
        bnez  s4, block
        j     look
whole:  beqz  a5, look
        andi  t0, a5, 2
        beqz  t0, arm
        mv    a0, a6
        bnez  a0, found
        mv    a0, s1
found:  mv    a1, a7
        ret
none:   li    a0, 0
        ret
        .balign 4, 0
bad:    la    t0, look                  # a link that leads nowhere
        csrw  mepc, t0
        mret

# The pins of the flash memory have their function, and their pads are open.
connect: li   t0, RESETS + CLEAR
        li    t1, 0x480
        sw    t1, (t0)
        li    t0, RESETS
held:   lw    t2, 8(t0)
        and   t2, t2, t1
        bne   t2, t1, held
        li    t0, IO + 0x14
        li    t1, PADS + 4
        la    t2, pads
        la    t3, pads_end
line:   sw    zero, (t0)
        lbu   t4, (t2)
        sw    t4, (t1)
        addi  t0, t0, 8
        addi  t1, t1, 4
        addi  t2, t2, 1
        bne   t2, t3, line
        ret

# The cache forgets everything.
flush:  li    t0, UPKEEP
        li    t1, UPKEEP + 0x4000
line_of: sw   zero, (t0)
        addi  t0, t0, 8
        bne   t0, t1, line_of
        fence.i
        ret

# Every pane shows its own four megabytes again, those of the first memory and those of the second (5.4.8.12).
panes:  li    t0, QMI + 0x34
        li    t1, 0x4000000
        li    t2, 4
pane:   sw    t1, (t0)
        sw    t1, 16(t0)
        addi  t0, t0, 4
        addi  t1, t1, 0x400
        addi  t2, t2, -1
        bnez  t2, pane
        ret

# The slowest way to read, which every memory knows.
slow:   li    a0, 0
        li    a1, 12

# One of the four ways to read, a0, with the clock divided by a1, for both memories. The clock of the direct way becomes the same (5.4.8.14).
read_mode: li t0, QMI
        li    t1, 0x40000000
        or    t1, t1, a1
        sw    t1, 0xC(t0)
        sw    t1, 0x20(t0)
        la    t1, ways
        sh3add t1, a0, t1
        lw    t2, (t1)
        sw    t2, 0x10(t0)
        sw    t2, 0x24(t0)
        lw    t2, 4(t1)
        sw    t2, 0x14(t0)
        sw    t2, 0x28(t0)
        lw    t1, (t0)
        li    t2, 0x3FC00000
        andn  t1, t1, t2
        slli  a1, a1, 22
        or    t1, t1, a1
        sw    t1, (t0)
        ret

# All that this program keeps between two calls are the locks in the boot RAM. With bit 2 of a0 they are free again (5.4.8.1).
forget: andi  a0, a0, 4
        beqz  a0, kept
        li    t0, BOOTRAM + 0x808
        li    t1, 0xFF
        sw    t1, (t0)
kept:   ret

# Begin again after a1 milliseconds (5.4.8.24), with the kind in a0 and two values: 0 the usual way, 2 the drive on USB, 3 a program in the memories,
# 4 after a change of the flash memory, 13 at an address with a stack.
again:  andi  t1, a0, 0xF
        li    t2, 0x201D                # one bit for each kind
        srl   t2, t2, t1
        andi  t2, t2, 1
        beqz  t2, wrong_kind
        andi  t2, a0, 0x10
        bnez  t2, no_arm
        li    t0, WATCHDOG
        sw    zero, 0x1C(t0)
        beqz  t1, set
        sw    a2, 0x14(t0)
        sw    a3, 0x18(t0)
        li    t3, MAGIC
        mv    t4, t3
        li    t2, 13
        bne   t1, t2, special_kind
        mv    t4, a2
        mv    t1, a3
special_kind: neg t2, t3
        xor   t2, t2, t4
        sw    t2, 0x20(t0)
        sw    t1, 0x24(t0)
        sw    t4, 0x28(t0)
        sw    t3, 0x1C(t0)
set:    li    t2, 0x40018000
        li    t1, 0x1FFFFF3             # everything but the oscillators
        sw    t1, 8(t2)
        li    t2, 0x40108000
        li    t1, 12
        sw    t1, 0x34(t2)
        li    t1, 1
        sw    t1, 0x30(t2)
        li    t1, 1000
        mul   a1, a1, t1
some:   sw    a1, 4(t0)
        li    t1, 1<<30
        sw    t1, (t0)
        andi  t1, a0, 0x100
        beqz  t1, back
stay:   j     stay
back:   li    a0, 0
        ret
wrong_kind: li a0, -5
        ret
no_arm: li    a0, -12
        ret

# The function with the code a0, for a RISC-V program (bit 0 of a1), or the place of a value (bit 6).
lookup: la    t0, table
        andi  t1, a1, 1
        bnez  t1, row
        la    t0, values
        andi  t1, a1, 0x40
        beqz  t1, unknown
row:    lhu   t1, (t0)
        beqz  t1, unknown
        lhu   t2, 2(t0)
        addi  t0, t0, 4
        bne   t1, a0, row
        mv    a0, t2
        ret
unknown: li   a0, 0
        ret

# Processor 1 waits for six words from the other one: 0, 0, 1, its handlers, its stack, and its entry. It says each back.
second: li    t0, SIO
        li    s0, 0
        li    t1, 0x02000001            # it sleeps until a word is there, which is interrupt 25
        csrw  0xBE0, t1
        li    t1, 0x800
        csrw  mie, t1
next:   wfi
        lw    t1, 0x50(t0)
        andi  t1, t1, 1
        beqz  t1, next
        lw    a0, 0x58(t0)
        sw    a0, 0x54(t0)
        li    t1, 2
        bltu  s0, t1, zero_due
        bne   s0, t1, mine
        li    t1, 1
        beq   a0, t1, right
        j     wrong
zero_due: beqz a0, right
wrong:  li    s0, 0
        bnez  a0, next
right:  addi  s0, s0, 1
        j     next
mine:   mv    a1, a2
        mv    a2, a3
        mv    a3, a0
        addi  s0, s0, 1
        li    t1, 6
        bne   s0, t1, next
        csrw  mie, zero                 # and then no interrupt is let in any more
        li    t1, 1
        csrw  0xBE0, t1
        csrw  mtvec, a1
        mv    sp, a2
        jr    a3

        .balign 4, 0
words:
# The shapes of a read, with its command: 03h and 0Bh over one line, BBh over two, EBh over four.
ways:   .word 0x00001000, 0x00000003
        .word 0x00021000, 0x0000000B
        .word 0x00009114, 0x000000BB
        .word 0x000492A8, 0x000000EB
setup:  addi  a0, zero, 0
        addi  a1, zero, 0
        jalr  zero, read_mode(zero)
place:  .word BOOTRAM
pads:   .byte 0x56, 0x56, 0x56, 0x5A, 0x5A, 0x5A
pads_end: .half 0
table:  .half 0x5253, forget            # SR
        .half 0x4346, flush             # FC
        .half 0x4152, panes             # RA
        .half 0x4D58, read_mode         # XM
        .half 0x4649, connect           # IF
        .half 0x5843, slow              # CX
        .half 0x4252, again             # RB
        .half 0
values: .half 0x4658, place             # XF
        .half 0

        .org 0x7DF6
        .half table, 0, lookup
        .org 0x7DFC
        j     start

# An exception comes here as long as nobody has said where else to.
        .org 0x7FFC
halt:   j     halt
