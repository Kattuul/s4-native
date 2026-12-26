#!/usr/bin/env python3
"""Tests for the packs of large graphics, with made-up pictures and a stand-in for upscayl-bin: needs only Pillow.
   tools/hd/test_packs.py"""
import contextlib
import io
import os
import shlex
import struct
import sys
import tempfile
import unittest

from PIL import Image

import make_ground
import make_packs
import s3gfx
import superxbr
from s3gfx import CLOTHES, FIGURE, GROUND, SHADOW

# Enlarges with hard edges; notes the model in a file beside the folder with its results.
UPSCALER = '''
import os, sys
from PIL import Image
a = dict(zip(sys.argv[1::2], sys.argv[2::2]))
open(a['-o'] + '.model', 'w').write(a['-n'])
for n in os.listdir(a['-i']):
    im = Image.open(os.path.join(a['-i'], n))
    im.resize((im.width * int(a['-s']), im.height * int(a['-s'])), Image.NEAREST).save(os.path.join(a['-o'], n))
'''


def graphic(rows, x, y, fmt):
    """`rows`: lists of pixel values, None for a gap."""
    b = struct.pack('<IHHhhB', 12, len(rows[0]), len(rows), x, y, 0) + b'\0'     # starts at an even offset
    for row in rows:
        i = 0
        while True:
            gap = i
            while i < len(row) and row[i] is None:
                i += 1
            start = i
            while i < len(row) and row[i] is not None:
                i += 1
            b += bytes([i - start, start - gap | (128 if i == len(row) else 0)])
            b += b''.join(struct.pack(fmt, v) for v in row[start:i]) if fmt else b''
            if i == len(row):
                break
    return b + bytes(len(b) % 2)


def graphics_file(sections):
    """`sections`: {kind: [sequence: [graphic]]}. Returns the file and {kind: [[offset]]}."""
    data = bytearray(0x54)
    struct.pack_into('<3I', data, 0x20, 0xf800, 0x07e0, 0x001f)
    struct.pack_into('<8I', data, 0x34, *[0xffffff] * 8)
    offsets = {}
    for k, (kind, sequences) in enumerate(sections.items()):
        starts = []
        offsets[kind] = []
        for s in sequences:
            starts.append(len(data))
            at = 8 + 4 * len(s)
            head = struct.pack('<IHBB', 0x1402, 8, 0, len(s))
            body = b''
            for g in s:
                head += struct.pack('<I', at + len(body))
                body += g
            offsets[kind].append([len(data) + o for o in struct.unpack_from(f'<{len(s)}I', head, 8)])
            data += head + body
        struct.pack_into('<I', data, 0x34 + 4 * k, len(data))
        data += struct.pack(f'<IHH{len(starts)}I', kind, 0, len(starts), *starts)
    struct.pack_into('<I', data, 0x30, len(data))
    return bytes(data), offsets


def read_pack(path):
    """{(kind, offset): (clothes, sequence, picture, x, y, w, h, pixels)}"""
    with open(path, 'rb') as f:
        b = f.read()
    n, zero = struct.unpack_from('<II', b, 8)
    assert b[:8] == b'S3HD0001' and zero == 0
    r = {}
    for i in range(n):
        o, clothes, kind, s, j, _, x, y, w, h, at, _ = struct.unpack_from('<IIHHHHhhHHQQ', b, 16 + 40 * i)
        assert at % 4 == 0
        size = w * h * (1 if not kind else 6 if clothes else 4)
        assert at + size <= len(b)
        r[kind, o] = clothes, s, j, x, y, w, h, b[at:at + size]
    return r


RED, GREEN = 0xf800, 0x07e0
FIGURE_ROWS = [[None, RED, RED, None], [RED] * 4, [RED] * 4, [None, None, RED, None]]


