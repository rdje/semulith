#!/usr/bin/env python3
"""Run the guests of `hazard3-lab-v0` on the two reference simulators and compare them with their records (MCU-RP2350.1).

It is scripts/run_e31_smoke.py with this unit's settings: read there how it compares, and what a finding is.

usage: run_hazard3_smoke.py [GUEST …]     exit: 0 all as recorded, 1 a finding, 2 it cannot run
"""
import sys

import run_e31_smoke as smoke

SPIKE = ("--isa=rv32imac_zba_zbb_zbs_zbkb_zcb_zcmp_zicntr", "--priv=mu", "--pmpregions=8", "--pmpgranularity=32")
OWN = "the simulators do not have the core's own instructions (RP2350-DS §3.8.6.4)"
LISTS = "Sail 0.14 does not have Zcmp"
VALUES = "D-REGISTERS: what this chip's registers hold is its own, and so is what they keep"
OTHERS = "D-NO-TIME-CSR, D-NOT-YET: the simulators have a time register, and Spike has breakpoints"
COUNTS = "D-COUNTERS: the chip's counters stand still after a reset, and those of the simulators run"
ORDER = "D-PMP: the rights R and X of a region have changed places in this chip (erratum RP2350-E6); pmp-span has what does not depend on it"
WHOLE = "D-PMP: here the fetch of one instruction is one access; in the simulators each half is"
PARTS = "the core's own interrupt controller, pmpcfgm0 and msleep: neither simulator has them, and the second reading alone judges these guests"
APART = {("fields", "sail"): OWN, ("fields", "spike"): OWN,
         **{(guest, "sail"): LISTS for guest in ("zc-moves", "zc-lists", "zc-return", "zc-faults", "mix-lists")},
         ("csr-own", "sail"): VALUES, ("csr-own", "spike"): VALUES, ("csr-absent", "sail"): OTHERS, ("csr-absent", "spike"): OTHERS,
         **{(guest, who): COUNTS for guest in ("csr-counters", "mode-counters") for who in ("sail", "spike")},
         **{(guest, who): ORDER for guest in ("pmp-user", "pmp-locked") for who in ("sail", "spike")},
         ("pmp-split", "sail"): WHOLE, ("pmp-split", "spike"): WHOLE,
         **{(guest, who): PARTS for guest in ("irq-arrays", "irq-order", "irq-nested", "irq-user", "irq-mix", "pmp-machine") for who in ("sail", "spike")}}
HALF = "Spike's log does not have what a refused instruction wrote before it was refused; the instructions behind it show that the register has it"
DIFFERENCES = {("zc-faults", "spike"): {"cm.pop 6, 0": HALF, "cm.popretz 6, 0": HALF},
               ("mix-lists", "spike"): {"cm.pop 7, 0": HALF, "cm.popretz 7, 3": HALF, **{f"csrrs {read}, x0": COUNTS for read in ("x10, instret", "x11, instret", "x14, instret", "x17, cycle", "x19, minstret")}}}
HAZARD3 = smoke.Comparison("run_hazard3_smoke", "hazard3-lab-v0", SPIKE, DIFFERENCES, APART, "always")

if __name__ == "__main__":
    sys.exit(smoke.main(sys.argv[1:], HAZARD3))
