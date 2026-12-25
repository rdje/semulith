# The method: a board from a machine's description

**1. Start from a consumer.** archogen generates operating systems and describes the machine it generates for. The board was
made from that description, so the question "does the program run" has an owner outside this project.

**2. Dossier each device first.** The three devices were each written down from their source, predicted, modelled and checked before any board
composed them. Each lists the points its source leaves open: 16, 6 and 3.

**3. Answer every open point once.** The board gives exactly one decision for each of the 23. `BOARD-VERDICT` refuses a point without an answer, and
a point with two.

**4. Extend the processor's contract once.** The first board has no source of interrupts outside the hart, and until version 5 the contract allowed none. Version 6
lets a board hand the hart its interrupt levels and its time between two steps, and this board is the first to use it.

**5. Give the machine one clock.** One step of the hart is one tick of `mtime`, and the serial line runs on that clock too. So two runs of one
program are the same, tick for tick, and no host time reaches a program. A tick says nothing about how long a program takes on hardware.

**6. Run what already existed.** 203 of the laboratory's 210 programs run on the board, and after each step the two processors agree in
every register and CSR. Five of them look at the timer's interrupt, which is pending here from the start, so they run with the timer set to a time
that never comes. Of the other seven, six inject faults that no board has. The last checks that nothing answers at the address where this board has `mtime`.

**7. Probe it as a driver would.** Five programs find the devices and use them, with every answer written down before the first run
([The firmware probes](the-probes.md)). They found one fault in the board, and it was repaired.

**8. Let the gate say what is missing.** `board-gate.sexp` names the tests that hold the board and who owns what is open, and the report measures the rest from
the board's records. Its first run found two rules of the serial port that the model kept in part, which the list of this board's gaps had not named. Both are kept whole now.

**9. Have it read by others.** Two readers who had not written the board compared it with its sources (`P5-BOARD.20` b). One read the three devices and found
five rules of the serial port that the model broke under checks that passed (`P5-BOARD.22`). The other read the board as a whole. No answer of the
board was wrong, but the test of step 6 set the timer without saying so, atomic operations on the timer block had not been named as a departure from
its manual, and five sentences here were not true.
