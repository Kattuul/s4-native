#!/usr/bin/env python3
"""Synthetic tests for tools/renderer-probe/fsr1_compare.py (AP 4K-05).

Pure-function tests only (metrics, PPM/raw IO, downscale derivation, crop finding, contact
sheet layout); they need no GPU, no SDL and no external binaries. Run:
    python3 tools/renderer-probe/test_fsr1_compare.py
"""

from __future__ import annotations

import math
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import fsr1_compare as fc


def solid(w: int, h: int, r: int, g: int, b: int) -> fc.Img:
    px = bytearray()
    for _ in range(w * h):
        px += bytes((r, g, b, 255))
    return fc.Img(w, h, bytes(px))


def gradient(w: int, h: int) -> fc.Img:
    px = bytearray()
    for y in range(h):
        for x in range(w):
            v = (x * 255) // max(1, w - 1)
            px += bytes((v, v, v, 255))
    return fc.Img(w, h, bytes(px))


class TestMetrics(unittest.TestCase):
    def test_psnr_identical_is_inf(self) -> None:
        a = gradient(16, 8)
        self.assertEqual(fc.psnr(a, a), math.inf)

    def test_psnr_known_value(self) -> None:
        # One channel value off by 1 in every pixel of a 2x1 image: MSE = 1/3 per channel set...
        # Build explicitly: all channels equal, every value differs by exactly d.
        a = solid(4, 4, 100, 100, 100)
        b = solid(4, 4, 101, 101, 101)
        # MSE over RGB = 1 (every channel differs by 1), PSNR = 10*log10(255^2/1)
        self.assertAlmostEqual(fc.psnr(a, b), 10.0 * math.log10(255.0 * 255.0), places=6)

    def test_psnr_size_mismatch(self) -> None:
        with self.assertRaises(ValueError):
            fc.psnr(solid(4, 4, 0, 0, 0), solid(8, 8, 0, 0, 0))

    def test_mae_and_max_and_pct(self) -> None:
        a = solid(2, 2, 10, 20, 30)
        b = solid(2, 2, 12, 20, 25)
        self.assertAlmostEqual(fc.mae(a, b), (2 + 0 + 5) / 3, places=6)
        self.assertEqual(fc.max_abs_diff(a, b), 5)
        self.assertAlmostEqual(fc.pct_within(a, b, 2), 100.0 * 8 / 12, places=6)
        self.assertAlmostEqual(fc.pct_within(a, b, 5), 100.0, places=6)

    def test_alpha_ignored(self) -> None:
        a = solid(2, 2, 10, 20, 30)
        px = bytearray(a.px)
        for i in range(3, len(px), 4):
            px[i] = 0
        b = fc.Img(a.w, a.h, bytes(px))
        self.assertEqual(fc.psnr(a, b), math.inf)

    def test_edge_mask_finds_edges(self) -> None:
        # A vertical step edge in the middle: mask must cover the edge columns, not the flat sides.
        w, h = 32, 8
        px = bytearray()
        for y in range(h):
            for x in range(w):
                v = 0 if x < w // 2 else 255
                px += bytes((v, v, v, 255))
        img = fc.Img(w, h, bytes(px))
        mask = fc.edge_mask(img, threshold=24, dilate=1)
        self.assertEqual(mask.size, (w, h))
        px_map = mask.load()
        mid = w // 2
        self.assertEqual(px_map[mid, 3], 255)  # on the edge
        self.assertEqual(px_map[mid - 1, 3], 255)  # dilated neighbour
        self.assertEqual(px_map[2, 3], 0)  # flat area far away
        self.assertEqual(px_map[w - 3, 3], 0)

    def test_psnr_masked_only_counts_mask(self) -> None:
        from PIL import Image as PILImage

        a = solid(4, 4, 50, 50, 50)
        b = solid(4, 4, 60, 60, 60)
        mask = PILImage.new("L", (4, 4), 0)
        mask.putpixel((0, 0), 255)
        # Only pixel 0 counts; it differs by 10 in every channel -> same PSNR as the global one.
        self.assertAlmostEqual(fc.psnr_masked(a, b, mask), fc.psnr(a, b), places=6)
        empty = PILImage.new("L", (4, 4), 0)
        self.assertEqual(fc.psnr_masked(a, b, empty), math.inf)

    def test_metric_row_keys(self) -> None:
        a = gradient(8, 8)
        row = fc.metric_row(a, a, fc.edge_mask(a))
        for key in ("psnr_db", "psnr_edge_db", "mae", "max_abs", "pct_within_1", "pct_within_2"):
            self.assertIn(key, row)
        self.assertEqual(row["max_abs"], 0)
        self.assertEqual(row["psnr_db"], math.inf)


