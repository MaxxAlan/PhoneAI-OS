#!/usr/bin/env python3
# SPDX-License-Identifier: CC0-1.0
"""Execute only the tensor function's compiled AArch64 instruction subset."""
import hashlib
import random
import re
import struct
import subprocess
import sys
from pathlib import Path


def load(path):
    data = bytearray()
    for line in subprocess.check_output(['readelf', '-x', '.text.tensor', str(path)], text=True).splitlines():
        m = re.match(r'\s*0x([0-9a-f]+)\s+((?:[0-9a-f]{8}(?:\s+|$)){1,4})', line)
        if m:
            assert int(m[1], 16) == len(data)
            data.extend(bytes.fromhex(m[2]))
    if len(data) != 64:
        raise ValueError('unexpected tensor code size')
    return bytes(data)


def execute(code, a, b):
    if len(a) != 32 or len(b) != 32:
        raise ValueError('block length')
    mem = [bytes(x & 255 for x in a), bytes(x & 255 for x in b)]
    q = [bytes(16) for _ in range(32)]
    gpr = [0] * 31
    gpr[1] = 1
    for (w,) in struct.iter_unpack('<I', code):
        d, n, m = w & 31, (w >> 5) & 31, (w >> 16) & 31
        if w & 0xffff8000 == 0xad400000:  # LDP Q, Q, [X], zero offset
            if n > 1:
                raise ValueError('invalid pointer')
            q[d], q[(w >> 10) & 31] = mem[gpr[n]][:16], mem[gpr[n]][16:]
        elif w & 0xffe0fc00 in (0x0e20c000, 0x4e20c000):  # SMULL/SMULL2
            offset = 8 if w & (1 << 30) else 0
            x = struct.unpack('16b', q[n])[offset:offset+8]
            y = struct.unpack('16b', q[m])[offset:offset+8]
            q[d] = struct.pack('<8h', *(i*j for i, j in zip(x, y)))
        elif w & 0xfffffc00 == 0x4e602800:  # SAD DLP: signed 16 -> 32
            x = struct.unpack('<8h', q[n])
            q[d] = struct.pack('<4i', *(x[i]+x[i+1] for i in range(0, 8, 2)))
        elif w & 0xffe0fc00 == 0x4ea08400:  # ADD .4S
            x, y = struct.unpack('<4i', q[n]), struct.unpack('<4i', q[m])
            q[d] = struct.pack('<4I', *((i+j) & 0xffffffff for i, j in zip(x, y)))
        elif w & 0xfffffc00 == 0x4eb1b800:  # ADDV S, .4S
            q[d] = struct.pack('<I', sum(struct.unpack('<4i', q[n])) & 0xffffffff) + bytes(12)
        elif w & 0xfffffc00 == 0x1e260000:  # FMOV W, S
            gpr[d], = struct.unpack('<i', q[n][:4])
        elif w == 0xd65f03c0:
            return gpr[0]
        else:
            raise ValueError(f'unsupported opcode {w:08x}')
    raise ValueError('missing return')


def reference(a, b):
    return sum(x*y for x, y in zip(a, b))


def exercise(code):
    rng = random.Random(20261208)
    cases = [([-128]*32, [-128]*32), ([-128]*32, [127]*32),
             ([127]*32, [127]*32), ([0]*32, [127]*32),
             ([-128,127]*16, [127,-128]*16)]
    for i in range(32):
        a, b = [0]*32, [0]*32
        a[i], b[i] = -128, 127
        cases.append((a,b))
    for _ in range(10000):
        cases.append(([rng.randrange(-128,128) for _ in range(32)], [rng.randrange(-128,128) for _ in range(32)]))
    for a,b in cases:
        assert execute(code,a,b) == reference(a,b), (a,b)
    for _ in range(4096):
        packed = bytes(rng.randrange(256) for _ in range(16))
        # Q4 layout: low nibble first 16, high nibble second 16, zero point 8.
        q4 = [(v & 15)-8 for v in packed] + [(v >> 4)-8 for v in packed]
        q8 = [rng.randrange(-128,128) for _ in range(32)]
        # Separate scalar formula for weighted dot product.
        expected = sum(((packed[i] & 15)-8)*q8[i] + ((packed[i] >> 4)-8)*q8[i+16] for i in range(16))
        assert execute(code,q4,q8) == expected
    bad = bytearray(code); bad[:4] = bytes(4)
    try:
        execute(bad,*cases[0])
    except ValueError:
        pass
    else:
        raise AssertionError('invalid instruction accepted')
    bad = bytearray(code)
    w, = struct.unpack_from('<I',bad,8)
    struct.pack_into('<I',bad,8,(w & ~31)|5)
    assert execute(bad,*cases[0]) != reference(*cases[0]), 'wrong destination not detected'
    print(f'INT8_DOT_MODEL_OK cases={len(cases)}')
    print('Q4_Q8_DOT_MODEL_OK cases=4096')
    print('NEGATIVE_MUTATIONS_REJECTED cases=2')
    print('SCOPE=compiled instruction subset; no native ARM timing or Rust execution')


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    p=Path(sys.argv[1]); print('OBJECT_SHA256='+hashlib.sha256(p.read_bytes()).hexdigest())
    exercise(load(p))
