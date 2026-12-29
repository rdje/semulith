# A program for the device of adder.sv: it lets the device add 30 and 35, and writes the character with that number, an A.
#
#   python3 scripts/run_on_board.py examples/cosimulation/adder.s --board clockboard-lab-v0 --steps 1000 \
#     --design adder@0x60000000 --simulator "nexsim cosim examples/cosimulation/adder.sv"

        lui x5, 0x60000         # the device
        addi x6, x0, 30
        sw x6, 0, x5            # a
        addi x6, x0, 35
        sw x6, 4, x5            # b
        lw x7, x5, 8            # a + b
        lui x16, 0x10000        # the serial port
        addi x6, x0, 3
        sb x6, 3, x16           # 8 data bits
        addi x6, x0, 1
        sb x6, 2, x16           # its queues are on
        sb x7, 0, x16           # the character
        addi x6, x0, 10
        sb x6, 0, x16           # the end of the line
        lui x10, 0x100          # the test device
        lui x14, 5
        addi x14, x14, 0x555
        sw x14, 0, x10          # passed
end:    jal x0, end
