# Say "Hi!" on the serial port of virtboard-lab-v0, and end with "passed".
    lui  x5, 0x10000        # the serial port is at 0x1000_0000
    addi x6, x0, 3
    sb   x6, 3, x5          # eight bits for each character
    addi x6, x0, 1
    sb   x6, 2, x5          # the port keeps up to 16 characters until they are sent
    addi x6, x0, 0x48       # H
    sb   x6, 0, x5
    addi x6, x0, 0x69       # i
    sb   x6, 0, x5
    addi x6, x0, 0x21       # !
    sb   x6, 0, x5
    addi x6, x0, 0x0a       # a new line
    sb   x6, 0, x5
    lui  x5, 0x100          # the test device is at 0x0010_0000
    lui  x6, 0x5
    addi x6, x6, 0x555
    sw   x6, 0, x5          # 0x5555 means: passed
end:
    jal  x0, end
