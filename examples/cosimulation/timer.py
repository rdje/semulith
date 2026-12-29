#!/usr/bin/env python3
"""A whole simulator with one design in it, to look at and to change.

It speaks the messages of the book's chapter "A design beside a model", and its design is the timer of that chapter:

  semulith board run PROGRAM --board clockboard-lab-v0 --design timer@0x60000000:12 --simulator "python3 examples/cosimulation/timer.py"

A design of your own is another class with `INPUTS`, `OUTPUTS`, `shown` and `rises`, and its name in `DESIGNS`. This simulator is a small one: a design
does something only when its clock rises, and it knows no x at its inputs.
"""
import sys


class Timer:
    INPUTS = {"clk": 1, "rst_n": 1, "req": 1, "we": 1, "addr": 2, "wdata": 32}
    OUTPUTS = {"ready": 1, "rdata": 32, "irq": 1}

    def __init__(self):
        self.has_levels = False         # before the first reset no register has one

    def shown(self):
        """What the outputs are now. None is x."""
        if not self.has_levels:
            return {"ready": None, "rdata": None, "irq": None}
        return {"ready": self.ready, "rdata": self.rdata, "irq": self.hit & self.interrupts}

    def rises(self, pins):
        """The clock rises, and `pins` has the number at each input."""
        if not pins["rst_n"]:
            self.has_levels = True
            self.count, self.compare, self.counts, self.interrupts, self.hit = 0, 0xFFFF_FFFF, 0, 0, 0
            self.ready, self.rdata = 0, 0
            return
        if not self.has_levels:
            return
        taken = pins["req"] and not self.ready
        address = pins["addr"] if taken else None
        writes, data = taken and pins["we"], pins["wdata"]
        registers = [self.count, self.compare, self.interrupts << 1 | self.counts, self.hit]
        self.rdata = registers[address] if taken and not writes else 0
        self.ready = int(bool(taken))
        count = (self.count + self.counts) & 0xFFFF_FFFF
        match = self.counts and count == self.compare and not (writes and address == 0)
        if writes and address == 0:
            count = data
        elif writes and address == 1:
            self.compare = data
        elif writes and address == 2:
            self.counts, self.interrupts = data & 1, data >> 1 & 1
        elif writes and address == 3 and data & 1:
            self.hit = 0
        self.count = count
        if match:
            self.hit = 1


DESIGNS = {"timer": Timer}


class Refused(Exception):
    """A code of the chapter, and a text for people."""


class Simulator:
    def __init__(self):
        self.design = None
        self.now = 0
        self.pins = {}                  # the inputs, as numbers
        self.planned = {}               # what is set at which time
        self.told = {}                  # what was said last of each output

    def bits(self, name):
        """The output `name` as the messages have it."""
        number, width = self.design.shown()[name], self.design.OUTPUTS[name]
        return "x" * width if number is None else f"{number:0{width}b}"

    def answer(self, words):
        """The lines of the answer to one request, but for what follows the last `ok`."""
        if words == ["hello", "0"]:
            return ["ok 0 timer.py 1"]
        if words[0] == "hello":
            raise Refused("version", "only 0")
        if words[0] == "open" and len(words) == 2 and not self.design:
            if words[1] not in DESIGNS:
                raise Refused("name", f"there is no design {words[1]}")
            self.design = DESIGNS[words[1]]()
            self.pins = dict.fromkeys(self.design.INPUTS, 0)
            ways = (("in", self.design.INPUTS), ("out", self.design.OUTPUTS))
            return [f"port {name} {way} {width}" for way, ports in ways for name, width in ports.items()] + ["ok"]
        if words[0] == "set" and len(words) > 2 and self.design:
            time = int(words[1])
            if time < max([self.now, *self.planned]):
                raise Refused("past", words[1])
            for word in words[2:]:
                name, _, value = word.partition("=")
                if name not in self.design.INPUTS:
                    raise Refused("direction" if name in self.design.OUTPUTS else "name", name)
                if len(value) != self.design.INPUTS[name]:
                    raise Refused("width", word)
                if set(value) - {"0", "1"}:
                    raise Refused("state", word)
                self.planned.setdefault(time, {})[name] = int(value, 2)
            return ["ok"]
        if words[0] == "run" and len(words) == 2 and self.design:
            return self.run(int(words[1]))
        if words[0] == "get" and len(words) > 1 and self.design:
            for name in words[1:]:
                if name not in self.design.OUTPUTS:
                    raise Refused("name", name)
            return [f"value {name} {self.bits(name)}" for name in words[1:]] + [f"ok now {self.now}"]
        raise Refused("syntax", " ".join(words))

    def run(self, until):
        if until < self.now:
            raise Refused("past", str(until))
        lines = []
        # The first run tells every output, whether something is set at that time or not.
        times = {time for time in self.planned if time <= until} | (set() if self.told else {self.now})
        for time in sorted(times):
            was_high = self.pins["clk"]
            self.pins.update(self.planned.pop(time, {}))
            if self.pins["clk"] and not was_high:
                self.design.rises(self.pins)
            for name in self.design.OUTPUTS:
                if self.told.get(name) != self.bits(name):
                    self.told[name] = self.bits(name)
                    lines.append(f"change {time} {name} {self.told[name]}")
        self.now = until
        return [*lines, f"ok now {until} next {min(self.planned, default='none')}"]


def main():
    simulator, is_broken = Simulator(), False
    for line in sys.stdin:
        words = line.split()
        if words == ["bye"]:
            print("ok", flush=True)
            return 0
        try:
            if is_broken or not words:
                raise Refused("syntax", "only bye")
            answer = simulator.answer(words)
        except Refused as why:
            is_broken, answer = True, ["error " + " ".join(why.args)]
        except ValueError:
            is_broken, answer = True, ["error syntax a time is a decimal number"]
        print("\n".join(answer), flush=True)
    return 1                            # nobody has said bye


if __name__ == "__main__":
    sys.exit(main())
