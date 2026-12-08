#!/usr/bin/env python3
# SPDX-License-Identifier: CC0-1.0
"""Execute the compiled exception-vector instruction subset, not a full ARM VM."""
import argparse
import hashlib
import random
import re
import struct
import subprocess
from pathlib import Path

MASK = (1 << 64) - 1
FRAME = 800
FPCR = 0xd53b4400
FPSR = 0xd53b4420
OFFSETS = [8*i for i in range(33)] + [272 + 8*i for i in range(66)]


def sign(v, bits):
    return v - (1 << bits) if v & (1 << (bits - 1)) else v


def load(path):
    def read(*args):
        return subprocess.check_output(['readelf', *args, str(path)], text=True)
    if 'AArch64' not in read('-h'):
        raise ValueError('not AArch64')
    data = bytearray()
    for line in read('-x', '.text.vectors').splitlines():
        m = re.match(r'\s*0x([0-9a-f]+)\s+((?:[0-9a-f]{8}(?:\s+|$)){1,4})', line)
        if m:
            if int(m[1], 16) != len(data):
                raise ValueError('noncontiguous section')
            data.extend(bytes.fromhex(m[2]))
    calls = {}
    active = False
    for line in read('-rW').splitlines():
        if line.startswith('Relocation section'):
            active = "'.rela.text.vectors'" in line
        if active and 'R_AARCH64_CALL26' in line:
            fields = line.split()
            calls[int(fields[0], 16)] = fields[4]
    if set(calls.values()) != {'sync_dispatch', 'irq_dispatch', 'exception_fatal'}:
        raise ValueError('unexpected call relocations')
    return bytes(data), calls


class CPU:
    def __init__(self, code, calls):
        self.code, self.calls = code, calls
        self.r = [0] * 31
        self.q = [0] * 32
        self.sp = self.pc = 0
        self.sys = {0xd5384020: 0, 0xd5384000: 0, 0xd5385200: 0, 0xd5386000: 0, FPCR: 0, FPSR: 0}
        self.mem = {}
        self.stacks = []

    def get(self, n):
        return self.sp if n == 31 else self.r[n]

    def put(self, n, v):
        if n == 31:
            self.sp = v & MASK
        else:
            self.r[n] = v & MASK

    def access(self, addr, value=None):
        if addr % 8 or not any(lo <= addr and addr + 8 <= hi for lo, hi in self.stacks):
            raise ValueError('out-of-stack memory access')
        if value is None:
            return self.mem[addr]
        self.mem[addr] = value & MASK

    def frame(self, addr):
        return [self.access(addr + offset) for offset in OFFSETS]

    def seed(self, top, values):
        for offset, v in zip(OFFSETS, values):
            self.access(top - FRAME + offset, v)
        return top - FRAME

    def run(self, vector, dispatch):
        self.pc = vector
        for steps in range(1, 129):
            pc = self.pc
            if pc % 4 or not 0 <= pc <= len(self.code) - 4:
                raise ValueError('invalid PC')
            w, = struct.unpack_from('<I', self.code, pc)
            self.pc += 4
            rd, rn = w & 31, (w >> 5) & 31
            op = w & 0xffc00000
            if pc in self.calls:
                if w >> 26 != 0b100101:
                    raise ValueError('relocation not BL')
                self.r[30] = self.pc
                dispatch(self.calls[pc], self)
            elif w >> 26 == 0b000101:
                self.pc = pc + 4 * sign(w & 0x3ffffff, 26)
            elif op in (0x91000000, 0xd1000000):
                imm = (w >> 10) & 0xfff
                self.put(rd, self.get(rn) + (imm if op == 0x91000000 else -imm))
            elif op in (0xa9000000, 0xa9400000):
                addr = self.get(rn) + 8 * sign((w >> 15) & 127, 7)
                rt2 = (w >> 10) & 31
                if rd == 31 or rt2 == 31:
                    raise ValueError('unsupported zero register')
                if op == 0xa9000000:
                    self.access(addr, self.r[rd]); self.access(addr + 8, self.r[rt2])
                else:
                    self.r[rd] = self.access(addr); self.r[rt2] = self.access(addr + 8)
            elif op in (0xad000000, 0xad400000):
                addr = self.get(rn) + 16 * sign((w >> 15) & 127, 7)
                for reg, off in ((rd, 0), ((w >> 10) & 31, 16)):
                    if op == 0xad000000:
                        self.access(addr + off, self.q[reg] & MASK)
                        self.access(addr + off + 8, self.q[reg] >> 64)
                    else:
                        self.q[reg] = self.access(addr + off) | (self.access(addr + off + 8) << 64)
            elif op in (0xf9000000, 0xf9400000):
                addr = self.get(rn) + 8 * ((w >> 10) & 0xfff)
                if rd == 31:
                    raise ValueError('unsupported zero register')
                if op == 0xf9000000:
                    self.access(addr, self.r[rd])
                else:
                    self.r[rd] = self.access(addr)
            elif w & ~31 in self.sys:
                self.r[rd] = self.sys[w & ~31]
            elif (w & ~31) | 0x200000 in self.sys:
                self.sys[(w & ~31) | 0x200000] = self.r[rd]
            elif w == 0xd69f03e0:
                self.pc = self.sys[0xd5384020]
                return steps
            else:
                raise ValueError(f'unsupported instruction {w:08x} at {pc:x}')
        raise ValueError('instruction budget exhausted')