class Files(unittest.TestCase):
    def test_reads_what_the_builder_wrote(self):
        data, at = graphics_file({
            FIGURE: [[graphic(FIGURE_ROWS, -3, 5, '<H')]], CLOTHES: [[graphic([[7, None, 30]], 1, -2, 'B')]],
            SHADOW: [[graphic([[None, 1], [1, None]], 0, 0, None)]]})
        f = s3gfx.GraphicsFile(data)
        o = f.sequence(FIGURE, 0)
        self.assertEqual(o, at[FIGURE][0])
        self.assertEqual(f.size(o[0]), (4, 4, -3, 5))
        self.assertEqual(f.pixels(FIGURE, o[0]), {(x, y): (255, 0, 0) for y in range(4) for x in range(4) if FIGURE_ROWS[y][x]})
        self.assertEqual(f.pixels(CLOTHES, f.sequence(CLOTHES, 0)[0]), {(0, 0): 7, (2, 0): 30})
        self.assertEqual(f.pixels(SHADOW, f.sequence(SHADOW, 0)[0]), {(1, 0): 255, (0, 1): 255})

    def test_refuses_other_files(self):
        data, at = graphics_file({FIGURE: [[graphic(FIGURE_ROWS, 0, 0, '<H')]]})
        for b in (b'', data[:-1], data + b'\0'):
            with self.assertRaises(s3gfx.FormatError):
                s3gfx.GraphicsFile(b)
        with self.assertRaises(s3gfx.FormatError):
            s3gfx.GraphicsFile(data).size(at[FIGURE][0][0] + 2)


class Pictures(unittest.TestCase):
    def test_colours_come_from_the_original(self):
        large = Image.new('RGB', (64, 64), (90, 160, 30))
        self.assertEqual(make_packs.match_colours(large, Image.new('RGB', (64, 64), (100, 100, 100))).getcolors(),
                         [(4096, (100, 100, 100))])

    def test_details_stay(self):
        flat = Image.new('RGB', (64, 64), (100, 100, 100))
        checks = Image.new('RGB', (64, 64))
        checks.putdata([(60 + 40 * ((x + y) % 2),) * 3 for y in range(64) for x in range(64)])
        r = make_packs.match_colours(checks, flat)
        a, b = r.getpixel((31, 31))[0], r.getpixel((32, 31))[0]
        self.assertEqual(b - a, 40)
        self.assertAlmostEqual((a + b) / 2, 100, delta=1)

    def test_crop_starts_at_an_even_position(self):
        m = Image.new('L', (20, 20))
        self.assertIsNone(make_packs.crop(m))
        m.paste(255, (5, 8, 9, 13))
        self.assertEqual(make_packs.crop(m), (4, 8, 9, 13))

    def test_fill(self):
        im = make_packs.fill({(1, 1): (10, 20, 30), (4, 1): (30, 20, 10)}, (6, 3))
        self.assertEqual([im.getpixel((x, 1)) for x in (0, 1, 4, 5)], [(10, 20, 30)] * 2 + [(30, 20, 10)] * 2)

    def test_clothes(self):
        light, share, fixed = make_packs.split_clothes({(0, 0): 21, (1, 0): 0, (2, 0): 22, (3, 0): 26, (4, 0): 30, (5, 0): 255})
        self.assertEqual(light, {(0, 0): 255, (1, 0): 0, (3, 0): 255, (4, 0): 255, (5, 0): 255})
        self.assertEqual(share, {(0, 0): 255, (1, 0): 255, (2, 0): 0, (3, 0): 127, (4, 0): 255, (5, 0): 255})
        self.assertEqual(fixed, {(2, 0): (115, 37, 37), (3, 0): (115, 37, 37)})

    def test_sheets_do_not_overlap(self):
        sizes = [{'colour': (40 + i % 7, 50 + i % 11), 'cover': (40 + i % 7, 50 + i % 11)} for i in range(60)] + [{'cover': (300, 20)}]
        seen = set()
        for (w, h), items in make_packs.sheets(sizes, True):
            taken = set()
            for i, n, x, y in items:
                s = sizes[i][n]
                area = {(a, b) for a in range(x, x + s[0]) for b in range(y, y + s[1])}
                self.assertTrue(x + s[0] <= w and y + s[1] <= h and not area & taken)
                taken |= area
                seen.add((i, n))
        self.assertEqual(len(seen), 121)


