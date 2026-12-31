# Code that writes the next instruction and runs it: FENCE.I makes the store visible to the fetch. FENCE in several forms.
auipc x1, 0
lui x2, 0x2a00
addi x2, x2, 659
sw x2, 32, x1
fence 0, 15, 15, x0, x0
fence 0, 3, 3, x0, x0
fence 8, 3, 3, x0, x0
fence.i
addi x5, x0, 1            # replaced by addi x5, x0, 42
addi x6, x5, 0
done:
jal x0, done