class TestIO(unittest.TestCase):
    def test_ppm_roundtrip(self) -> None:
        w, h = 3, 2
        ppm = f"P6\n{w} {h}\n255\n".encode()
        for i in range(w * h):
            ppm += bytes((i, i + 1, i + 2))
        img = fc.parse_ppm(ppm)
        self.assertEqual((img.w, img.h), (w, h))
        self.assertEqual(img.px[0:4], bytes((0, 1, 2, 255)))
        self.assertEqual(img.px[4:8], bytes((1, 2, 3, 255)))

    def test_ppm_rejects_bad(self) -> None:
        with self.assertRaises(ValueError):
            fc.parse_ppm(b"P3\n1 1\n255\n0 0 0")
        with self.assertRaises(ValueError):
            fc.parse_ppm(b"P6\n2 2\n255\n\x00\x01")
        with self.assertRaises(ValueError):
            fc.parse_ppm(b"P6\n1 1\n100\n\x00\x00\x00")

    def test_read_auto_raw_and_ppm(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            raw = Path(td) / "a.raw"
            raw.write_bytes(bytes(range(16)))
            img = fc.Img.read_auto(raw, 2, 2)
            self.assertEqual((img.w, img.h), (2, 2))
            self.assertEqual(img.px, bytes(range(16)))
            with self.assertRaises(ValueError):
                fc.Img.read_auto(raw)  # raw without size
            ppm = Path(td) / "b.ppm"
            ppm.write_bytes(b"P6\n1 1\n255\n\x07\x08\x09")
            img2 = fc.Img.read_auto(ppm)
            self.assertEqual(img2.px, bytes((7, 8, 9, 255)))

    def test_read_raw_size_mismatch(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            raw = Path(td) / "a.raw"
            raw.write_bytes(b"\x00" * 10)
            with self.assertRaises(ValueError):
                fc.Img.read_raw(raw, 4, 4)


class TestDerivationAndSheets(unittest.TestCase):
    def test_downscale_box_halves(self) -> None:
        # A 4x4 image with 2x2 constant blocks box-downscaled to 2x2 must reproduce the blocks.
        px = bytearray()
        blocks = [(10, 20, 30), (40, 50, 60), (70, 80, 90), (100, 110, 120)]
        for y in range(4):
            for x in range(4):
                r, g, b = blocks[(y // 2) * 2 + (x // 2)]
                px += bytes((r, g, b, 255))
        img = fc.Img(4, 4, bytes(px))
        small = fc.downscale_box(img, 2, 2)
        self.assertEqual((small.w, small.h), (2, 2))
        for i, (r, g, b) in enumerate(blocks):
            self.assertEqual(small.px[i * 4 : i * 4 + 3], bytes((r, g, b)))

    def test_find_crops_deterministic_and_inside(self) -> None:
        img = gradient(64, 48)
        crops = fc.find_crops(img, n=3, size=16)
        self.assertEqual(len(crops), 3)
        again = fc.find_crops(img, n=3, size=16)
        self.assertEqual(crops, again)
        for x, y, w, h in crops:
            self.assertGreaterEqual(x, 0)
            self.assertGreaterEqual(y, 0)
            self.assertLessEqual(x + w, 64)
            self.assertLessEqual(y + h, 48)

    def test_contact_sheet_writes_png(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            out = Path(td) / "sheet.png"
            rows = [("reference", gradient(32, 24)), ("method", solid(32, 24, 1, 2, 3))]
            fc.contact_sheet(rows, [(0, 0, 8, 8), (16, 8, 8, 8)], out, zoom=2, full_width=64)
            self.assertTrue(out.exists())
            from PIL import Image as PILImage

            with PILImage.open(out) as im:
                self.assertEqual(im.format, "PNG")
                self.assertGreater(im.width, 100)
                self.assertGreater(im.height, 24)

    def test_write_metrics(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            out = Path(td)
            res = [fc.CaseResult("c", "fsr1", "gpu", {"psnr_db": 40.0, "psnr_edge_db": 30.0, "mae": 1.5, "max_abs": 7, "pct_within_1": 90.0, "pct_within_2": 99.0}, "note")]
            fc.write_metrics(out, res)
            csv = (out / "metrics.csv").read_text()
            self.assertIn("case,method,backend,psnr_db", csv)
            self.assertIn("c,fsr1,gpu,40.000,30.000", csv)
            self.assertTrue((out / "metrics.md").exists())


class TestCli(unittest.TestCase):
    def test_parse_size_and_crops(self) -> None:
        self.assertEqual(fc.parse_size("3840x2160"), (3840, 2160))
        self.assertEqual(fc.parse_crops("1,2,3,4;5,6,7,8"), [(1, 2, 3, 4), (5, 6, 7, 8)])
        self.assertIsNone(fc.parse_crops(None))

    def test_main_requires_subcommand(self) -> None:
        with self.assertRaises(SystemExit):
            fc.main([])


if __name__ == "__main__":
    unittest.main(verbosity=2)
