#!/usr/bin/env python3
"""Synthetic tests for tools/renderer-probe/analyze_game.py (AP 4K-01): made-up CSV rows only,
no game, no local paths. Run: python3 tools/renderer-probe/test_analyze_game.py"""
import contextlib
import io
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import analyze_game

HEADER = ("kind,seq,guest_w,guest_h,tex_w,tex_h,win_w,win_h,compose_ms,update_ms,render_ms,"
          "present_ms,total_ms,cpu_proc_ms,cpu_guest_ms,rss_kb,detail")

# Column index per name in the 17-column schema (kind is column 0).
COL = {"seq": 1, "guest_w": 2, "guest_h": 3, "tex_w": 4, "tex_h": 5, "win_w": 6, "win_h": 7,
       "compose_ms": 8, "update_ms": 9, "render_ms": 10, "present_ms": 11, "total_ms": 12,
       "cpu_proc_ms": 13, "cpu_guest_ms": 14, "rss_kb": 15, "detail": 16}


def row(kind, **cols):
    """One CSV row of exactly 17 columns; unset columns stay empty."""
    fields = [""] * 17
    fields[0] = kind
    for k, v in cols.items():
        fields[COL[k]] = str(v)
    return ",".join(fields)


def frame(seq, compose, total, rss, win=(1280, 720), tex=(1600, 1200), guest=(800, 600), scene=3):
    cols = dict(seq=seq, guest_w=guest[0], guest_h=guest[1], tex_w=tex[0], tex_h=tex[1],
                win_w=win[0], win_h=win[1], update_ms="2.000", render_ms="0.500",
                present_ms="13.000", total_ms=total, cpu_proc_ms="4.000", cpu_guest_ms="1.000",
                rss_kb=rss, detail=f"scene={scene}")
    if compose:
        cols["compose_ms"] = compose
    return row("frame", **cols)


CSV = "\n".join([
    HEADER,
    row("info", rss_kb=12000, detail="reason=start renderer=opengl output=1920x1080 window=1280x720 "
        "logical=1600x1200letterbox display=1920x1080@74.99Hz vsync=1"),
    frame(1, "1.500", "17.000", 12100),
    frame(1, "", "14.000", 12100),          # redraw: same seq, no composition
    frame(2, "2.500", "19.000", 12200),
    frame(2, "", "14.500", 12200),          # redraw
    frame(3, "1.000", "15.000", 12300),
    row("pack", seq=13, total_ms="12.345", rss_kb=12500,
        detail="file=13.s3hd season=none bytes=135115704 items=824"),
    row("ground", seq=0, total_ms="3.210", rss_kb=12600,
        detail="file=kacheln_2.bin season=none bytes=2883592 items=0"),
    "",
])


class AnalyzeGameTest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.path = os.path.join(self.dir.name, "perf.csv")
        with open(self.path, "w") as f:
            f.write(CSV)

    def tearDown(self):
        self.dir.cleanup()

    def test_parse_groups_by_kind(self):
        rows = analyze_game.parse(self.path)
        self.assertEqual(len(rows["info"]), 1)
        self.assertEqual(len(rows["frame"]), 5)
        self.assertEqual(len(rows["pack"]), 1)
        self.assertEqual(len(rows["ground"]), 1)

    def test_split_frames_detects_redraws_by_seq(self):
        rows = analyze_game.parse(self.path)
        new, redraw = analyze_game.split_frames(rows["frame"])
        self.assertEqual([r["seq"] for r in new], ["1", "2", "3"])
        self.assertEqual([r["seq"] for r in redraw], ["1", "2"])

    def test_compose_stats_skip_empty_redraw_cells(self):
        rows = analyze_game.parse(self.path)
        new, redraw = analyze_game.split_frames(rows["frame"])
        self.assertEqual(analyze_game.nums(new, "compose_ms"), [1.5, 2.5, 1.0])
        self.assertEqual(analyze_game.nums(redraw, "compose_ms"), [])
        st = analyze_game.stats(analyze_game.nums(new, "total_ms"))
        self.assertEqual(st["n"], 3)
        self.assertEqual(st["median"], 17.0)
        self.assertEqual(st["min"], 15.0)
        self.assertEqual(st["max"], 19.0)

    def test_stats_empty_and_percentiles(self):
        self.assertIsNone(analyze_game.stats([]))
        st = analyze_game.stats([1.0, 2.0, 3.0, 4.0])
        self.assertEqual(st["median"], 2.5)
        self.assertEqual(st["p95"], 3.85)
        self.assertEqual(st["max"], 4.0)

    def test_report_prints_all_kinds(self):
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            analyze_game.report(self.path)
        text = buf.getvalue()
        self.assertIn("reason=start renderer=opengl", text)
        self.assertIn("display=1920x1080@74.99Hz vsync=1", text)
        self.assertIn("frames: 5 drawn (3 new guest frames, 2 redraws)", text)
        self.assertIn("new guest frames:", text)
        self.assertIn("redraws:", text)
        self.assertIn("pack: seq=13 load_ms=12.345", text)
        self.assertIn("file=13.s3hd season=none bytes=135115704 items=824", text)
        self.assertIn("ground: seq=0 load_ms=3.210", text)
        self.assertIn("rss_kb", text)
        self.assertIn("max=12300", text)
        self.assertIn("window sizes: [('1280', '720')]", text)
        self.assertIn("texture sizes: [('1600', '1200')]", text)

    def test_main_requires_a_file(self):
        self.assertEqual(analyze_game.main(["analyze_game.py"]), 2)
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            rc = analyze_game.main(["analyze_game.py", self.path])
        self.assertEqual(rc, 0)
        self.assertIn("file: " + self.path, buf.getvalue())


if __name__ == "__main__":
    unittest.main()
