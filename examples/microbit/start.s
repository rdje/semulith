@ What runs before main: the first two words say where the stack and the program begin. Then the variables get their values.
        .syntax unified
        .section .vectors, "a"
        .word   stack_top, _start, stuck, stuck, stuck, stuck, stuck, 0, 0, 0, 0, stuck, stuck, 0, stuck, tick
        .rept   48                      @ the interrupts of the devices
        .word   stuck
        .endr
        .text
        .thumb_func
        .globl  _start
_start: ldr     r0, =data_start
        ldr     r1, =data_from
        ldr     r2, =data_end
        b       2f
1:      ldr     r3, [r1], #4
        str     r3, [r0], #4
2:      cmp     r0, r2
        blo     1b
        ldr     r2, =bss_end
        movs    r3, #0
        b       4f
3:      str     r3, [r0], #4
4:      cmp     r0, r2
        blo     3b
        bl      main
        cpsid   i                       @ no interrupt can come, so this is the end
5:      wfi
        b       5b
        .thumb_func
stuck:  b       stuck                   @ a fault, or an interrupt that nobody expects
