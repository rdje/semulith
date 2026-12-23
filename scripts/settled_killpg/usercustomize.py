"""Ask again when macOS refuses to signal a group that is already gone (XTASK.26).

The capture collector reaps its child, then signals the child's group. On a loaded macOS host that signal can answer EPERM for a
moment instead of ESRCH, and `matched_gpr_collector._stop_group` then reports a finished run as unavailable. The probes judge the
collector, not the host, so in a probe and in every Python it starts `os.killpg` asks again for up to SECONDS; an EPERM that stays is
raised as before. The collector's own repair waits for a contract window, since 42 evidence manifests pin it (P4-SYSTEM.24).

A probe imports `settle_killpg`, which runs this file and puts its directory on PYTHONPATH. Python imports `usercustomize` at start-up,
after the host's own `sitecustomize`, which this name therefore does not shadow; `python -I` ignores it, so the collector's own launcher
and what it runs are untouched.
"""
import os
import time

SECONDS = 5.0


def ask_again(killpg, seconds=SECONDS):
    def settled(group, number):
        deadline = time.monotonic() + seconds
        while True:
            try:
                return killpg(group, number)
            except PermissionError:
                if time.monotonic() >= deadline:
                    raise
                time.sleep(0.01)

    settled.asks_again = True
    return settled


if not getattr(os.killpg, "asks_again", False):
    os.killpg = ask_again(os.killpg)
