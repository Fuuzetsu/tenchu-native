"""Adapt LLVM's MIPS II single-precision instructions to the Emotion Engine."""

import struct
import sys
from pathlib import Path


WORD = struct.Struct("<I")
# The EE truncates on cvt.w.s and has no unordered (NaN) comparisons.
SINGLE = {0x0D: 0x24, 0x31: 0x30, 0x35: 0x34, 0x37: 0x36}


def instruction(word):
    if word >> 26 in (0x30, 0x38):
        raise ValueError("LL/SC in single-threaded object, check LLVM lower-atomic pass")
    if word >> 21 != 0x230:  # COP1, single format
        return word
    op = word & 63
    if op == 4:  # sqrt.s reads ft instead of fs on the EE
        return (word & ~0xF800) | ((word & 0xF800) << 5)
    if op in SINGLE:
        return (word & ~63) | SINGLE[op]
    if op not in (0, 1, 2, 3, 5, 6, 7, 0x24, 0x30, 0x32, 0x34, 0x36):
        raise ValueError(f"Unsupported COP1 instruction {word:#010x}")
    return word


def adapt(path):
    data = bytearray(path.read_bytes())
    table, = WORD.unpack_from(data, 32)
    size, count = struct.unpack_from("<HH", data, 46)
    if (data[:7] != b"\x7fELF\1\1\1" or size != 40 or not count
            or struct.unpack_from("<HH", data, 16) != (1, 8)):
        raise ValueError(f"Expected little-endian ELF32 MIPS object in {path}")
    for index in range(count):
        flags, _, start, length = struct.unpack_from("<4I", data, table + size * index + 8)
        if not flags & 4:  # SHF_EXECINSTR
            continue
        for pos in range(start, start + length, WORD.size):
            word, = WORD.unpack_from(data, pos)
            replacement = instruction(word)
            if word != replacement:
                WORD.pack_into(data, pos, replacement)
    path.write_bytes(data)


if __name__ == "__main__":
    for filename in sys.argv[1:]:
        adapt(Path(filename))
