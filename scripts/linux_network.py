#!/usr/bin/env python3
"""The other machine on the network of a modelled board (P7-COMPUTER.4; systems/<id>/system.sexp, `network`).

`semulith board run --other-machine "python3 scripts/linux_network.py --system ID"` starts it, and `scripts/linux_system.py --run ID` does that. It gives the
machine an address and a file, and then asks it for files: for all of them at once, and for one that does not exist. On the way it loses packets on purpose.
It is written from the protocols' own documents, and shares no line with the model:

  Ethernet  RFC 894     ARP   RFC 826               IPv4  RFC 791, its sum RFC 1071       ICMP  RFC 792
  UDP       RFC 768     DHCP  RFC 2131, RFC 2132    TCP   RFC 9293, RFC 5681, RFC 6298    HTTP  RFC 9112

**Every packet that the machine sends is checked**: its lengths, its sums, its addresses, and in a connection that it keeps to the window, confirms only what
was sent, and says the same bytes when it says something again. What is wrong is told at the end of the run, and the exit status is 1.

All times are the machine's, 10,000,000 ticks a second, so its answers are the same however fast this host is. The line has 100 megabits a second.

  python3 scripts/linux_network.py --pcap RECORDING FILE    a recording (`--network-record`) as a file for tcpdump or Wireshark
  python3 scripts/linux_network.py --self-test
"""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
from pathlib import Path
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from linux_work import WORDS, numbers  # noqa: E402

SECOND = 10_000_000             # ticks
WIRE = 1_000                    # ticks from one end to the other, at least (the board's WIRE_TICKS)
MAC = bytes.fromhex("0253454d4cfe")
EVERYBODY = b"\xff" * 6
MSS, WINDOW = 1460, 65535       # bytes in one segment, and what this side has room for
FIN, SYN, RST, PSH, ACK = 1, 2, 4, 8, 16


def text(name: str, lines: int) -> bytes:
    """A file by its name and its number of lines. Every line has its own number, so none can stand for another."""
    n = numbers(int.from_bytes(hashlib.sha256(name.encode()).digest()[:4], "big") >> 1)
    return "".join(f"{i:07} {WORDS[next(n) % len(WORDS)]} {WORDS[next(n) % len(WORDS)]} {next(n) % 1_000_000:06}\n" for i in range(lines)).encode()


def complement(data: bytes) -> int:
    """RFC 1071: the ones' complement of the ones' complement sum. Over data that holds its own sum it is 0."""
    data += b"\0" * (len(data) % 2)
    s = sum(struct.unpack(f">{len(data) // 2}H", data))
    while s >> 16:
        s = (s & 0xFFFF) + (s >> 16)
    return ~s & 0xFFFF


def apart(a: int, b: int) -> int:
    """How far the sequence number a is after b, on a circle of 2^32."""
    return (a - b + 2**31) % 2**32 - 2**31


def four(address: str) -> bytes:
    return bytes(int(part) for part in address.split("."))


