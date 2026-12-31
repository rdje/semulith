#!/usr/bin/env python3
"""How many file events does a command cause below a folder, and where? (macOS; XTASK.36)

  python3 -B scripts/file_events.py [--below target] [--places 25] -- COMMAND...
  python3 -B scripts/file_events.py [--below target] --seconds 600        (whatever runs meanwhile)

macOS keeps such an event for every file that is made, changed or removed, and its `fseventsd` can hold them in memory for
long. Counting needs no privilege: this asks the same service for its events, as any program may. A name that differs from
run to run is shown as `*`, so that the thousand folders of one test add up.
"""
import argparse
from collections import Counter
import ctypes
from pathlib import Path
import re
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parent.parent
SINCE_NOW, FILE_EVENTS = 0xFFFFFFFFFFFFFFFF, 0x10
LOST = 0x1 | 0x2 | 0x4  # must scan again, dropped by the user's side, dropped by the kernel
UTF8 = 0x08000100
VARYING = re.compile(r"(?<=[-_.])(?=\w*\d)\w{6,}$|^tmp\w{8}$|(?<=[-_])\w{8}$|(?<=[.-])\d[\d.-]*$")


def place(path, parts=3):
    """The first folders of a path, without the names that differ from run to run."""
    folders = path.split("/")
    seen = "/".join([folders[0], *(VARYING.sub("*", part) for part in folders[1:parts])])
    return seen + " (.git)" if ".git" in folders[parts:] else seen


class Counting:
    """The events below a folder while the context is open."""

    def __init__(self, folder):
        self.folder, self.places, self.total, self.lost = str(Path(folder).resolve()), Counter(), 0, 0

    def __enter__(self):
        void, size = ctypes.c_void_p, ctypes.c_size_t
        self.core = core = ctypes.CDLL("/System/Library/Frameworks/CoreServices.framework/CoreServices")
        self.queue_of = queues = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
        got = ctypes.CFUNCTYPE(None, void, void, size, ctypes.POINTER(ctypes.c_char_p), ctypes.POINTER(ctypes.c_uint32), void)
        for library, name, result, arguments in (
                (core, "CFStringCreateWithCString", void, [void, ctypes.c_char_p, ctypes.c_uint32]),
                (core, "CFArrayCreate", void, [void, ctypes.POINTER(void), ctypes.c_long, void]),
                (core, "FSEventStreamCreate", void, [void, got, void, void, ctypes.c_uint64, ctypes.c_double, ctypes.c_uint32]),
                (core, "FSEventStreamSetDispatchQueue", None, [void, void]), (core, "FSEventStreamStart", ctypes.c_bool, [void]),
                (core, "FSEventStreamFlushSync", None, [void]), (core, "FSEventStreamStop", None, [void]),
                (core, "FSEventStreamInvalidate", None, [void]), (core, "FSEventStreamRelease", None, [void]),
                (queues, "dispatch_queue_create", void, [ctypes.c_char_p, void])):
            function = getattr(library, name)
            function.restype, function.argtypes = result, arguments
        self.got = got(self.receive)  # kept: the service calls it from its own thread
        name = void(core.CFStringCreateWithCString(None, self.folder.encode(), UTF8))
        self.stream = core.FSEventStreamCreate(None, self.got, None, core.CFArrayCreate(None, ctypes.byref(name), 1, None),
                                               SINCE_NOW, 0.5, FILE_EVENTS)
        core.FSEventStreamSetDispatchQueue(self.stream, queues.dispatch_queue_create(b"file-events", None))
        if not core.FSEventStreamStart(self.stream):
            raise OSError(f"macOS gives no events for {self.folder}")
        time.sleep(1)  # what happened just before is reported late
        self.places, self.total, self.lost = Counter(), 0, 0
        return self

    def receive(self, _stream, _info, count, paths, flags, _ids):
        self.total += count
        for index in range(count):
            self.lost += bool(flags[index] & LOST)
            self.places[place(paths[index].decode("utf-8", "replace")[len(self.folder) + 1:])] += 1

    def __exit__(self, *_error):
        time.sleep(1)
        self.core.FSEventStreamFlushSync(self.stream)
        self.core.FSEventStreamStop(self.stream)
        self.core.FSEventStreamInvalidate(self.stream)
        self.core.FSEventStreamRelease(self.stream)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--below", default="target", help="the folder to watch, from the project's root (target)")
    parser.add_argument("--places", type=int, default=25, help="how many places to print (25)")
    parser.add_argument("--seconds", type=float, help="count for so long instead of during a command")
    parser.add_argument("command", nargs="*")
    args = parser.parse_args()
    if bool(args.command) == (args.seconds is not None):
        parser.error("name a command after `--`, or give --seconds")
    if sys.platform != "darwin":
        print("FILE-EVENTS: skipped, only macOS has this service")
        return 0
    began, status = time.monotonic(), 0
    with Counting(ROOT / args.below) as counting:
        if args.command:
            status = subprocess.run(args.command, cwd=ROOT, check=False).returncode
        else:
            time.sleep(args.seconds)
    print(f"FILE-EVENTS: {counting.total} below {args.below} in {time.monotonic() - began:.0f} s"
          + (f"; {counting.lost} notice(s) of lost events, so there were more" if counting.lost else ""))
    for name, count in counting.places.most_common(args.places):
        print(f"{count:9} {name}")
    return status


if __name__ == "__main__":
    raise SystemExit(main())
