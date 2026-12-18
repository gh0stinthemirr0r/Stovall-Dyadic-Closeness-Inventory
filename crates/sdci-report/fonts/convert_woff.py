#!/usr/bin/env python3
"""Unwrap WOFF 1.0 font files into plain TrueType (sfnt) files.

WOFF 1.0 is an sfnt whose tables are stored individually, most of them
zlib-compressed. Unwrapping changes no glyph, metric or name: every table is
written back byte for byte, in tag order, padded to four bytes. Only the
container directory and the whole-file checksum in `head` are rebuilt.

The report renderer embeds the three files produced by the default run:

    python crates/sdci-report/fonts/convert_woff.py

It reads the OFL-licensed Fontsource packages installed for the desktop app
(`apps/desktop/node_modules/@fontsource/...`) and writes next to this script.
One file can also be converted directly:

    python convert_woff.py input.woff output.ttf

Standard library only. The output depends on the input bytes alone.
"""

from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
FONTSOURCE = HERE.parents[2] / "apps" / "desktop" / "node_modules" / "@fontsource"

# (package, WOFF file, output file)
DEFAULT_FONTS = [
    ("lora", "lora-latin-400-normal.woff", "Lora-Regular.ttf"),
    ("dm-sans", "dm-sans-latin-400-normal.woff", "DMSans-Regular.ttf"),
    ("dm-sans", "dm-sans-latin-700-normal.woff", "DMSans-Bold.ttf"),
]

# (package, output file)
LICENSES = [
    ("lora", "LICENSE-Lora.txt"),
    ("dm-sans", "LICENSE-DMSans.txt"),
]


def checksum(data: bytes) -> int:
    """The sfnt table checksum: the sum of big-endian 32-bit words."""
    padded = data + b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(padded) // 4}I", padded)) & 0xFFFFFFFF


def woff_to_sfnt(woff: bytes) -> bytes:
    """Returns the sfnt bytes wrapped by one WOFF 1.0 file."""
    if len(woff) < 44 or woff[:4] != b"wOFF":
        raise ValueError("not a WOFF 1.0 file")
    flavor, length, count = struct.unpack(">4sIH", woff[4:14])
    if length != len(woff):
        raise ValueError("WOFF length field does not match the file size")

    tables = []
    for index in range(count):
        tag, offset, comp_len, orig_len, _orig_sum = struct.unpack(
            ">4sIIII", woff[44 + 20 * index : 64 + 20 * index]
        )
        raw = woff[offset : offset + comp_len]
        if len(raw) != comp_len:
            raise ValueError(f"table {tag!r} runs past the end of the file")
        data = raw if comp_len == orig_len else zlib.decompress(raw)
        if len(data) != orig_len:
            raise ValueError(f"table {tag!r} has the wrong unpacked length")
        tables.append((tag, data))
    tables.sort(key=lambda table: table[0])

    # The whole-file checksum is recomputed below, so start it from zero.
    tables = [
        (tag, data[:8] + b"\0\0\0\0" + data[12:] if tag == b"head" else data)
        for tag, data in tables
    ]

    entry_selector = count.bit_length() - 1
    search_range = 16 << entry_selector
    header = struct.pack(
        ">4sHHHH", flavor, count, search_range, entry_selector, 16 * count - search_range
    )

    offset = 12 + 16 * count
    directory = b""
    body = b""
    head_offset = None
    for tag, data in tables:
        if tag == b"head":
            head_offset = offset
        directory += struct.pack(">4sIII", tag, checksum(data), offset, len(data))
        padded = data + b"\0" * (-len(data) % 4)
        body += padded
        offset += len(padded)
    if head_offset is None:
        raise ValueError("the font has no head table")

    font = bytearray(header + directory + body)
    adjustment = (0xB1B0AFBA - checksum(bytes(font))) & 0xFFFFFFFF
    font[head_offset + 8 : head_offset + 12] = struct.pack(">I", adjustment)
    return bytes(font)


def main(argv: list[str]) -> int:
    if len(argv) == 3:
        Path(argv[2]).write_bytes(woff_to_sfnt(Path(argv[1]).read_bytes()))
        return 0
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2

    for package, source, target in DEFAULT_FONTS:
        sfnt = woff_to_sfnt((FONTSOURCE / package / "files" / source).read_bytes())
        (HERE / target).write_bytes(sfnt)
        print(f"{target}: {len(sfnt)} bytes from {package}/files/{source}")
    for package, target in LICENSES:
        text = (FONTSOURCE / package / "LICENSE").read_bytes()
        (HERE / target).write_bytes(text)
        print(f"{target}: {len(text)} bytes from {package}/LICENSE")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
