; What runs before main: the stack, the variables with a value, and those without one. avr-gcc brings its own.
        .section .init, "ax", @progbits
        .globl _start
_start: jmp     begin                   ; the vector of the reset. The 25 others would follow here
begin:  clr     r1                      ; the compiler wants a zero there
        out     0x3F, r1                ; and no interrupts
        ldi     r16, lo8(stack_top)
        ldi     r17, hi8(stack_top)
        out     0x3D, r16
        out     0x3E, r17
        ldi     r30, lo8(data_from)     ; Z reads the program memory
        ldi     r31, hi8(data_from)
        ldi     r26, lo8(data_start)    ; X writes the RAM
        ldi     r27, hi8(data_start)
        ldi     r18, hi8(data_end)
        rjmp    2f
1:      lpm     r0, Z+
        st      X+, r0
2:      cpi     r26, lo8(data_end)
        cpc     r27, r18
        brne    1b
        ldi     r18, hi8(bss_end)
        rjmp    4f
3:      st      X+, r1
4:      cpi     r26, lo8(bss_end)
        cpc     r27, r18
        brne    3b
        call    main
        cli                             ; no interrupt can come, so this is the end
5:      rjmp    5b