class Link:
    """One TCP connection. Places are counted from the first sequence number: 0 is the SYN, 1 the first byte, and the FIN has the place after the last."""

    def __init__(self, other: "Other", port: int, theirs: int, name: str = ""):
        self.other, self.port, self.theirs, self.name = other, port, theirs, name
        self.first = other.now // 40 % 2**32                    # RFC 9293, 3.4.1: a clock of 4 microseconds
        self.said, self.closing = b"", False
        self.una = self.nxt = self.top = 0                      # confirmed, next to send, and sent, up to here
        self.window, self.may, self.slow = MSS, 3 * MSS, 2**30  # their room; RFC 5681: cwnd and ssthresh
        self.again, self.recover = 0, None
        self.wait, self.mean, self.spread = SECOND, None, 0     # RFC 6298
        self.timer = self.timed = None
        self.irs = self.end = None                              # their first number, and the place of their FIN
        self.got, self.heard, self.early = 0, bytearray(), {}
        self.lose, self.lost = "", None                        # which segment of a file is lost on purpose, and its place

    def unlucky(self, whole: bytes, end: int) -> bool:
        """Is a segment that ends at the place `end` the one to be lost? `whole`: this direction's bytes so far, an HTTP answer."""
        begins = whole.find(b"\r\n\r\n") + 5
        long = len(self.other.files.get(self.name, b""))
        return bool(self.lose) and self.lost is None and begins >= 5 and end >= begins + (long // 2 if self.lose == "middle" else long)

    # what this side sends
    def segment(self, at: int, room: int = MSS) -> int:
        """Send what stands at the place `at`; how much it was."""
        data = b"" if at == 0 else self.said[at - 1:at - 1 + min(room, MSS)]
        fin = self.closing and at > 0 and at + len(data) == 1 + len(self.said)
        long = len(data) + fin + (at == 0)
        if not long:
            return 0
        if at + long > self.top:
            self.timed = self.timed or (at + long, self.other.now)
            self.top = at + long
        else:
            self.timed = None                                   # RFC 6298, 3: no time is taken from what was sent twice
        self.timer = self.timer or self.other.now + self.wait
        if self.port == 80 and data and self.unlucky(self.said, at + len(data)):
            self.lost = at
            self.other.seen["packets lost on purpose"] += 1
        else:
            self.out(at, (SYN if at == 0 else 0) | (FIN if fin else 0) | (PSH if data and at + len(data) == 1 + len(self.said) else 0), data)
        return long

    def out(self, at: int, flags: int, data: bytes = b"") -> None:
        options = struct.pack(">BBH", 2, 4, MSS) if flags & SYN else b""
        self.other.tcp_out(self, struct.pack(">HHIIBBHHH", self.port, self.theirs, (self.first + at) % 2**32, 0 if self.irs is None else (self.irs + self.got) % 2**32,
                                             (5 + len(options) // 4) << 4, flags | (0 if self.irs is None else ACK), WINDOW, 0, 0) + options + data)

    def push(self) -> None:
        """Send what may go: no more under way than they have room for, and than RFC 5681 allows."""
        end = 1 + len(self.said) + self.closing
        while self.una > 0 and self.nxt < end:
            room = self.una + min(self.may, self.window) - self.nxt
            if room < min(MSS, end - self.nxt):                 # RFC 9293, 3.8.6.2.1: a whole segment, or all that is left
                self.timer = self.timer or self.other.now + self.wait
                break
            self.nxt += self.segment(self.nxt, room)

    def late(self) -> None:
        """The timer ran out (RFC 6298, 5; and RFC 9293, 3.8.6.1, when they have no room)."""
        self.timer, self.wait = None, min(2 * self.wait, 60 * SECOND)
        if self.una < self.top:
            self.slow, self.may, self.recover, self.nxt = max((self.top - self.una) // 2, 2 * MSS), MSS, None, self.una
            self.nxt += self.segment(self.una)
        else:
            self.nxt += self.segment(self.nxt, 1)

    # what the machine sends
    def take(self, seq: int, ack: int, flags: int, window: int, data: bytes) -> None:
        fault = self.other.fault
        if flags & RST:
            fault(f"the machine broke off the connection {self.name or self.theirs}")
            self.timer, self.end = None, self.got
            return
        if flags & SYN:
            if self.irs is None:
                self.irs, self.got = seq, 1
            elif seq != self.irs:
                fault("a connection starts twice with different numbers")
        if self.irs is None or not flags & (ACK | SYN):
            fault("a segment without a connection")
            return
        at = self.got + apart(seq + bool(flags & SYN), (self.irs + self.got) % 2**32)
        if flags & ACK:
            self.confirmed(ack, window, bool(data or flags & (SYN | FIN)))
        if flags & SYN and not flags & ACK:
            self.segment(0)
            self.nxt = 1
        elif data or flags & (FIN | SYN):
            self.keep(at, data, bool(flags & FIN))
        self.other.said(self)
        self.push()

    def keep(self, at: int, data: bytes, fin: bool) -> None:
        end, other = at + len(data), self.other
        if len(data) > MSS:
            other.fault(f"a segment of {len(data)} bytes, and {MSS} are the most")
        if end > self.got + WINDOW:
            other.fault("the machine sent more than there was room for")
        if self.port != 80 and data and self.unlucky(self.heard + data if at == 1 else self.heard, end):
            self.lost = at
            other.seen["packets lost on purpose"] += 1
            return
        if self.lost is not None and self.port != 80 and at <= self.lost < end:
            other.seen["lost packets that came again"] += 1
            self.lose, self.lost = "", None
        if at >= 1:
            known = self.heard[at - 1:end - 1]
            if known != data[:len(known)]:
                other.fault("the machine said something again, with other bytes")
        if fin and self.end not in (None, end):
            other.fault("the machine ended a connection at two places")
        if fin:
            self.end = end
        if len(data) > len(self.early.get(at, b"")):
            self.early[at] = data
        while (piece := min((p for p in self.early if p <= self.got), default=None)) is not None:
            new = self.early.pop(piece)[self.got - piece:]
            self.heard += new
            self.got += len(new)
        if self.end == self.got:
            self.got += 1
        self.out(self.top, 0)

    def confirmed(self, ack: int, window: int, more: bool) -> None:
        now, to = self.other.now, self.una + apart(ack, (self.first + self.una) % 2**32)
        if to > self.top:
            self.other.fault("the machine confirms what was never sent")
            return
        if to > self.una:
            if self.lost is not None and self.port == 80 and to > self.lost:
                self.other.seen["lost packets that came again"] += 1
                self.lose, self.lost = "", None
            if self.timed and to >= self.timed[0]:              # RFC 6298, 2
                took = now - self.timed[1]
                self.spread = took // 2 if self.mean is None else (3 * self.spread + abs(self.mean - took)) // 4
                self.mean = took if self.mean is None else (7 * self.mean + took) // 8
                self.timed = None
            if self.mean is not None:
                self.wait = max(self.mean + max(WIRE, 4 * self.spread), SECOND)
            self.una, self.nxt, self.again = to, max(self.nxt, to), 0
            self.timer = now + self.wait if to < self.top else None
            if self.recover is not None and to < self.recover:
                self.segment(to)                                # RFC 6582: the next one is missing too
            elif self.recover is not None:
                self.may, self.recover = self.slow, None
            else:
                self.may += MSS if self.may < self.slow else max(1, MSS * MSS // self.may)
        elif to == self.una < self.top and not more and window == self.window:
            self.again += 1                                     # RFC 5681, 3.2: three times the same, and the packet was lost
            if self.again == 3 and self.recover is None:
                self.slow, self.recover = max((self.top - self.una) // 2, 2 * MSS), self.top
                self.may = self.slow + 3 * MSS
                self.segment(self.una)
            elif self.again > 3:
                self.may += MSS
        if window > self.window and self.una == self.top:
            self.timer = None
        self.window = window

    def over(self) -> bool:
        return self.end is not None and self.got > self.end and self.closing and self.una == 2 + len(self.said)


class Other:
    """The other machine. `plan`: address, machine (its address), gives and asks (name, path, lines, sha256, loses), missing (a name)."""

    def __init__(self, plan: dict):
        self.plan, self.now, self.free, self.packets = plan, 0, 0, []
        self.faults, self.seen = [], Counter()
        self.address, self.machine = four(plan["address"]), four(plan["machine"])
        self.hardware = self.exchange = None
        self.links, self.asking, self.told, self.number = {}, {}, None, 0
        self.files = {f["name"]: text(f["name"], f["lines"]) for f in plan["gives"] + plan["asks"]}
        self.whole, self.given, self.refused, self.leased = set(), set(), False, False

    def fault(self, words: str) -> None:
        self.faults.append(f"at {self.now}: {words}")

    # Ethernet, ARP, IPv4
    def out(self, to: bytes, kind: int, body: bytes) -> None:
        frame = (to + MAC + struct.pack(">H", kind) + body).ljust(60, b"\0")
        self.free = max(self.free, self.now) + (len(frame) + 24) * 4 // 5 + 1       # with its sum, its preamble and the gap after it
        self.packets.append((self.free + WIRE, frame))

    def packet(self, frame: bytes) -> None:
        self.seen["packets checked"] += 1
        to, source, kind, body = frame[:6], frame[6:12], int.from_bytes(frame[12:14], "big"), frame[14:]
        self.hardware = self.hardware or source
        if source != self.hardware or source[0] & 1:
            self.fault(f"a packet from {source.hex(':')}, which is not the machine's address")
        if to != MAC and not to[0] & 1:
            self.fault(f"a packet for {to.hex(':')}, and nobody has that address")
        {0x0800: self.ip, 0x0806: self.arp, 0x86DD: self.six}.get(kind, lambda _: self.fault(f"a packet of the unknown kind {kind:#06x}"))(body)

    def arp(self, body: bytes) -> None:
        if len(body) < 28 or body[:6] != bytes.fromhex("000108000604"):
            return self.fault("an ARP packet that is not about IPv4 on Ethernet")
        what, theirs, address, _, wanted = struct.unpack(">H6s4s6s4s", body[6:28])
        if theirs != self.hardware or what not in (1, 2):
            return self.fault("an ARP packet with a wrong sender or a wrong kind")
        if what == 1 and wanted == self.address:
            self.out(theirs, 0x0806, bytes.fromhex("0001080006040002") + MAC + self.address + theirs + address)
        if what == 2 and address == self.machine and self.told is not None and not self.asking:
            self.ask()
        return None

    def ip(self, body: bytes) -> None:
        if len(body) < 20 or body[0] >> 4 != 4 or not 20 <= (head := 4 * (body[0] & 15)) <= (long := int.from_bytes(body[2:4], "big")) <= len(body):
            return self.fault("an IPv4 packet with wrong lengths")
        if complement(body[:head]):
            return self.fault("an IPv4 packet with a wrong sum")
        if any(body[long:]) or not body[8] or int.from_bytes(body[6:8], "big") & 0x3FFF:
            return self.fault("an IPv4 packet with something after its end, without time to live, or in parts")
        source, to, data = body[12:16], body[16:20], body[head:long]
        if to not in (self.address, b"\xff" * 4) and to[0] >> 4 != 14:
            return self.fault(f"an IPv4 packet for {'.'.join(map(str, to))}, and nobody has that address")
        if source != (self.machine if self.leased else bytes(4)):
            return self.fault(f"an IPv4 packet from {'.'.join(map(str, source))}, which is not the machine's address")
        ghost = source + to + struct.pack(">BBH", 0, body[9], len(data))
        take = {1: self.icmp, 2: self.group, 6: self.tcp, 17: self.udp}.get(body[9])
        return take(source, data, ghost) if take else self.fault(f"an IPv4 packet with the unknown protocol {body[9]}")

    def ip_out(self, to: bytes, protocol: int, data: bytes, hardware: bytes | None = None) -> None:
        self.number += 1
        head = struct.pack(">BBHHHBBH4s4s", 0x45, 0, 20 + len(data), self.number % 65536, 0x4000, 64, protocol, 0, self.address, to)
        self.out(hardware or self.hardware, 0x0800, head[:10] + struct.pack(">H", complement(head)) + head[12:] + data)

    def six(self, body: bytes) -> None:
        """RFC 8200, RFC 4443: a machine that looks for neighbours. Nobody here speaks it, but what it sends has to be right."""
        long = int.from_bytes(body[4:6], "big") if len(body) >= 40 else -1
        if long < 0 or body[0] >> 4 != 6 or 40 + long != len(body):
            return self.fault("an IPv6 packet with wrong lengths")
        kind, data = body[6], body[40:]
        if kind == 0:
            kind, data = data[0], data[8 + 8 * data[1]:]
        if kind != 58 or complement(body[8:40] + struct.pack(">IHBB", len(data), 0, 0, 58) + data):
            return self.fault("an IPv6 packet with a wrong sum, or that asks for more than neighbours")
        self.seen["packets of IPv6, not answered"] += 1
        return None

    def group(self, source: bytes, data: bytes, ghost: bytes) -> None:
        if complement(data):
            self.fault("an IGMP packet with a wrong sum")

    def icmp(self, source: bytes, data: bytes, ghost: bytes) -> None:
        if len(data) < 8 or complement(data):
            return self.fault("an ICMP packet with a wrong sum")
        if data[:2] != b"\x08\x00":
            return self.fault(f"an ICMP packet of the kind {data[0]}, {data[1]}")
        self.seen["echoes"] += 1
        back = b"\0\0\0\0" + data[4:]
        return self.ip_out(source, 1, back[:2] + struct.pack(">H", complement(back)) + back[4:])

    # UDP and DHCP
    def udp(self, source: bytes, data: bytes, ghost: bytes) -> None:
        if len(data) < 8 or int.from_bytes(data[4:6], "big") != len(data) or data[6:8] != b"\0\0" and complement(ghost + data):
            return self.fault("a UDP packet with a wrong length or a wrong sum")
        if struct.unpack(">HH", data[:4]) != (68, 67):
            return self.fault("a UDP packet for a port where nobody listens")
        return self.dhcp(data[8:])

    def dhcp(self, body: bytes) -> None:
        if len(body) < 240 or body[:3] != b"\x01\x01\x06" or body[236:240] != bytes.fromhex("63825363") or body[28:34] != self.hardware:
            return self.fault("a DHCP message that is not a request from this machine")
        options, at = {}, 240
        while at < len(body) and body[at] != 255:
            if body[at]:
                options[body[at]] = body[at + 2:at + 2 + body[at + 1]]
                at += 1 + body[at + 1]
            at += 1
        kind = options.get(53)
        if at >= len(body) or kind not in (b"\x01", b"\x03"):
            return self.fault("a DHCP message without an end, or of a kind that nobody expects here")
        if kind == b"\x03" and (options.get(50), options.get(54), body[4:8]) != (self.machine, self.address, self.exchange):
            return self.fault("the machine asks for another address than it was offered")
        self.exchange = body[4:8]
        said = b"\x02\x01\x06\0" + body[4:8] + b"\0\0" + body[10:12] + bytes(4) + self.machine + self.address + bytes(4) + body[28:44] + bytes(192) + bytes.fromhex("63825363")
        said += bytes([53, 1, 2 if kind == b"\x01" else 5, 54, 4]) + self.address + bytes([51, 4]) + struct.pack(">I", 86400) + bytes([1, 4, 255, 255, 255, 0, 255])
        said = said.ljust(300, b"\0")
        wide = body[10] >> 7
        to = b"\xff" * 4 if wide else self.machine
        head = struct.pack(">HHHH", 67, 68, 8 + len(said), 0)
        s = complement(self.address + to + struct.pack(">BBH", 0, 17, 8 + len(said)) + head + said) or 0xFFFF
        self.ip_out(to, 17, head[:6] + struct.pack(">H", s) + said, EVERYBODY if wide else None)
        self.leased = kind == b"\x03"
        return None

    # TCP and HTTP
    def tcp(self, source: bytes, data: bytes, ghost: bytes) -> None:
        if len(data) < 20 or not 20 <= (head := 4 * (data[12] >> 4)) <= len(data) or complement(ghost + data):
            return self.fault("a TCP segment with a wrong length or a wrong sum")
        theirs, port, seq, ack, _, flags, window = struct.unpack(">HHIIBBH", data[:16])
        link = self.links.get((theirs, port))
        if link is None and (port != 80 or flags & (SYN | ACK) != SYN):
            return self.fault(f"a TCP segment for port {port}, where nobody listens")
        if link is None or link.over() and flags & SYN:
            link = self.links[theirs, port] = Link(self, port, theirs)
        return link.take(seq, ack, flags, window, data[head:])

    def tcp_out(self, link: Link, data: bytes) -> None:
        s = complement(self.address + self.machine + struct.pack(">BBH", 0, 6, len(data)) + data)
        self.ip_out(self.machine, 6, data[:16] + struct.pack(">H", s) + data[18:])

    def said(self, link: Link) -> None:
        """What a connection has heard so far: a request for this machine, or an answer to it."""
        if link.port == 80 and not link.closing and not link.name and b"\r\n\r\n" in link.heard:
            words = link.heard.split(b"\r\n", 1)[0].decode("latin-1").split(" ")
            if len(words) != 3 or words[0] != "GET" or not words[2].startswith("HTTP/1.") or b"\r\nHost: " not in link.heard:
                self.fault("a request that is not HTTP's")
            link.name = words[1][1:] if len(words) > 1 else "?"
            given = {f["name"]: f for f in self.plan["gives"]}.get(link.name)
            if given:
                link.lose = given["loses"]
                self.answer(link, "200 OK", self.files[link.name])
            elif link.name == "serving":
                self.told = link
                self.out(EVERYBODY, 0x0806, bytes.fromhex("0001080006040001") + MAC + self.address + bytes(6) + self.machine)
            else:
                self.answer(link, "404 Not Found", b"")
        if link.port == 80 and link.over() and link.name in self.files:
            self.given.add(link.name)
        if link.port != 80 and link.end is not None and link.got > link.end and not link.closing:
            link.closing = True
            self.judge(link)
        if self.told and not self.told.closing and len(self.asking) == len(self.plan["asks"]) + 1 and all(link.closing for link in self.asking.values()):
            self.answer(self.told, "200 OK", self.words().encode() + b"\n")

    def answer(self, link: Link, status: str, body: bytes) -> None:
        link.said = f"HTTP/1.1 {status}\r\nContent-Length: {len(body)}\r\nConnection: close\r\n\r\n".encode() + body
        link.closing = True
        link.push()

    def ask(self) -> None:
        """All files at once, each on its own connection."""
        for number, f in enumerate([*self.plan["asks"], dict(name=self.plan["missing"], loses="")]):
            link = self.links[80, 40000 + number] = self.asking[f["name"]] = Link(self, 40000 + number, 80, f["name"])
            link.lose = f["loses"]
            link.said = f"GET /{f['name']} HTTP/1.1\r\nHost: {self.plan['machine']}\r\nConnection: close\r\n\r\n".encode()
            link.nxt = link.segment(0)

    def judge(self, link: Link) -> None:
        head, _, body = bytes(link.heard).partition(b"\r\n\r\n")
        first, *fields = head.decode("latin-1").split("\r\n")
        long = {k.lower(): v.strip() for k, _, v in (field.partition(":") for field in fields)}.get("content-length")
        if link.name == self.plan["missing"]:
            self.refused = first.split(" ")[1:2] == ["404"]
            if not self.refused:
                self.fault(f"the machine answers {first!r} for a file that does not exist")
        elif first.split(" ")[1:2] != ["200"] or long not in (None, str(len(body))) or body != self.files[link.name]:
            self.fault(f"{link.name}: {first!r} with {len(body)} bytes, and the file has {len(self.files[link.name])}")
        else:
            self.whole.add(link.name)

    def words(self) -> str:
        return (f"{len(self.whole)} of {len(self.plan['asks'])} files whole, the missing one {'refused' if self.refused else 'not refused'}, "
                f"{self.seen['lost packets that came again']} of {self.seen['packets lost on purpose']} lost packets came again")

    # the machine's time
    def look(self) -> int | None:
        """The timers that have run out, and when the next one does."""
        for link in self.links.values():
            if link.timer is not None and link.timer <= self.now:
                link.late()
        return min((link.timer for link in self.links.values() if link.timer is not None), default=None)

    def lacks(self) -> list[str]:
        """What did not happen, when the run is over."""
        plan = self.plan
        due = sum(bool(f["loses"]) for f in plan["gives"] + plan["asks"])
        return self.faults + [words for wrong, words in (
            (not self.leased, "the machine never took an address"),
            (self.given != {f["name"] for f in plan["gives"]}, f"the machine took {len(self.given)} of {len(plan['gives'])} files to their end"),
            (self.whole != {f["name"] for f in plan["asks"]} or not self.refused, self.words()),
            ((self.seen["packets lost on purpose"], self.seen["lost packets that came again"]) != (due, due), f"{due} packets were to be lost and to come again: {self.words()}"),
        ) if wrong]


def converse(plan: dict, lines, out) -> list[str]:
    """The lines of `semulith board run --other-machine`, until they end; what was wrong, and what was seen."""
    other, faults = Other(plan), []
    for line in lines:
        what, tick, *more = line.split()
        if what == "start":
            faults += other.faults
            other = Other(plan)
            continue
        other.now = int(tick)
        if what == "packet":
            other.packet(bytes.fromhex(more[0]))
        else:
            due = other.look()
            out.write("".join(f"packet {at} {frame.hex()}\n" for at, frame in other.packets) + ("wait\n" if due is None else f"wait {due}\n"))
            out.flush()
            other.packets.clear()
    print("the other machine: " + other.words() + "".join(f"; {count} {what}" for what, count in sorted(other.seen.items())), file=sys.stderr)
    return faults + other.lacks()


def pcap(recording: str) -> bytes:
    """A recording as tcpdump and Wireshark read it, with times to the nanosecond; one start after another."""
    out, begins, last = [struct.pack(">IHHiIII", 0xA1B23C4D, 2, 4, 0, 0, 65535, 1)], 0, 0
    for line in recording.splitlines():
        what, tick, *more = line.split()
        if what == "start":
            begins = last
            continue
        last, frame = begins + int(tick), bytes.fromhex(more[0])
        out.append(struct.pack(">IIII", last // SECOND, last % SECOND * 100, len(frame), len(frame)) + frame)
    return b"".join(out)


# --- the self-test ----------------------------------------------------------------------------------------------------------------------------------
class Guest:
    """A machine for the self-test: it takes an address and the files, and serves its own. It uses `Link`, so it tests the conversation and not TCP: Linux does that."""

    def __init__(self, plan: dict, spoil=lambda number, frame: frame, serve=lambda name, data: data):
        self.plan, self.spoil, self.serve, self.now, self.sent, self.number, self.step = plan, spoil, serve, 0, [], 0, 0
        self.mac, self.address, self.host = bytes.fromhex("0253454d4c01"), four(plan["machine"]), four(plan["address"])
        self.files = {f["name"]: serve(f["name"], text(f["name"], f["lines"])) for f in plan["asks"]}
        self.seen, self.faults, self.links, self.got, self.when = Counter(), [], {}, {}, {}

    def fault(self, words: str) -> None:
        self.faults.append(words)

    def out(self, frame: bytes) -> None:
        self.number += 1
        self.now += 1
        self.sent.append((self.now, self.spoil(self.number, frame)))

    def ip(self, protocol: int, data: bytes, source: bytes, to: bytes, hardware: bytes) -> None:
        head = struct.pack(">BBHHHBBH4s4s", 0x45, 0, 20 + len(data), 0, 0, 64, protocol, 0, source, to)
        self.out(hardware + self.mac + b"\x08\0" + head[:10] + struct.pack(">H", complement(head)) + head[12:] + data)

    def dhcp(self, kind: int, *options: bytes) -> None:
        body = b"\x01\x01\x06\0" + b"abcd" + bytes(20) + self.mac + bytes(10 + 192) + bytes.fromhex("63825363") + bytes([53, 1, kind]) + b"".join(options) + b"\xff"
        self.ip(17, struct.pack(">HHHH", 68, 67, 8 + len(body), 0) + body, bytes(4), b"\xff" * 4, EVERYBODY)

    def begin(self) -> None:
        self.dhcp(1)

    def tcp_out(self, link: Link, data: bytes) -> None:
        s = complement(self.address + self.host + struct.pack(">BBH", 0, 6, len(data)) + data)
        self.ip(6, data[:16] + struct.pack(">H", s) + data[18:], self.address, self.host, MAC)

    def fetch(self, name: str) -> None:
        self.step += 1
        link = self.links[80, 50000 + self.step] = Link(self, 50000 + self.step, 80, name)
        link.said = f"GET /{name} HTTP/1.1\r\nHost: {self.plan['address']}\r\n\r\n".encode()
        link.nxt = link.segment(0)

    def take(self, tick: int, frame: bytes) -> None:
        self.now = max(self.now, tick)
        kind, body = frame[12:14], frame[14:]
        if kind == b"\x08\x06":
            if body[6:8] == b"\0\1":
                self.out(body[8:14] + self.mac + b"\x08\x06" + bytes.fromhex("0001080006040002") + self.mac + self.address + body[8:18])
            return
        body = body[:int.from_bytes(body[2:4], "big")]
        if complement(body[:20]) or complement(body[12:20] + struct.pack(">BBH", 0, body[9], len(body) - 20) + body[20:]) and body[9] != 1:
            self.fault("a packet with a wrong sum")
        if body[9] == 17:
            kind = body[28 + 242]
            self.dhcp(3, b"\x32\4" + body[28 + 16:28 + 20], b"\x36\4" + body[28 + 20:28 + 24]) if kind == 2 else self.fetch(self.plan["gives"][0]["name"])
        if body[9] == 6:
            theirs, port, seq, ack, _, flags, window = struct.unpack(">HHIIBBH", body[20:36])
            link = self.links.get((theirs, port)) or self.links.setdefault((theirs, port), Link(self, port, theirs))
            link.take(seq, ack, flags, window, body[20 + 4 * (body[32] >> 4):])

    def said(self, link: Link) -> None:
        if link.port == 80 and not link.closing and b"\r\n\r\n" in link.heard:
            link.name = link.heard.split(b" ")[1][1:].decode()
            known = link.name in self.files
            data = self.files.get(link.name, self.serve(link.name, b""))
            link.said, link.closing = f"HTTP/1.1 {200 if known or data else 404} x\r\nContent-Length: {len(data)}\r\n\r\n".encode() + data, True
        if link.port != 80 and link.end is not None and link.got > link.end and not link.closing:
            link.closing, self.got[link.name], self.when[link.name] = True, bytes(link.heard).partition(b"\r\n\r\n")[2], self.now
            if link.name != "serving":
                self.fetch("serving")


def met(plan: dict, late: int = 0, **how) -> tuple[Guest, list[str]]:
    """A guest and the other machine talk until neither has anything to say."""
    import io
    guest, due, said = Guest(plan, **how), None, []

    def lines():
        nonlocal due
        yield "start 1"
        guest.begin()
        for _ in range(100_000):
            for tick, frame in guest.sent:
                yield f"packet {tick} {frame.hex()}"
            guest.sent.clear()
            yield f"now {guest.now}"
            answer = [line.split() for line in out.getvalue().splitlines()]
            out.seek(0), out.truncate()
            for _, tick, frame in answer[:-1]:
                said.append((int(tick), bytes.fromhex(frame)))
                guest.take(int(tick) + late, bytes.fromhex(frame))
            timers = [link.timer for link in guest.links.values() if link.timer is not None] + [int(word) for word in answer[-1][1:]]
            if not guest.sent:
                if not timers or guest.now > 100 * SECOND:
                    return
                guest.now = max(guest.now, min(timers))
                for link in guest.links.values():
                    if link.timer is not None and link.timer <= guest.now:
                        link.late()

    out = io.StringIO()
    faults = converse(plan, lines(), out)
    guest.said_to_it = said
    return guest, faults


def self_test() -> int:
    passed = failed = 0

    def arm(name: str, good: bool) -> None:
        nonlocal passed, failed
        passed, failed = passed + bool(good), failed + (not good)
        if not good:
            print(f"  FAIL {name}")

    plan = dict(address="10.0.2.2", machine="10.0.2.15", gives=[dict(name="large", lines=9000, loses="middle")],
                asks=[dict(name="one", lines=5000, loses="middle"), dict(name="two", lines=700, loses="last"), dict(name="three", lines=20, loses="")], missing="four")
    real, sys.stderr = sys.stderr, open("/dev/null", "w")  # noqa: SIM115
    try:
        guest, faults = met(plan)
        arm("a machine that does everything right is content", not faults and not guest.faults)
        arm("it has the file, byte for byte", guest.got.get("large") == text("large", 9000))
        arm("it is told what the other machine saw", guest.got.get("serving") == b"3 of 3 files whole, the missing one refused, 3 of 3 lost packets came again\n")
        ticks = [tick for tick, _ in guest.said_to_it]
        arm("no two packets are on the line at once", all(b - a > (len(frame) + 24) * 4 // 5 for a, b, (_, frame) in zip(ticks, ticks[1:], guest.said_to_it[1:])))
        begins = [struct.unpack(">I", frame[38:42])[0] for _, frame in guest.said_to_it if frame[23] == 6 and frame[36:38] == struct.pack(">H", 50001) and int.from_bytes(frame[16:18], "big") > 40]
        arm("the packet that is lost is not on the line, and comes later", any(b - a > MSS for a, b in zip(begins, begins[1:])) and any(b < a for a, b in zip(begins, begins[1:])))
        arm("a gap in the middle is told by the confirmations, before a timer runs out", guest.when["large"] < SECOND)
        last, faults = met(plan | dict(gives=[dict(name="large", lines=900, loses="last")]))
        arm("when the last packet is lost, nothing but the timer tells it", not faults and last.when["large"] > SECOND)
        arm("the same machine gives the same conversation", met(plan)[0].said_to_it == guest.said_to_it)

        def turned(number: int, at: int, value: int = 1, again: bool = False):
            """The guest's packet `number` with one byte changed; with its sums made right again for that."""
            def spoil(count: int, frame: bytes) -> bytes:
                if count != number:
                    return frame
                frame = bytearray(frame)
                frame[at] ^= value
                if again and at >= 34:
                    frame[50:52] = b"\0\0"
                    frame[50:52] = struct.pack(">H", complement(bytes(frame[26:34]) + struct.pack(">BBH", 0, 6, len(frame) - 34) + bytes(frame[34:])))
                elif again:
                    frame[24:26] = b"\0\0"
                    frame[24:26] = struct.pack(">H", complement(bytes(frame[14:34])))
                return bytes(frame)
            return spoil

        def told(words: str, **how) -> bool:
            return any(words in fault for fault in met(plan, **how)[1])

        # The packets of the guest: 1 and 2 are DHCP's, 3 opens the first connection, 4 confirms that, 5 asks for the file, and then it confirms the parts of it.
        arm("a wrong sum of IPv4 is seen", told("an IPv4 packet with a wrong sum", spoil=turned(6, 24)))
        arm("a wrong length of IPv4 is seen", told("an IPv4 packet with wrong lengths", spoil=turned(6, 16, 8, True)))
        arm("a packet in parts is seen", told("in parts", spoil=turned(6, 20, 0x20, True)))
        arm("a packet from another address is seen", told("which is not the machine's address", spoil=turned(6, 29, 1, True)))
        arm("a packet for another address is seen", told("and nobody has that address", spoil=turned(6, 33, 1, True)))
        arm("a frame from another card is seen", told("a packet from 02:53:45:4d:4c:00", spoil=turned(6, 11)))
        arm("a frame for another card is seen", told("a packet for 02:53:45:4d:4c:ff", spoil=turned(6, 5)))
        arm("a frame of another kind is seen", told("the unknown kind 0x0801", spoil=turned(6, 13)))
        arm("a wrong sum of TCP is seen", told("a TCP segment with a wrong length or a wrong sum", spoil=turned(6, 50)))
        arm("a segment for another port is seen", told("for port 81, where nobody listens", spoil=turned(6, 37, 1, True)))
        arm("a connection to another port is seen", told("for port 81, where nobody listens", spoil=turned(3, 37, 1, True)))
        arm("a confirmation of no connection is seen", told("for port 80, where nobody listens", spoil=turned(3, 47, SYN | ACK, True)))
        arm("a confirmation of what was never sent is seen", told("confirms what was never sent", spoil=turned(6, 42, 0x10, True)))
        arm("a connection that is broken off is seen", told("broke off the connection", spoil=turned(6, 47, RST, True)))
        arm("a wrong sum of UDP is seen", told("a UDP packet with a wrong length or a wrong sum", spoil=turned(1, 40)))
        arm("a DHCP message for another machine is seen", told("not a request from this machine", spoil=turned(1, 42 + 28)))
        arm("a request for another address is seen", told("another address than it was offered", spoil=turned(2, 42 + 245)))
        arm("a wrong file is seen", told("two: ", serve=lambda name, data: data[:-1] + b"?" if name == "two" else data))
        arm("a short file is seen", told("one: ", serve=lambda name, data: data[:-30] if name == "one" else data))
        arm("an answer for the missing file is seen", told("for a file that does not exist", serve=lambda name, data: data or b"here"))
        arm("a machine that says nothing is seen", {"the machine never took an address"} <= set(met(plan, spoil=lambda number, frame: frame[:14])[1]))

        link = Link(Other(plan), 80, 5)
        link.other.hardware = guest.mac
        link.irs, link.got, link.una, link.nxt, link.top = 2**32 - 3, 1, 1, 1, 1
        link.take(2**32 - 2, link.first + 1, ACK, 9, b"abcdef")
        link.take(2**32 - 2, link.first + 1, ACK, 9, b"abc")
        arm("the numbers go round a circle", bytes(link.heard) == b"abcdef" and not link.other.faults)
        link.take(7, link.first + 1, ACK, 9, b"jkl")
        waits = len(link.heard)
        link.take(4, link.first + 1, ACK, 9, b"ghi")
        arm("what comes early is kept until its turn", (waits, bytes(link.heard)) == (6, b"abcdefghijkl") and not link.other.faults)
        link.take(1, link.first + 1, ACK, 9, b"dXf")
        arm("other bytes at the same place are seen", any("with other bytes" in fault for fault in link.other.faults))
        link.other.faults.clear()
        link.take(10 + WINDOW, link.first + 1, ACK, 9, b"x")
        arm("more than there is room for is seen", any("than there was room for" in fault for fault in link.other.faults))
        link.other.faults.clear()
        link.take(10, link.first + 1, ACK, 9, bytes(1461))
        first = converse(plan, ["start 1", f"packet 5 {'ab' * 14}", "now 9", "start 2", "now 0"], open("/dev/null", "w"))  # noqa: SIM115
        arm("a fault before a reset is told too", any("which is not the machine's address" in fault for fault in first))
        arm("a segment that is too long is seen", any("a segment of 1461 bytes" in fault for fault in link.other.faults))
    finally:
        sys.stderr.close()
        sys.stderr = real
    arm("the sum is that of RFC 1071's example", complement(bytes.fromhex("0001f203f4f5f6f7")) == 0xFFFF ^ 0xDDF2 and complement(b"\1\2\3") == 0xFFFF ^ 0x0402)
    arm("a file has its lines, each with its number", text("x", 3).count(b"\n") == 3 and [line[:8] for line in text("x", 3).splitlines()] == [b"0000000 ", b"0000001 ", b"0000002 "] and text("x", 9)[: len(text("x", 3))] == text("x", 3) != text("y", 3))
    made = pcap(f"start 1\nsent 5 {'ab' * 14}\nstart 2\narrives 10000001 {'cd' * 15}\n")
    arm("a recording becomes a file for tcpdump", made[24:40] == struct.pack(">IIII", 0, 500, 14, 14) and made[54:70] == struct.pack(">IIII", 1, 600, 15, 15) and len(made) == 24 + 16 + 14 + 16 + 15)
    print(f"linux_network --self-test: {passed} pass / {failed} fail")
    return int(failed > 0)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--system", metavar="ID", help="be the other machine of this system, over the standard input and output")
    action.add_argument("--pcap", nargs=2, metavar=("RECORDING", "FILE"))
    action.add_argument("--self-test", action="store_true")
    said = parser.parse_args()
    if said.self_test:
        return self_test()
    if said.pcap:
        Path(said.pcap[1]).write_bytes(pcap(Path(said.pcap[0]).read_text()))
        return 0
    from linux_system import read
    faults = converse(read(said.system)["network"], sys.stdin, sys.stdout)
    for fault in faults[:20]:
        print(f"the other machine: {fault}", file=sys.stderr)
    if len(faults) > 20:
        print(f"the other machine: {len(faults) - 20} faults more", file=sys.stderr)
    return int(bool(faults))


if __name__ == "__main__":
    sys.exit(main())
