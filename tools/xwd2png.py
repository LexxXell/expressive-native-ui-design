#!/usr/bin/env python3
"""Converts the output of `xwd` (24 or 32 bits per pixel) to PNG with the standard library only.

Usage: xwd -silent -root | xwd2png.py OUTPUT.png
"""
import struct
import sys
import zlib


def main():
    data = sys.stdin.buffer.read()
    header = struct.unpack(">25I", data[:100])
    size, depth, width, height = header[0], header[3], header[4], header[5]
    little, bits, stride, masks, colors = header[7] == 0, header[11], header[12], header[14:17], header[19]
    if depth not in (24, 32) or bits not in (24, 32):
        sys.exit(f"unsupported picture: depth {depth}, {bits} bits per pixel")
    # Bits per pixel are not the depth: Xvfb stores depth 24 in 24 or in 32 bits. Guessing it wrong
    # yields a picture that is too narrow.
    step, start = bits // 8, size + 12 * colors
    offsets = [(mask.bit_length() // 8) - 1 for mask in masks]
    if not little:
        offsets = [step - 1 - offset for offset in offsets]
    rows = bytearray()
    for y in range(height):
        row = data[start + y * stride:start + y * stride + width * step]
        line = bytearray(3 * width)
        for channel, offset in enumerate(offsets):
            line[channel::3] = row[offset::step]
        rows += b"\0" + line

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    with open(sys.argv[1], "wb") as file:
        file.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">2I5B", width, height, 8, 2, 0, 0, 0))
                   + chunk(b"IDAT", zlib.compress(bytes(rows), 6)) + chunk(b"IEND", b""))


if __name__ == "__main__":
    main() if len(sys.argv) == 2 else sys.exit(__doc__)
