# A program that uses the timer of the book's chapter "A design beside a model", and sleeps until its interrupt, five times.
# Each time it writes the low digit of COUNT as a letter: a is 0, p is 15. The chapter "Co-simulation: a design on a board" explains it.
#
#   python3 scripts/run_on_board.py examples/cosimulation/ticker.s --board clockboard-lab-v0 --steps 100000 --design timer@0x60000000:12
#
# Operands stand as the project's assembler wants them: lw rd, base, offset and sw rs, offset, base.

        lui x5, 0x60000         # the timer
        lui x7, 0xc000          # the interrupt controller
        lui x9, 0xc200          # its claims
        lui x16, 0x10000        # the serial port
        addi x6, x0, 3
        sb x6, 3, x16           # 8 data bits
        addi x6, x0, 1
        sb x6, 2, x16           # its queues are on
        sw x6, 48, x7           # source 12 has the priority 1
        lui x8, 0xc002
        lui x6, 1
        sw x6, 0, x8            # and is on for machine mode
        addi x6, x6, -2048
        csrrs x0, mie, x6       # the external interrupt can wake the processor; mstatus.MIE stays 0, so there is no trap
        addi x6, x0, 100
        sw x6, 4, x5            # COMPARE is 100
        addi x6, x0, 3
        sw x6, 8, x5            # CTRL: it counts, and it interrupts
        addi x20, x0, 5         # five times
again:  wfi                     # the processor sleeps, and the board goes on
        lw x10, x9, 4           # the claim: it is source 12
        lw x11, x5, 0           # COUNT
        addi x12, x11, 100
        sw x12, 4, x5           # COMPARE is 100 more
        addi x6, x0, 1
        sw x6, 12, x5           # STATUS: the hit is over, and the line falls
        sw x10, 4, x9           # the claim is done
        andi x13, x11, 15
        addi x13, x13, 97
        sb x13, 0, x16          # the letter
        addi x20, x20, -1
        bne x20, x0, again
        addi x13, x0, 10
        sb x13, 0, x16          # the end of the line
        lui x10, 0x100          # the test device
        lui x14, 5
        addi x14, x14, 0x555
        sw x14, 0, x10          # the program has passed, and the run ends
end:    jal x0, end
