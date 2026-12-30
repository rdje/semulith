@ The boot program of the RP2040 model, written from the data sheet (section 2.8). It is not the one that is in the real chip: its owner can put
@ that one in its place.
@
@ What it does as described there: processor 1 waits for its launch over the mailboxes; a program that the watchdog's registers name is started; the
@ second stage is read from the flash memory, checked, and started; and other programs find its functions in a table.
@ What it does not do: there is no USB, so where the real one waits for a host this one stops at `no_boot`. It has no floating point.

        .equ  SRAM5_END, 0x20042000
        .equ  STAGE_2, 0x20041f00       @ the last 256 bytes, and the stack begins below them
        .equ  XIP_CTRL, 0x14000000
        .equ  SSI, 0x18000000
        .equ  PSM, 0x40010000
        .equ  RESETS, 0x4000c000
        .equ  IO_QSPI, 0x40018000
        .equ  PADS_QSPI, 0x40020000
        .equ  WATCHDOG, 0x40058000
        .equ  CHIP_RESET, 0x40064008
        .equ  SIO, 0xd0000000
        .equ  SCB, 0xe000ed00
        .equ  QSPI, 1<<6+1<<9           @ IO_QSPI and PADS_QSPI in the reset controller
        .equ  BOOT_MAGIC, 0xb007c0d3
        .equ  ENTRY_MAGIC, 0x4ff83f2d

@ ---- the first words (table 163)
rom:    .word STAGE_2, reset+1, stuck+1, stuck+1
        .byte 'M', 'u', 1, 3
        .hword functions-rom, data-rom, look_up-rom+1
        .balign 4, 0

stuck:  b     stuck

reset:  ldr   r0, =SIO
        ldr   r0, [r0]
        cmp   r0, #0
        beq   first
        b     wait_for_vector

@ ---- processor 0 (section 2.8.1)
first:  ldr   r4, =CHIP_RESET
        ldr   r0, [r4]
        lsls  r0, r0, #7                @ PSM_RESTART_FLAG
        bpl   begins
        ldr   r0, =1<<24
        str   r0, [r4]
rescued:
        wfi
        b     rescued

