#!/usr/bin/env python3
"""Tests for the packs of large graphics, with made-up pictures and a stand-in for upscayl-bin: needs only Pillow.
   tools/hd/test_packs.py"""
import contextlib
import io
import json
import os
import shlex
import struct
import sys
import tempfile
import unittest
from unittest import mock

from PIL import Image

import make_ground
import make_packs
import blender_pack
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

# Writes the pictures at half the requested size: the pack maker must refuse them, not crop blindly.
WRONG_SIZE_UPSCALER = '''
import os, sys
from PIL import Image
a = dict(zip(sys.argv[1::2], sys.argv[2::2]))
for n in os.listdir(a['-i']):
    im = Image.open(os.path.join(a['-i'], n))
    s = max(1, int(a['-s']) // 2)
    im.resize((im.width * s, im.height * s), Image.NEAREST).save(os.path.join(a['-o'], n))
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
    """{(kind, offset): (clothes, sequence, picture, x, y, w, h, pixels)}; accepts both pack formats."""
    with open(path, 'rb') as f:
        b = f.read()
    n = struct.unpack_from('<I', b, 8)[0]
    assert b[:8] in (b'S3HD0001', b'S3HD0002'), b[:8]
    r = {}
    for i in range(n):
        o, clothes, kind, s, j, _, x, y, w, h, at, _ = struct.unpack_from('<IIHHHHhhHHQQ', b, 16 + 40 * i)
        assert at % 4 == 0
        size = w * h * (1 if not kind else 6 if clothes else 4)
        assert at + size <= len(b)
        r[kind, o] = clothes, s, j, x, y, w, h, b[at:at + size]
    return r


def pack_factor(path):
    """The factor a pack declares: S3HD0001 means 2 (and its fourth header word is 0), S3HD0002 carries it as u32."""
    with open(path, 'rb') as f:
        b = f.read(16)
    if b[:8] == b'S3HD0001':
        assert struct.unpack_from('<I', b, 12)[0] == 0
        return 2
    assert b[:8] == b'S3HD0002', b[:8]
    return struct.unpack_from('<I', b, 12)[0]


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


class PackMaker(unittest.TestCase):
    """Builds a synthetic game folder and lets the pack maker run on it with the stand-in upscaler."""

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

    def make(self, n, sections, command=None, season=None, factor=None, out=None):
        data, at = graphics_file(sections)
        with open(os.path.join(self.dir, 'game', 'Gfx', f'Siedler3_{n}.f8007e01f.dat'), 'wb') as f:
            f.write(data)
        extra = ['--season', season] if season else []
        if factor is not None:
            extra += ['--factor', str(factor)]
        out = out or self.out
        with contextlib.redirect_stdout(io.StringIO()) as text:
            make_packs.main([os.path.join(self.dir, 'game'), '--out', out, '--files', n, '--jobs', '2',
                             '--upscayl', command or self.command] + extra)
        out = os.path.join(out, season) if season else out
        return read_pack(os.path.join(out, n + '.s3hd')), at, text.getvalue()


class Packs(PackMaker):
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


class Factors(PackMaker):
    """The --factor option: headers, dimensions, clear failures and repeatability (AP 4K-04)."""

    def setUp(self):
        super().setUp()
        self.sections = {FIGURE: [[graphic([[GREEN] * 12 for _ in range(10)], -5, -7, '<H')]],
                         SHADOW: [[graphic([[1] * 8] * 6, 3, 4, None)]]}

    def path(self, n='13', out=None):
        return os.path.join(out or self.out, n + '.s3hd')

    def test_factor_2_is_the_default_and_bit_compatible(self):
        self.make('13', self.sections)
        other = os.path.join(self.dir, 'hd-explicit')
        self.make('13', self.sections, factor=2, out=other)
        with open(self.path(), 'rb') as f:
            a = f.read()
        with open(self.path(out=other), 'rb') as f:
            b = f.read()
        self.assertEqual(a, b, 'default and explicit --factor 2 must write the same bytes')
        self.assertEqual(a[:8], b'S3HD0001')
        self.assertEqual(struct.unpack_from('<I', a, 12)[0], 0, 'S3HD0001 keeps its fourth header word at 0')
        self.assertEqual(pack_factor(self.path()), 2)

    def test_factor_3_writes_s3hd0002_with_the_factor(self):
        self.make('13', self.sections, factor=3)
        with open(self.path(), 'rb') as f:
            b = f.read(16)
        self.assertEqual(b[:8], b'S3HD0002')
        self.assertEqual(struct.unpack_from('<I', b, 8)[0], 2, 'two graphics in the pack')
        self.assertEqual(struct.unpack_from('<I', b, 12)[0], 3, 'the factor as little-endian u32')
        self.assertEqual(pack_factor(self.path()), 3)

    def test_factor_3_dimensions_and_position(self):
        pack, at, _ = self.make('13', self.sections, factor=3)
        clothes, s, j, x, y, w, h, px = pack[1, at[FIGURE][0][0]]
        self.assertEqual((x, y, w, h), (-5, -7, 36, 30), 'three times the game graphic of 12 x 10 at (-5, -7)')
        self.assertEqual(px, bytes([0, 255, 0, 255]) * (36 * 30))
        self.assertEqual(pack[0, at[SHADOW][0][0]][3:], (3, 4, 24, 18, b'\xff' * (24 * 18)))

    def test_invalid_factors_are_refused(self):
        for bad in (0, 1, 4, 5):
            with self.assertRaises(SystemExit, msg=f'factor {bad}'):
                self.make('13', self.sections, factor=bad)
        make_packs.factor = 5
        try:
            with self.assertRaisesRegex(SystemExit, 'invalid factor'):
                make_packs.make('13', os.path.join(self.dir, 'game'), self.out, 1, [])
        finally:
            make_packs.factor = 2

    def test_a_wrong_sized_upscaler_output_fails_clearly(self):
        wrong = os.path.join(self.dir, 'wrong.py')
        with open(wrong, 'w') as f:
            f.write(WRONG_SIZE_UPSCALER)
        with self.assertRaisesRegex(SystemExit, 'expected'):
            self.make('13', self.sections, command=shlex.join([sys.executable, wrong]))
        self.assertFalse(os.path.exists(self.path()), 'no pack may be written from wrong-sized pictures')

    def test_an_existing_pack_of_another_factor_is_refused(self):
        self.make('13', self.sections)                  # a 2x pack lies in the output folder
        with open(self.path(), 'rb') as f:
            old = f.read()
        with self.assertRaisesRegex(SystemExit, 'factor'):
            self.make('13', self.sections, factor=3)     # must not skip or overwrite it silently
        with open(self.path(), 'rb') as f:
            self.assertEqual(f.read(), old, 'the existing pack stays untouched')
        other = os.path.join(self.dir, 'hd3')
        self.make('13', self.sections, factor=3, out=other)
        with self.assertRaisesRegex(SystemExit, 'factor'):
            self.make('13', self.sections, factor=2, out=other)

    def test_factor_3_is_repeatable(self):
        self.make('13', self.sections, factor=3)
        with open(self.path(), 'rb') as f:
            first = f.read()
        _, _, text = self.make('13', self.sections, factor=3)
        self.assertIn('is there already', text)
        with open(self.path(), 'rb') as f:
            self.assertEqual(f.read(), first, 'a finished pack is kept')
        other = os.path.join(self.dir, 'hd3b')
        self.make('13', self.sections, factor=3, out=other)
        with open(self.path(out=other), 'rb') as f:
            self.assertEqual(f.read(), first, 'the same input gives the same pack')


class PortionCache(PackMaker):
    """The portion cache below out/work: a restart reuses finished portions only with the same factor.
    The enlargement itself is replaced by a stand-in that logs every portion call with its factor and writes
    portions whose pixels carry the run's tag, so a reused portion is recognisable in the finished pack."""

    COUNT = 241     # graphics in file 13: two portions, because a building file's portion holds 240

    def setUp(self):
        super().setUp()
        self.sections = {SHADOW: [[graphic([[1] * 8] * 6, 3 + i % 10, 4 + i // 10, None) for i in range(self.COUNT)]]}
        self.calls = []
        self.tag = 0
        self.abort_at = None

    def fake_portion(self, pool, todo, target, work, command):
        """Stand-in for portion: notes (portion, factor), aborts in portion `abort_at`, else writes a portion
        whose single entry has factor-sized dimensions and pixels of this run's tag."""
        i = int(os.path.basename(target))
        self.calls.append((i, make_packs.factor))
        if self.abort_at is not None and i >= self.abort_at:
            raise SystemExit(f'simulated abort in portion {i}')
        data = bytes([self.tag]) * (make_packs.factor * 2)
        with open(target + '.bin', 'wb') as f:
            f.write(data + bytes(-len(data) % 4))
        with open(target + '.json', 'w') as f:
            json.dump([[(0, 1000 + i, 0, 0, i), (i, 0, make_packs.factor, 2), 0]], f)

    def start(self, factor, out, tag, abort_at=None):
        """Makes file 13 at `factor` into `out` with the portion stand-in, aborting in portion `abort_at`.
        Returns the logged (portion, factor) calls."""
        self.calls, self.tag, self.abort_at = [], tag, abort_at
        with open(os.path.join(self.dir, 'game', 'Gfx', 'Siedler3_13.f8007e01f.dat'), 'wb') as f:
            f.write(graphics_file(self.sections)[0])
        with mock.patch.object(make_packs, 'portion', self.fake_portion):
            with contextlib.redirect_stdout(io.StringIO()):
                make_packs.main([os.path.join(self.dir, 'game'), '--out', out, '--files', '13', '--jobs', '2',
                                 '--factor', str(factor)])
        return self.calls

    def check_pack(self, out, factor, tags):
        """The pack declares `factor`; portion i's entry has factor-sized dimensions and pixels of `tags[i]`."""
        path = os.path.join(out, '13.s3hd')
        self.assertEqual(pack_factor(path), factor)
        pack = read_pack(path)
        self.assertEqual(len(pack), 2, 'one entry per portion')
        for i, tag in enumerate(tags):
            clothes, s, j, x, y, w, h, px = pack[0, 1000 + i]
            self.assertEqual((w, h), (factor, 2), f'portion {i} at factor {factor}')
            self.assertEqual(px, bytes([tag]) * (factor * 2), f'portion {i} at factor {factor}')

    def test_restart_with_another_factor_recomputes_the_finished_portion(self):
        """After an abort, a restart with another factor must enlarge every portion anew: the finished portion
        was made with the other factor and may never be read."""
        for first, second in ((2, 3), (3, 2)):
            with self.subTest(first=first, second=second):
                out = os.path.join(self.dir, f'hd-{first}-{second}')
                with self.assertRaises(SystemExit):
                    self.start(first, out, tag=0xA0 + first, abort_at=1)
                calls = self.start(second, out, tag=0xB0 + second)
                self.assertEqual(calls, [(0, second), (1, second)], 'no portion may be reused across factors')
                self.check_pack(out, second, [0xB0 + second] * 2)

    def test_restart_with_the_same_factor_reuses_the_finished_portion(self):
        """With the same factor a restart keeps the finished portion: only the missing one is made anew,
        and the pack still carries the first run's pixels for it."""
        out = os.path.join(self.dir, 'hd-same')
        with self.assertRaises(SystemExit):
            self.start(2, out, tag=0xA2, abort_at=1)
        calls = self.start(2, out, tag=0xB2)
        self.assertEqual(calls, [(1, 2)], 'only the missing portion may be recomputed')
        self.check_pack(out, 2, [0xA2, 0xB2])

    def test_a_workdir_without_factor_in_its_name_is_not_reused(self):
        """A work/<file> folder left by an older version (no factor in its name) is never read, whatever
        factor its portions were made with; it stays untouched."""
        out = os.path.join(self.dir, 'hd-old')
        blind = os.path.join(out, 'work', '13')
        os.makedirs(blind)
        with open(os.path.join(blind, '000.bin'), 'wb') as f:
            f.write(bytes([0xEE]) * 6 + bytes(2))
        with open(os.path.join(blind, '000.json'), 'w') as f:
            json.dump([[(0, 1000, 0, 0, 0), (0, 0, 3, 2), 0]], f)
        calls = self.start(2, out, tag=0xB2)
        self.assertEqual(calls, [(0, 2), (1, 2)], 'the old folder must not supply a portion')
        self.check_pack(out, 2, [0xB2, 0xB2])
        with open(os.path.join(blind, '000.json')) as f:
            self.assertEqual(json.load(f), [[[0, 1000, 0, 0, 0], [0, 0, 3, 2], 0]], 'the old folder stays untouched')


def write_base_pack(path, entries, factor=2):
    """A synthetic pack: entries are (offset, clothes, kind, sequence, picture, x, y, w, h, pixels)."""
    with open(path, 'wb') as f:
        if factor == 2:
            f.write(b'S3HD0001' + struct.pack('<II', len(entries), 0))
        else:
            f.write(b'S3HD0002' + struct.pack('<II', len(entries), factor))
        at = 16 + 40 * len(entries)
        body = b''
        for offset, clothes, kind, seq, pic, x, y, w, h, px in entries:
            body += bytes((-(at + len(body))) % 4)
            f.write(struct.pack('<IIHHHHhhHHQQ', offset, clothes, kind, seq, pic, 0, x, y, w, h, at + len(body), 0))
            body += px
        f.write(body)


class BlenderPack(unittest.TestCase):
    """The export of own renderings into a pack at factor 2 or 3 (AP 4K-04), with synthetic pictures."""

    CANVAS, ANCHOR, SCALE = (20, 10), (5, 4), 6
    RECT = 12, 12, 60, 42       # in rendered pixels: the game's (2, 2) to (10, 7)
    COLOUR = 10, 20, 30, 255

    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir = d.name
        self.base = os.path.join(d.name, 'base.s3hd')
        self.out = os.path.join(d.name, 'out.s3hd')
        # One picture and one shadow; the picture of sequence 13 carries clothes (player colour).
        write_base_pack(self.base, [
            (100, 0, 1, 13, 0, 1, 2, 3, 4, bytes(3 * 4 * 4)),
            (200, 0, 0, 16, 0, 5, 6, 7, 8, bytes(7 * 8)),
            (300, 300, 1, 10, 0, 0, 0, 2, 2, bytes(2 * 2 * 6)),
        ])
        self.picture('figur.png', self.COLOUR)
        self.picture('schatten.png', (0, 0, 0, 255))
        self.picture('licht.png', None, 100)
        self.picture('anteil.png', None, 200)

    def picture(self, name, colour, grey=None):
        """A rendered PNG of canvas * scale: a transparent plane with an opaque rectangle, or a grey plane."""
        size = self.CANVAS[0] * self.SCALE, self.CANVAS[1] * self.SCALE
        if colour:
            im = Image.new('RGBA', size, (0, 0, 0, 0))
            im.paste(colour, self.RECT)
        else:
            im = Image.new('L', size, grey)
        im.save(os.path.join(self.dir, name))

    def plan(self, entries, scale=None):
        path = os.path.join(self.dir, 'plan.json')
        with open(path, 'w') as f:
            json.dump({'render_scale': self.SCALE if scale is None else scale, 'entries': entries}, f)
        return path

    def export(self, entries, factor, keep=False, scale=None, base=None):
        args = [base or self.base, self.plan(entries, scale), '--factor', str(factor), '--out', self.out]
        if keep:
            args.append('--keep-unplanned')
        with contextlib.redirect_stdout(io.StringIO()):
            blender_pack.main(args)
        return self.out

    def entry(self, kind, seq, pic=0):
        return {'kind': kind, 'sequence': seq, 'picture': pic, 'image': 'figur.png' if kind else 'schatten.png',
                'canvas': list(self.CANVAS), 'anchor': list(self.ANCHOR)}

    def test_factor_3_header_anchor_and_pixels(self):
        out = self.export([self.entry(1, 13), self.entry(0, 16)], 3)
        self.assertEqual(pack_factor(out), 3)
        with open(out, 'rb') as f:
            self.assertEqual(f.read(8), b'S3HD0002')
        pack = read_pack(out)
        self.assertEqual(len(pack), 2, 'a partial pack: only the planned entries')
        clothes, s, j, x, y, w, h, px = pack[1, 100]
        self.assertEqual((clothes, s, j), (0, 13, 0))
        self.assertEqual((x, y, w, h), (-3, -2, 24, 15), 'crop // 3 - anchor, three times the game rectangle')
        self.assertEqual(px, bytes(self.COLOUR) * (24 * 15))
        self.assertEqual(pack[0, 200][3:], (-3, -2, 24, 15, b'\xff' * (24 * 15)), 'a shadow keeps only its coverage')

    def test_factor_2_writes_s3hd0001_as_before(self):
        out = self.export([self.entry(1, 13)], 2)
        self.assertEqual(pack_factor(out), 2)
        with open(out, 'rb') as f:
            b = f.read(16)
        self.assertEqual(b[:8], b'S3HD0001')
        self.assertEqual(struct.unpack_from('<I', b, 12)[0], 0)
        pack = read_pack(out)
        self.assertEqual(pack[1, 100][3:7], (-3, -2, 16, 10), 'crop // 2 - anchor at factor 2')
        self.assertEqual(pack[1, 100][7], bytes(self.COLOUR) * (16 * 10))

    def test_clothes_need_light_and_share(self):
        entry = self.entry(1, 10)
        with self.assertRaisesRegex(SystemExit, 'clothes'):
            self.export([entry], 3)
        entry.update(light='licht.png', share='anteil.png')
        out = self.export([entry], 3)
        pack = read_pack(out)
        clothes, s, j, x, y, w, h, px = pack[1, 300]
        self.assertEqual(clothes, 300, 'the clothes offset stays the key of the player-coloured graphic')
        self.assertEqual(len(px), w * h * 6)
        self.assertEqual(px[4 * w * h:], bytes([100, 200]) * (w * h), 'brightness and share interleaved behind RGBA')

    def test_light_without_clothes_is_refused(self):
        entry = self.entry(1, 13)
        entry.update(light='licht.png', share='anteil.png')
        with self.assertRaisesRegex(SystemExit, 'clothes'):
            self.export([entry], 3)

    def test_wrong_picture_size_fails(self):
        im = Image.new('RGBA', (10, 10), self.COLOUR)
        im.save(os.path.join(self.dir, 'figur.png'))
        with self.assertRaisesRegex(SystemExit, 'expected'):
            self.export([self.entry(1, 13)], 3)
        self.assertFalse(os.path.exists(self.out))

    def test_unknown_and_duplicate_keys_fail(self):
        with self.assertRaisesRegex(SystemExit, 'no entry'):
            self.export([self.entry(1, 99)], 3)
        with self.assertRaisesRegex(SystemExit, 'twice'):
            self.export([self.entry(1, 13), self.entry(1, 13)], 3)

    def test_an_empty_picture_fails(self):
        Image.new('RGBA', (self.CANVAS[0] * self.SCALE, self.CANVAS[1] * self.SCALE), (0, 0, 0, 0)).save(
            os.path.join(self.dir, 'figur.png'))
        with self.assertRaisesRegex(SystemExit, 'no pixel'):
            self.export([self.entry(1, 13)], 3)

    def test_render_scale_must_be_a_multiple_of_the_factor(self):
        for scale, factor in ((4, 3), (5, 2), (0, 2)):
            with self.subTest(scale=scale, factor=factor):
                with self.assertRaisesRegex(SystemExit, 'render_scale'):
                    self.export([self.entry(1, 13)], factor, scale=scale)

    def test_keep_unplanned_copies_the_rest_only_at_the_same_factor(self):
        out = self.export([self.entry(1, 13)], 2, keep=True)
        pack = read_pack(out)
        self.assertEqual(len(pack), 3, 'the planned entry plus the two unplanned ones')
        self.assertEqual(pack[0, 200][3:7], (5, 6, 7, 8), 'an unplanned entry keeps its place and size')
        self.assertEqual(pack[0, 200][7], bytes(7 * 8), 'and its pixels')
        with self.assertRaisesRegex(SystemExit, 'keep-unplanned'):
            self.export([self.entry(1, 13)], 3, keep=True)

    def test_keep_unplanned_copies_the_pictures_of_a_moving_graphic(self):
        # A moving shadow (kind from 0x80) has one byte per pixel like any other shadow.
        write_base_pack(self.base, [
            (100, 0, 1, 13, 0, 1, 2, 3, 4, bytes(3 * 4 * 4)),
            (200, 0, 0x81, 16, 0, 5, 6, 2, 2, b'\1\2\3\4'),
            (200, 0, 0x41, 16, 0, 5, 6, 1, 1, b'\5\6\7\x08'),
        ])
        out = self.export([self.entry(1, 13)], 2, keep=True)
        with open(out, 'rb') as f:
            b = f.read()
        self.assertEqual(struct.unpack_from('<H', b, 16 + 40 + 8)[0], 0x81)
        self.assertEqual(b[-8:], b'\1\2\3\4\5\6\7\x08')

    def test_the_same_input_gives_the_same_pack(self):
        self.export([self.entry(1, 13), self.entry(0, 16)], 3)
        with open(self.out, 'rb') as f:
            first = f.read()
        other = os.path.join(self.dir, 'out2.s3hd')
        with contextlib.redirect_stdout(io.StringIO()):
            blender_pack.main([self.base, self.plan([self.entry(1, 13), self.entry(0, 16)]),
                               '--factor', '3', '--out', other])
        with open(other, 'rb') as f:
            self.assertEqual(f.read(), first)

    def test_an_entry_may_override_render_scale(self):
        # A pipeline that pre-reduced its channel pictures to the target size plans render_scale = factor.
        size = self.CANVAS[0] * 3, self.CANVAS[1] * 3
        im = Image.new('RGBA', size, (0, 0, 0, 0))
        im.paste(self.COLOUR, (6, 6, 30, 21))      # dasselbe Rechteck wie in 6×-Pixeln (12, 12, 60, 42)
        im.save(os.path.join(self.dir, 'klein.png'))
        Image.new('L', size, 100).save(os.path.join(self.dir, 'licht3.png'))
        Image.new('L', size, 200).save(os.path.join(self.dir, 'anteil3.png'))
        entry = {'kind': 1, 'sequence': 10, 'picture': 0, 'image': 'klein.png', 'canvas': list(self.CANVAS),
                 'anchor': list(self.ANCHOR), 'light': 'licht3.png', 'share': 'anteil3.png', 'render_scale': 3}
        out = self.export([entry], 3)
        clothes, s, j, x, y, w, h, px = read_pack(out)[1, 300]
        self.assertEqual((x, y, w, h), (-3, -2, 24, 15), 'wie der 6×-Plan, nur ohne Verkleinerung')
        self.assertEqual(px[:4 * w * h], bytes(self.COLOUR) * (w * h))
        self.assertEqual(px[4 * w * h:], bytes([100, 200]) * (w * h))
        with self.assertRaisesRegex(SystemExit, 'render_scale'):
            self.export([dict(entry, render_scale=4)], 3)

    def test_a_plan_for_another_file_is_refused(self):
        base13 = os.path.join(self.dir, '13.s3hd')
        write_base_pack(base13, [(100, 0, 1, 13, 0, 1, 2, 3, 4, bytes(3 * 4 * 4))])
        plan = self.plan([self.entry(1, 13)])
        with open(plan) as f:
            p = json.load(f)
        p['file'] = '23'
        with open(plan, 'w') as f:
            json.dump(p, f)
        with self.assertRaisesRegex(SystemExit, 'file 23'):
            blender_pack.main([base13, plan, '--factor', '3', '--out', self.out])
        self.assertFalse(os.path.exists(self.out))
        p['file'] = '13'
        with open(plan, 'w') as f:
            json.dump(p, f)
        with contextlib.redirect_stdout(io.StringIO()):
            blender_pack.main([base13, plan, '--factor', '3', '--out', self.out])
        self.assertEqual(pack_factor(self.out), 3)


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