def verify_switches(code, calls):
    cpu = CPU(code, calls)
    rng = random.Random(20261208)
    tops = [0x10000, 0x20000, 0x30000]
    cpu.stacks = [(top - 16384, top) for top in tops]
    states = [[rng.getrandbits(64) for _ in range(31)] + [0x400000 + i * 4, 0x345]
              + [rng.getrandbits(64) for _ in range(64)] + [i << 22, 1 << i] for i in range(3)]
    frames = [cpu.seed(top, s) for top, s in zip(tops, states)]
    cpu.r = states[0][:31]; cpu.sp = tops[0]
    cpu.sys[0xd5384020], cpu.sys[0xd5384000] = states[0][31:33]
    cpu.q = [states[0][i] | (states[0][i+1] << 64) for i in range(33, 97, 2)]
    cpu.sys[FPCR], cpu.sys[FPSR] = states[0][97:]
    current = 0
    checks = 0
    for _ in range(120):
        nxt = (current + 1) % 3
        def dispatch(name, c):
            assert name == 'irq_dispatch'
            assert c.r[0] == tops[current] - FRAME == c.sp
            assert c.frame(c.sp) == states[current]
            frames[current] = c.sp
            c.r = [rng.getrandbits(64) for _ in range(31)]
            c.q = [rng.getrandbits(128) for _ in range(32)]
            c.sys[FPCR] = 3 << 22; c.sys[FPSR] = 0x1f
            c.r[0] = frames[nxt]
        cpu.run(0x280, dispatch)
        assert cpu.r == states[nxt][:31] and cpu.sp == tops[nxt]
        assert [cpu.pc, cpu.sys[0xd5384000]] == states[nxt][31:33]
        assert cpu.q == [states[nxt][i] | (states[nxt][i+1] << 64) for i in range(33, 97, 2)]
        assert [cpu.sys[FPCR], cpu.sys[FPSR]] == states[nxt][97:]
        current = nxt
        checks += 67
        # Model task register changes between synthetic IRQ arrivals.
        states[current][0] = rng.getrandbits(64)
        cpu.r[0] = states[current][0]
        states[current][33:35] = [rng.getrandbits(64), rng.getrandbits(64)]
        cpu.q[0] = states[current][33] | (states[current][34] << 64)
    def sync(name, c):
        assert name == 'sync_dispatch' and c.frame(c.sp) == states[current]
        assert c.r[1:3] == [0x96000047, 0x80000000]
        c.access(c.sp + 248, states[current][31] + 4)
        c.q = [0] * 32
        c.sys[FPCR] = 0; c.sys[FPSR] = 0
        c.r[0] = c.sp
    cpu.sys[0xd5385200], cpu.sys[0xd5386000] = 0x96000047, 0x80000000
    cpu.run(0x200, sync)
    assert cpu.pc == states[current][31] + 4 and cpu.r == states[current][:31]
    assert cpu.sp == tops[current]
    assert cpu.q == [states[current][i] | (states[current][i+1] << 64) for i in range(33, 97, 2)]
    assert [cpu.sys[FPCR], cpu.sys[FPSR]] == states[current][97:]
    return checks


def exercise(code, calls):
    checks = verify_switches(code, calls)
    # Corrupt the first IRQ instruction: unsupported op must fail closed.
    bad = bytearray(code); bad[0x280:0x284] = bytes(4)
    try:
        CPU(bad, calls).run(0x280, lambda *_: None)
    except ValueError:
        pass
    else:
        raise AssertionError('invalid opcode accepted')
    # Valid instruction with a wrong register must also fail the frame check.
    bad = bytearray(code)
    irq = 0x280
    word, = struct.unpack_from("<I", bad, irq)
    start = irq + 4 * sign(word & 0x3ffffff, 26)
    word, = struct.unpack_from("<I", bad, start + 4)
    if word & 0xffc00000 != 0xa9000000:
        raise ValueError("expected first STP in IRQ frame")
    struct.pack_into("<I", bad, start + 4, (word & ~31) | 2)
    try:
        verify_switches(bytes(bad), calls)
    except AssertionError:
        pass
    else:
        raise AssertionError("wrong register accepted")
    bad = bytearray(code)
    for loc in range(start, len(bad), 4):
        word, = struct.unpack_from("<I", bad, loc)
        if word & 0xffc00000 == 0xad000000:
            struct.pack_into("<I", bad, loc, (word & ~31) | 2)
            break
    else:
        raise AssertionError("missing vector store")
    try:
        verify_switches(bytes(bad), calls)
    except AssertionError:
        pass
    else:
        raise AssertionError("wrong vector register accepted")
    print("WRONG_VECTOR_REGISTER_REJECTED")
    print("WRONG_REGISTER_REJECTED")
    print(f'CONTEXT_SWITCH_MODEL_OK switches=120 register_and_status_checks={checks}')
    print('SYNC_FRAME_MODEL_OK cases=1')
    print('INVALID_OPCODE_REJECTED')
    print('SCOPE=instruction_subset_only; Rust callbacks and IRQ arrivals modeled; no guest boot')


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('Run without Python optimization: assertions required')
    parser = argparse.ArgumentParser()
    parser.add_argument('object', type=Path)
    args = parser.parse_args()
    print('OBJECT_SHA256=' + hashlib.sha256(args.object.read_bytes()).hexdigest())
    exercise(*load(args.object))
