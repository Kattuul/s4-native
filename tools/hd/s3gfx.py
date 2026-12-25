"""Reads the figures, buildings, shadows and ground in The Settlers III's graphics files (GFX/siedler3_NN.f8007e01f.dat).

All numbers are little-endian. File: colour masks for red, green and blue at 0x20, the file's size at 0x30, then the
offsets of its sections. Section: a 32-bit identifier, 16 bits length, 16 bits count, the offsets of its sequences.
Sequence: 0x1402 (32 bits), 8 (16 bits), a zero byte, a byte count, the offsets of its graphics from its own start.
Graphic: 12 (32 bits), width, height, left and top edge (16 bits each), its rows from the next even offset after another
byte. Row: runs of a byte count and a byte with the gap before them (bits 0-6) and the end of the row (bit 7), then the
pixels: 16-bit colours in a figure, a byte in the clothes, nothing in a shadow.
Ground has no sequences: width, height (16 bits each), 2 more bytes, then all pixels as 16-bit colours."""
import os
import struct

FIGURE, CLOTHES, SHADOW, GROUND = 0x106, 0x3112, 0x5982, 0x2412


class FormatError(Exception):
    pass


def path_of(game, number):
    """The file in the game's folder, whatever the case of its name."""
    for folder in os.listdir(game):
        if folder.lower() == 'gfx':
            for name in os.listdir(os.path.join(game, folder)):
                if name.lower() == f'siedler3_{number}.f8007e01f.dat':
                    return os.path.join(game, folder, name)
    return None


class GraphicsFile:
    def __init__(self, data):
        self.data = data
        if len(data) < 0x54 or struct.unpack_from('<I', data, 0x30)[0] != len(data):
            raise FormatError('not a graphics file, or not complete')
        self.masks = struct.unpack_from('<3I', data, 0x20)
        self.sections = {}
        for i in range(8):
            o = struct.unpack_from('<I', data, 0x34 + 4 * i)[0]
            if o + 8 <= len(data):
                kind, _, n = struct.unpack_from('<IHH', data, o)
                if kind in (FIGURE, CLOTHES, SHADOW, GROUND):
                    self.sections[kind] = struct.unpack_from(f'<{n}I', data, o + 8)

    def count(self, kind):
        return len(self.sections.get(kind, ()))

    def sequence(self, kind, i):
        """The offsets of a sequence's graphics."""
        o = self.sections[kind][i]
        if struct.unpack_from('<IHB', self.data, o) != (0x1402, 8, 0):
            raise FormatError(f'no sequence at {o:#x}')
        return [o + r for r in struct.unpack_from(f'<{self.data[o + 7]}I', self.data, o + 8)]

    def size(self, o):
        """Width, height, left and top edge."""
        k, w, h, x, y = struct.unpack_from('<IHHhh', self.data, o)
        if k != 12:
            raise FormatError(f'no graphic at {o:#x}')
        return w, h, x, y

    def pixels(self, kind, o):
        """{(x, y): value}: a colour in a figure, a palette index in the clothes, 255 in a shadow."""
        w, h = self.size(o)[:2]
        p = o + 13 + (o + 13) % 2
        r = {}
        for y in range(h):
            x = 0
            while True:
                n, gap = self.data[p], self.data[p + 1]
                p += 2
                x += gap & 127
                if x + n > w:
                    raise FormatError(f'row {y} at {o:#x} is too long')
                for i in range(x, x + n):
                    if kind == FIGURE:
                        r[i, y] = self.colour(self.data[p] | self.data[p + 1] << 8)
                        p += 2
                    elif kind == CLOTHES:
                        r[i, y] = self.data[p]
                        p += 1
                    else:
                        r[i, y] = 255
                x += n
                if gap & 128:
                    break
        return r

    def ground(self, i):
        """The colours of a ground picture, row by row."""
        o = self.sections[GROUND][i]
        w, h = struct.unpack_from('<HH', self.data, o)
        if o + 6 + 2 * w * h > len(self.data):
            raise FormatError(f'ground {i} is not complete')
        return [self.colour(v) for v in struct.unpack_from(f'<{w * h}H', self.data, o + 6)]

    def colour(self, v):
        r = []
        for m in self.masks:
            low = (m & -m).bit_length() - 1
            r.append(((v & m) >> low) * 255 // (m >> low))
        return tuple(r)