class SuperXbr(unittest.TestCase):
    def test_even_area(self):
        for mode, colour in (('RGB', (12, 200, 77)), ('L', 90)):
            r = superxbr.enlarge(Image.new(mode, (7, 5), colour))
            self.assertEqual((r.mode, r.size, r.getcolors()), (mode, (14, 10), [(140, colour)]))

    def test_no_new_extremes_and_a_straight_edge_stays_straight(self):
        im = Image.new('L', (8, 8), 40)
        im.paste(200, (4, 0, 8, 8))
        r = superxbr.enlarge(im)
        rows = {r.crop((0, y, 16, y + 1)).tobytes() for y in range(4, 12)}
        self.assertEqual(len(rows), 1)
        row = list(rows.pop())
        self.assertEqual((row, row[0], row[-1]), (sorted(row), 40, 200))


class Packs(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir = d.name
        self.out = os.path.join(d.name, 'hd')
        os.makedirs(os.path.join(d.name, 'game', 'Gfx'))
        script = os.path.join(d.name, 'upscaler.py')
        with open(script, 'w') as f:
            f.write(UPSCALER)
        self.command = shlex.join([sys.executable, script])

    def make(self, n, sections, command=None, season=None):
        data, at = graphics_file(sections)
        with open(os.path.join(self.dir, 'game', 'Gfx', f'Siedler3_{n}.f8007e01f.dat'), 'wb') as f:
            f.write(data)
        extra = ['--season', season] if season else []
        with contextlib.redirect_stdout(io.StringIO()) as text:
            make_packs.main([os.path.join(self.dir, 'game'), '--out', self.out, '--files', n, '--jobs', '2',
                             '--upscayl', command or self.command] + extra)
        out = os.path.join(self.out, season) if season else self.out
        return read_pack(os.path.join(out, n + '.s3hd')), at, text.getvalue()

    def test_building(self):
        rows = [[GREEN] * 12 for _ in range(10)]
        pack, at, _ = self.make('13', {FIGURE: [[graphic(rows, -5, -7, '<H'), graphic([[None]], 0, 0, '<H')]],
                                       SHADOW: [[graphic([[1] * 8] * 6, 3, 4, None)]]})
        self.assertEqual(set(pack), {(1, at[FIGURE][0][0]), (0, at[SHADOW][0][0])})
        clothes, s, j, x, y, w, h, px = pack[1, at[FIGURE][0][0]]
        self.assertEqual((clothes, s, j, x, y, w, h), (0, 0, 0, -5, -7, 24, 20))
        self.assertEqual(px, bytes([0, 255, 0, 255]) * 480)
        self.assertEqual(pack[0, at[SHADOW][0][0]][3:], (3, 4, 16, 12, b'\xff' * 192))
        self.assertEqual(os.listdir(os.path.join(self.out, 'work')), [])

    def test_settler_with_clothes(self):
        rows = [[RED] * 8 for _ in range(30)]
        pack, at, _ = self.make('10', {FIGURE: [[graphic(rows, 0, -30, '<H')], [graphic(rows, 0, -30, '<H')]],
                                       CLOTHES: [[graphic([[21] * 8] * 6, 0, -10, 'B')]]})
        # The clothes belong to the last sequence.
        self.assertEqual(pack[1, at[FIGURE][0][0]][0], 0)
        clothes, s, j, x, y, w, h, px = pack[1, at[FIGURE][1][0]]
        self.assertEqual((clothes, s, j), (at[CLOTHES][0][0], 1, 0))
        # The head's edges are a little softer, so the picture may be a pixel larger on every side.
        self.assertTrue(-1 <= x <= 0 and -31 <= y <= -30 and 16 <= w <= 20 and 60 <= h <= 64, (x, y, w, h))
        at = lambda column, row: (2 * (row - y)) * w + 2 * (column - x)
        self.assertEqual(px[4 * at(4, -5):][:4], bytes([255, 0, 0, 255]))
        dress = px[4 * w * h:]
        self.assertEqual((dress[2 * at(4, -7):][:2], dress[2 * at(4, -2) + 1]), (b'\xff\xff', 0))

    def test_finished_packs_are_kept_and_a_failure_says_why(self):
        sections = {SHADOW: [[graphic([[1] * 4] * 4, 0, 0, None)]]}
        failing = shlex.join([sys.executable, '-c', 'import sys; sys.exit("no graphics card")'])
        with self.assertRaisesRegex(SystemExit, 'no graphics card'):
            self.make('61', sections, failing)
        self.assertFalse(os.path.exists(os.path.join(self.out, '61.s3hd')))
        pack, *_ = self.make('61', sections)
        again, _, text = self.make('61', sections, failing)
        self.assertEqual(again, pack)
        self.assertIn('is there already', text)

    def test_a_season_pack_lies_in_its_subfolder(self):
        rows = [[GREEN] * 12 for _ in range(10)]
        sections = {FIGURE: [[graphic(rows, -5, -7, '<H')]], SHADOW: [[graphic([[1] * 8] * 6, 3, 4, None)]]}
        pack, at, _ = self.make('13', sections, season='winter')
        self.assertEqual(set(pack), {(1, at[FIGURE][0][0]), (0, at[SHADOW][0][0])})
        # Nothing lands directly in the output folder, where the packs without a season lie.
        self.assertFalse(os.path.exists(os.path.join(self.out, '13.s3hd')))


class Ground(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = folder.name

    def game(self, colours):
        """A graphics file with ground pictures of 2 x 2 pixels, one colour each."""
        data = bytearray(graphics_file({})[0])
        starts = []
        for c in colours:
            starts.append(len(data))
            data += struct.pack('<HHH4H', 2, 2, 0, *[c] * 4)
        struct.pack_into('<I', data, 0x34, len(data))
        data += struct.pack(f'<IHH{len(starts)}I', GROUND, 0, len(starts), *starts)
        struct.pack_into('<I', data, 0x30, len(data))
        return bytes(data)

    def test_reads_the_ground(self):
        f = s3gfx.GraphicsFile(self.game([RED, GREEN]))
        self.assertEqual(f.count(GROUND), 2)
        self.assertEqual(f.ground(1), [(0, 255, 0)] * 4)

    def test_a_short_ground_is_refused(self):
        f = s3gfx.GraphicsFile(self.game([RED]))
        f.data = f.data[:f.sections[GROUND][0] + 10]
        with self.assertRaises(s3gfx.FormatError):
            f.ground(0)

    def test_tiles_get_the_colours_of_the_game(self):
        os.mkdir(os.path.join(self.folder, 'GFX'))
        with open(os.path.join(self.folder, 'GFX', 'siedler3_00.f8007e01f.dat'), 'wb') as f:
            f.write(self.game([GREEN] * 37))
        checks = Image.new('L', (8, 8))
        checks.putdata([90 + 60 * ((x + y) % 2) for y in range(8) for x in range(8)])
        checks = checks.resize((768, 768), Image.NEAREST)
        for kind in make_ground.KINDS:
            Image.merge('RGB', [checks] * 3).save(os.path.join(self.folder, kind + '.png'))
            checks.save(os.path.join(self.folder, kind + '_h.png'))
        for scale in (2, 3):
            out = os.path.join(self.folder, 'out', 'ground.bin')
            with contextlib.redirect_stdout(io.StringIO()):
                make_ground.main([self.folder, self.folder, '--out', out, '--scale', str(scale)])
            with open(out, 'rb') as f:
                b = f.read()
            edge = 128 * scale
            self.assertEqual(struct.unpack_from('<2I', b), (edge, 11))
            self.assertEqual(len(b), 8 + 11 * 4 * edge * edge)
            first = {k: b[8 + i * 4 * edge * edge:][:4] for i, k in enumerate(make_ground.KINDS)}
            red, green, blue, height = first['sand']
            self.assertTrue(green > 2 * red and red == blue and height == 90, first['sand'])
            self.assertEqual(first['wasser'], bytes([90] * 4))      # keeps its own colours


if __name__ == '__main__':
    unittest.main()
