# What runs before main: the stack, the variables with a value, and those without one.
        .section .init, "ax"
        .globl _start
_start: la      sp, stack_top
        la      a0, data_from
        la      a1, data_start
        la      a2, data_end
1:      bgeu    a1, a2, 2f
        lw      t0, 0(a0)
        sw      t0, 0(a1)
        addi    a0, a0, 4
        addi    a1, a1, 4
        j       1b
2:      la      a1, bss_start
        la      a2, bss_end
3:      bgeu    a1, a2, 4f
        sw      zero, 0(a1)
        addi    a1, a1, 4
        j       3b
4:      call    main
5:      wfi                             # no interrupt is enabled, so this is the end
        j       5b
