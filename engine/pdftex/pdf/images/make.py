"""Makes the images beside it: `python3 make.py`, with Pillow for the JPEG files.

The PNG files are written by hand, to have one of every kind: each color type
and depth, plain and interlaced, with and without gamma, transparency and other
chunks. The rows go through all five filters, and the data is in several chunks.
A name gives the color type, the depth, and what is special about the file.

An interlaced image less than a whole byte wide would not do for a comparison:
libpng leaves some bits of its last byte as they were in memory.
"""

import random
import struct
import zlib

from PIL import Image

WIDTH, HEIGHT = 40, 29
CHANNELS = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}
COLORS = 20

# Where each pass of an interlaced image begins, and its steps.
PASSES = [(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)]

random.seed(5)


def chunk(name, data):
    return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))


def sample(x, y, channel, bits, color):
    most = (1 << bits) - 1
    if color == 3:
        return (x // 3 + y // 2) % min(most + 1, COLORS)
    if color in (4, 6) and channel == CHANNELS[color] - 1:
        value = 1 - abs(x - WIDTH / 2) / WIDTH
    else:
        value = [x / WIDTH, y / HEIGHT, (x + y) / (WIDTH + HEIGHT)][channel]
    return min(int(value * most + random.random() * 0.4), most)


def packed(columns, y, bits, color):
    text = "".join(format(sample(x, y, c, bits, color), f"0{bits}b") for x in columns for c in range(CHANNELS[color]))
    text += "0" * (-len(text) % 8)
    return bytes(int(text[i:i + 8], 2) for i in range(0, len(text), 8))


def filtered(rows, step):
    out, above = b"", bytes(len(rows[0]))
    for number, row in enumerate(rows):
        kind = number % 5
        line = bytearray([kind])
        for i, value in enumerate(row):
            left, corner = (row[i - step], above[i - step]) if i >= step else (0, 0)
            up = above[i]
            near = left + up - corner
            paeth = min((left, up, corner), key=lambda c: abs(near - c))
            line.append((value - [0, left, up, (left + up) // 2, paeth][kind]) & 255)
        out += line
        above = row
    return out


def png(name, color, bits, interlaced=False, chunks=()):
    passes = PASSES if interlaced else [(0, 0, 1, 1)]
    data = b""
    for x, y, across, down in passes:
        rows = [packed(range(x, WIDTH, across), row, bits, color) for row in range(y, HEIGHT, down)]
        data += filtered(rows, max(1, bits * CHANNELS[color] // 8))
    out = b"\x89PNG\r\n\x1a\n"
    out += chunk(b"IHDR", struct.pack(">IIBBBBB", WIDTH, HEIGHT, bits, color, 0, 0, interlaced))
    if color == 3:
        palette = [(i * 12 % 256, 255 - i * 9, i * 40 % 256) for i in range(min(COLORS, 1 << bits))]
        chunks = [(b"PLTE", bytes(sum(palette, ())))] + list(chunks)
    for kind, text in chunks:
        out += chunk(kind, text)
    data = zlib.compress(data, 9)
    for i in range(0, len(data), 400):
        out += chunk(b"IDAT", data[i:i + 400])
    with open(name + ".png", "wb") as file:
        file.write(out + chunk(b"IEND", b""))


gamma = (b"gAMA", struct.pack(">I", 45455))
size = (b"pHYs", struct.pack(">IIB", 11811, 11811, 1))
for color, depths in {0: [1, 2, 4, 8, 16], 2: [8, 16], 3: [1, 2, 4, 8], 4: [8, 16], 6: [8, 16]}.items():
    for bits in depths:
        png(f"{color}-{bits}", color, bits)
        png(f"{color}-{bits}-interlaced", color, bits, True)
        png(f"{color}-{bits}-gamma", color, bits, False, [gamma, size])
png("0-8-transparent", 0, 8, False, [(b"tRNS", struct.pack(">H", 100))])
png("2-8-transparent", 2, 8, True, [(b"tRNS", struct.pack(">HHH", 9, 9, 9))])
png("3-8-transparent", 3, 8, False, [(b"tRNS", bytes([0, 128, 255]))])
png("2-8-chunks", 2, 8, False, [
    (b"sRGB", b"\0"), gamma, (b"cHRM", struct.pack(">8I", 31270, 32900, 64000, 33000, 30000, 60000, 15000, 6000)),
    (b"tEXt", b"Title\0hello"), (b"tIME", struct.pack(">HBBBBB", 2020, 1, 2, 3, 4, 5)), (b"bKGD", bytes(6)),
])

photo = Image.new("RGB", (75, 50))
photo.putdata([(x * 3, y * 5, (x * y) % 256) for y in range(50) for x in range(75)])
photo.save("rgb.jpg", dpi=(300, 300))
photo.save("progressive.jpg", progressive=True)
photo.convert("L").save("gray.jpg")
photo.convert("CMYK").save("cmyk.jpg")