begins: ldr   r4, =WATCHDOG+0x1c        @ SCRATCH4 to SCRATCH7
        ldr   r0, [r4]
        ldr   r1, =BOOT_MAGIC
        cmp   r0, r1
        bne   from_flash
        ldr   r0, [r4, #4]
        ldr   r1, [r4, #12]
        eors  r0, r1
        ldr   r2, =ENTRY_MAGIC
        cmp   r0, r2
        bne   from_flash
        movs  r0, #0
        str   r0, [r4]
        ldr   r0, [r4, #8]
        msr   msp, r0
        blx   r1
        b     no_boot

from_flash:
        bl    default_pins
        ldr   r0, =SIO                  @ the button pulls the select line low
        ldr   r0, [r0, #8]
        lsls  r0, r0, #30
        bpl   no_boot
        bl    connect_internal_flash
        bl    flash_exit_xip
        movs  r7, #128
attempt:                                @ with each polarity and phase of the clock in turn
        ldr   r4, =SSI
        movs  r0, #0
        str   r0, [r4, #8]
        lsls  r0, r7, #30
        lsrs  r0, r0, #24
        ldr   r1, =7<<16
        orrs  r0, r1
        str   r0, [r4]
        movs  r0, #1
        str   r0, [r4, #8]
        movs  r0, #0
        ldr   r1, =STAGE_2
        movs  r2, #255
        adds  r2, #1
        bl    read
        ldr   r0, =STAGE_2
        movs  r1, #252
        bl    checksum
        ldr   r1, =STAGE_2+252
        ldr   r1, [r1]
        cmp   r0, r1
        beq   found
        subs  r7, #1
        bne   attempt
no_boot:
        wfi
        b     no_boot

found:  bl    flash_flush_cache
        movs  r0, #0                    @ nowhere to return to: the second stage goes on in the flash memory
        mov   lr, r0
        ldr   r0, =STAGE_2+1
        bx    r0

@ The checksum of r1 bytes from r0 on (section 2.8.1.3.1).
checksum:
        push  {r4, r5, lr}
        movs  r2, #0
        mvns  r2, r2
        ldr   r3, =0x04c11db7
sum_byte:
        ldrb  r4, [r0]
        adds  r0, #1
        lsls  r4, r4, #24
        eors  r2, r4
        movs  r5, #8
sum_bit:
        lsls  r2, r2, #1
        bcc   sum_next
        eors  r2, r3
sum_next:
        subs  r5, #1
        bne   sum_bit
        subs  r1, #1
        bne   sum_byte
        movs  r0, r2
        pop   {r4, r5, pc}

@ ---- processor 1 (section 2.8.2): it hears 0, 0, 1, its vector table, its stack and its entry, and says each back. What it did not expect it
@ answers with another word, so that the other side begins again.
wait_for_vector:
        ldr   r7, =SCB
        movs  r0, #4                    @ SLEEPDEEP
        str   r0, [r7, #0x10]
        ldr   r6, =SIO
restart:
        movs  r5, #0
hears:  ldr   r0, [r6, #0x50]
        lsrs  r0, r0, #1                @ VLD
        bcs   heard
        wfe
        b     hears
heard:  ldr   r0, [r6, #0x58]
        cmp   r5, #2
        bhi   late
        beq   wants_one
        cmp   r0, #0
        beq   accepts
        b     refuses
wants_one:
        cmp   r0, #1
        beq   accepts
        cmp   r0, #0
        beq   answers                   @ one zero more than it needs
refuses:
        mvns  r0, r0
        bl    say
        b     restart
late:   cmp   r5, #3
        beq   accepts                   @ any table will do
        cmp   r0, #0
        bne   accepts
        movs  r5, #1                    @ neither a stack nor an entry is 0: the other side has begun again
        b     answers
accepts:
        adds  r5, #1
        cmp   r5, #4
        blo   answers
        beq   has_table
        cmp   r5, #5
        beq   has_stack
        bl    say
        movs  r1, #0
        str   r1, [r7, #0x10]
        str   r3, [r7, #8]              @ VTOR
        msr   msp, r4
        blx   r0
        b     wait_for_vector
has_table:
        movs  r3, r0
        b     answers
has_stack:
        movs  r4, r0
answers:
        bl    say
        b     hears

@ The word r0 for the other processor. It keeps r0.
say:    ldr   r1, [r6, #0x50]
        lsrs  r1, r1, #2                @ RDY
        bcc   say
        str   r0, [r6, #0x54]
        sev
        bx    lr
        .ltorg

@ ---- the flash memory (table 166)
@ The pads and functions of its pins as after a reset. Nobody drives the select line then.
default_pins:
        ldr   r0, =RESETS+0x2000        @ bits to set
        ldr   r1, =QSPI
        str   r1, [r0]
        ldr   r0, =RESETS+0x3000        @ bits to clear
        str   r1, [r0]
        ldr   r0, =RESETS
still_held:
        ldr   r2, [r0, #8]
        bics  r1, r2
        ldr   r1, =QSPI
        bne   still_held
settles:                                @ time for the pulls
        movs  r1, #64
settling:
        subs  r1, #1
        bne   settling
        bx    lr

connect_internal_flash:
        push  {lr}
        bl    default_pins
        ldr   r0, =IO_QSPI
        movs  r1, #0
        str   r1, [r0, #4]
        str   r1, [r0, #12]
        str   r1, [r0, #20]
        str   r1, [r0, #28]
        str   r1, [r0, #36]
        str   r1, [r0, #44]
        pop   {pc}

@ Frames of 8 bits, and the sequence of section 2.8.1.2.
flash_exit_xip:
        push  {r4, lr}
        ldr   r4, =SSI
        movs  r0, #0
        str   r0, [r4, #8]
        movs  r0, #6
        str   r0, [r4, #0x14]
        ldr   r0, =7<<16
        str   r0, [r4]
        movs  r0, #1
        str   r0, [r4, #0x10]
        str   r0, [r4, #8]
        bl    deselect
        movs  r0, #0xd6                 @ no outputs, pulled down
        bl    data_pads
        bl    clocks
        movs  r0, #0xda                 @ no outputs, pulled up
        bl    data_pads
        bl    select
        bl    clocks
        bl    deselect
        movs  r0, #0x52                 @ as after a reset
        bl    data_pads
        bl    select
        movs  r0, #0xff
        bl    swap
        movs  r0, #0xff
        bl    swap
        bl    deselect
        pop   {r4, pc}

data_pads:
        ldr   r1, =PADS_QSPI
        str   r0, [r1, #8]
        str   r0, [r1, #12]
        str   r0, [r1, #16]
        str   r0, [r1, #20]
        b     settles

@ 32 clocks, whatever the lines have.
clocks: push  {r4, lr}
        movs  r4, #4
more_clocks:
        movs  r0, #0
        bl    swap
        subs  r4, #1
        bne   more_clocks
        pop   {r4, pc}

@ The select line by force, or as the interface has it.
select: movs  r0, #2
        b     force
deselect:
        movs  r0, #3
        b     force
let_go: movs  r0, #0
force:  lsls  r0, r0, #8
        ldr   r1, =IO_QSPI
        str   r0, [r1, #12]
        bx    lr

@ The byte r0 goes out, and the one that comes in meanwhile is the answer. It changes r1 only.
swap:   ldr   r1, =SSI
        str   r0, [r1, #0x60]
swapping:
        ldr   r0, [r1, #0x28]
        lsrs  r0, r0, #4                @ RFNE
        bcc   swapping
        ldr   r0, [r1, #0x60]
        bx    lr

@ The memory is selected and hears the command r0 with the address r1.
command:
        push  {r4, lr}
        lsls  r4, r1, #8
        movs  r2, r0
        bl    select
        movs  r0, r2
        bl    swap
        lsrs  r0, r4, #24
        bl    swap
        lsls  r0, r4, #8
        lsrs  r0, r0, #24
        bl    swap
        lsls  r0, r4, #16
        lsrs  r0, r0, #24
        bl    swap
        pop   {r4, pc}

@ r2 bytes from the address r0 of the memory to r1.
read:   push  {r4, r5, lr}
        movs  r4, r1
        movs  r5, r2
        movs  r1, r0
        movs  r0, #3
        bl    command
reading:
        movs  r0, #0
        bl    swap
        strb  r0, [r4]
        adds  r4, #1
        subs  r5, #1
        bne   reading
        bl    deselect
        pop   {r4, r5, pc}

@ It may write now.
enable_write:
        push  {lr}
        bl    select
        movs  r0, #6
        bl    swap
        bl    deselect
        pop   {pc}

@ Deselect it, and wait until it has written.
finish: push  {lr}
        bl    deselect
        bl    select
        movs  r0, #5
        bl    swap
writing:
        movs  r0, #0
        bl    swap
        lsrs  r0, r0, #1
        bcs   writing
        bl    deselect
        pop   {pc}

@ r1 bytes from the address r0 on, with the command r3 for blocks of r2 bytes where a whole one goes, and sectors elsewhere.
flash_range_erase:
        push  {r3, r4, r5, r6, r7, lr}
        movs  r4, r0
        adds  r5, r0, r1
        movs  r6, r2
erasing:
        cmp   r4, r5
        bhs   erased
        bl    enable_write
        movs  r7, #1
        lsls  r7, r7, #12
        movs  r0, #0x20
        cmp   r6, #0
        beq   erases
        subs  r1, r6, #1
        tst   r4, r1
        bne   erases
        subs  r1, r5, r4
        cmp   r1, r6
        blo   erases
        movs  r7, r6
        ldr   r0, [sp]
erases: movs  r1, r4
        bl    command
        bl    finish
        adds  r4, r4, r7
        b     erasing
erased: pop   {r3, r4, r5, r6, r7, pc}

@ r2 bytes from r1 to the address r0 on, in pages of 256.
flash_range_program:
        push  {r4, r5, r6, r7, lr}
        movs  r4, r0
        movs  r5, r1
        movs  r6, r2
paging: cmp   r6, #0
        beq   programmed
        bl    enable_write
        movs  r0, #2
        movs  r1, r4
        bl    command
page:   ldrb  r0, [r5]
        bl    swap
        adds  r5, #1
        adds  r4, #1
        subs  r6, #1
        beq   page_ends
        lsls  r0, r4, #24
        bne   page
page_ends:
        bl    finish
        b     paging
programmed:
        pop   {r4, r5, r6, r7, pc}

flash_flush_cache:
        push  {lr}
        ldr   r0, =XIP_CTRL
        movs  r1, #1
        str   r1, [r0, #4]
        ldr   r2, [r0, #4]              @ this waits until it is empty
        ldr   r2, [r0]
        orrs  r2, r1
        str   r2, [r0]
        bl    let_go
        pop   {pc}

@ Each read is a command 03h with its address.
flash_enter_cmd_xip:
        ldr   r0, =SSI
        movs  r1, #0
        str   r1, [r0, #8]
        ldr   r1, =31<<16+3<<8
        str   r1, [r0]
        movs  r1, #0
        str   r1, [r0, #4]
        ldr   r1, =3<<24+2<<8+6<<2
        ldr   r2, =SSI+0xf4
        str   r1, [r2]
        movs  r1, #1
        str   r1, [r0, #0x10]
        str   r1, [r0, #8]
        bx    lr
        .ltorg

@ ---- bits (table 164)
popcount32:
        ldr   r2, =0x55555555
        lsrs  r1, r0, #1
        ands  r1, r2
        subs  r0, r0, r1
        ldr   r2, =0x33333333
        lsrs  r1, r0, #2
        ands  r1, r2
        ands  r0, r2
        adds  r0, r0, r1
        lsrs  r1, r0, #4
        adds  r0, r0, r1
        ldr   r2, =0x0f0f0f0f
        ands  r0, r2
        ldr   r2, =0x01010101
        muls  r0, r2, r0
        lsrs  r0, r0, #24
        bx    lr

reverse32:
        movs  r2, #32
reversing:
        lsrs  r0, r0, #1
        adcs  r1, r1
        subs  r2, #1
        bne   reversing
        movs  r0, r1
        bx    lr

ctz32:  rsbs  r1, r0, #0                @ only the lowest one stays
        ands  r0, r1
        beq   no_ones
        push  {lr}
        bl    clz32
        movs  r1, #31
        subs  r0, r1, r0
        pop   {pc}
no_ones:
        movs  r0, #32
        bx    lr

clz32:  movs  r1, #32
        cmp   r0, #0
        beq   counted
        movs  r1, #0
counting:
        lsls  r0, r0, #1
        bcs   counted
        adds  r1, #1
        b     counting
counted:
        movs  r0, r1
        bx    lr

@ ---- memory (table 165)
memset: cmp   r2, #0
        beq   is_set
set_byte:
        subs  r2, #1
        strb  r1, [r0, r2]
        bne   set_byte
is_set: bx    lr

memset4:
        uxtb  r1, r1
        lsls  r3, r1, #8
        orrs  r1, r3
        lsls  r3, r1, #16
        orrs  r1, r3
        lsls  r3, r2, #30
        bne   memset                    @ no whole number of words
        cmp   r2, #0
        beq   is_set
set_word:
        subs  r2, #4
        str   r1, [r0, r2]
        bne   set_word
        bx    lr

memcpy: cmp   r2, #0
        beq   copied
copy_byte:
        subs  r2, #1
        ldrb  r3, [r1, r2]
        strb  r3, [r0, r2]
        bne   copy_byte
copied: bx    lr

memcpy44:
        lsls  r3, r2, #30
        bne   memcpy
        cmp   r2, #0
        beq   copied
copy_word:
        subs  r2, #4
        ldr   r3, [r1, r2]
        str   r3, [r0, r2]
        bne   copy_word
        bx    lr

@ ---- the rest (tables 167 and 168)
debug_trampoline:
        blx   r7
debug_trampoline_end:
        bkpt  #0

@ The chip begins again, and stops where the real one waits for a USB host.
reset_to_usb_boot:
        ldr   r2, =WATCHDOG
        str   r0, [r2, #0x0c]
        str   r1, [r2, #0x10]
        ldr   r0, =no_boot+1
        str   r0, [r2, #0x28]
        ldr   r1, =ENTRY_MAGIC
        eors  r0, r1
        str   r0, [r2, #0x20]
        ldr   r0, =STAGE_2
        str   r0, [r2, #0x24]
        ldr   r0, =BOOT_MAGIC
        str   r0, [r2, #0x1c]
        ldr   r0, =PSM
        ldr   r1, =0x1fffc              @ everything but the two oscillators
        str   r1, [r0, #8]
        ldr   r0, =1<<31
        ldr   r2, =WATCHDOG+0x2000      @ the place that sets bits
        str   r0, [r2]
        b     stuck

@ What a table (r0) has for a code (r1), or 0.
look_up:
        ldrh  r2, [r0]
        cmp   r2, #0
        beq   not_there
        ldrh  r3, [r0, #2]
        adds  r0, #4
        cmp   r2, r1
        bne   look_up
        movs  r0, r3
        bx    lr
not_there:
        movs  r0, #0
        bx    lr
        .ltorg

        .balign 4, 0
functions:
        .byte 'P', '3'
        .hword popcount32-rom+1
        .byte 'R', '3'
        .hword reverse32-rom+1
        .byte 'L', '3'
        .hword clz32-rom+1
        .byte 'T', '3'
        .hword ctz32-rom+1
        .byte 'M', 'S'
        .hword memset-rom+1
        .byte 'S', '4'
        .hword memset4-rom+1
        .byte 'M', 'C'
        .hword memcpy-rom+1
        .byte 'C', '4'
        .hword memcpy44-rom+1
        .byte 'I', 'F'
        .hword connect_internal_flash-rom+1
        .byte 'E', 'X'
        .hword flash_exit_xip-rom+1
        .byte 'R', 'E'
        .hword flash_range_erase-rom+1
        .byte 'R', 'P'
        .hword flash_range_program-rom+1
        .byte 'F', 'C'
        .hword flash_flush_cache-rom+1
        .byte 'C', 'X'
        .hword flash_enter_cmd_xip-rom+1
        .byte 'D', 'T'
        .hword debug_trampoline-rom+1
        .byte 'D', 'E'
        .hword debug_trampoline_end-rom+1
        .byte 'U', 'B'
        .hword reset_to_usb_boot-rom+1
        .byte 'W', 'V'
        .hword wait_for_vector-rom+1
        .hword 0
        .balign 4, 0
data:   .byte 'C', 'R'
        .hword about-rom
        .hword 0
about:  .asciz "Semulith's own boot program for the RP2040, written from the data sheet"
        .balign 4, 0
