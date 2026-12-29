"""How long a check waits for a program that it has started (XTASK.34).

These waits exist only so that a program which never ends cannot hold a gate for ever. They judge no speed: a computer that does many things at
once can need a hundred times as long for the same work. So the wait is long. Where a control looks for an endless loop, the loop is found by the
processor time that it uses, which other programs do not change.
"""
from __future__ import annotations

import resource
import signal

HANG = 1800  # seconds on the clock


def processor_time(seconds: int):
    """For `preexec_fn`: the program, and each one that it starts, is ended after so many seconds of processor time."""
    return lambda: resource.setrlimit(resource.RLIMIT_CPU, (seconds, seconds + 5))


def used_it_up(status: int) -> bool:
    """Whether a program, or the shell around it, ended because of `processor_time`."""
    return status in {-signal.SIGXCPU, 128 + signal.SIGXCPU}
