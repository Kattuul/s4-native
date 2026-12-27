#!/usr/bin/env python3
"""Analyze a real-game measurement CSV written by s3play with S4_PERF_CSV=<path> (AP 4K-01).

The CSV has one header and three row kinds (column `kind`), see s3/play/src/perf.rs:
  info   — output state SDL reports (renderer, output/window size, logical presentation,
           display mode with Hz, VSync readback) at start and on display changes
  frame  — one drawn frame: guest frame sequence, guest/texture/window sizes, the front-end
           phases (compose, update, render, present, total) in ms, process and main-guest-thread
           CPU deltas since the previous frame row, resident set size
  pack   — one pack file read on first use (.s3hd graphics packs); total_ms is the load time
  ground — one own-ground tile file read; total_ms is the load time

Reports per file: the info rows, frame statistics split into new guest frames vs redraws
(a redraw repeats the previous row's seq and reuses the cached composed frame, so its
compose_ms is empty), the pack/ground load rows, and the sizes seen. All times are CPU-side
call times around the SDL calls, not GPU completion; cpu_proc_ms is the whole process and
cpu_guest_ms the process minus the window (main) thread, i.e. all guest threads plus the
audio mixer. Diagnostic output is English only (debug output, cf. AGENTS.md).

Usage: python3 tools/renderer-probe/analyze_game.py <csv> [<csv>...]
"""
import csv
import statistics
import sys

PHASES = ("compose_ms", "update_ms", "render_ms", "present_ms", "total_ms", "cpu_proc_ms", "cpu_guest_ms")


def parse(path):
    """The CSV rows grouped by kind; every row is a dict of strings (empty when not applicable)."""
    rows = {}
    with open(path, newline="") as f:
        for r in csv.DictReader(f):
            rows.setdefault(r["kind"], []).append(r)
    return rows


def nums(rows, col):
    """The numeric values of one column, skipping empty and unparseable cells."""
    out = []
    for r in rows:
        v = (r.get(col) or "").strip()
        if v:
            try:
                out.append(float(v))
            except ValueError:
                pass
    return out


def stats(v):
    """n, min, median, p95, p99, max, mean of a list; None when empty."""
    if not v:
        return None
    s = sorted(v)

    def pct(p):
        k = (len(s) - 1) * p / 100.0
        f = int(k)
        c = min(f + 1, len(s) - 1)
        return s[f] + (s[c] - s[f]) * (k - f)

    return {"n": len(s), "min": s[0], "median": statistics.median(s), "p95": pct(95), "p99": pct(99),
            "max": s[-1], "mean": statistics.fmean(s)}


def split_frames(frames):
    """(new guest frames, redraws): a redraw repeats the previous frame row's seq."""
    new, redraw, prev = [], [], None
    for r in frames:
        seq = r["seq"]
        (redraw if seq == prev else new).append(r)
        prev = seq
    return new, redraw


def fmt(st):
    return (f"n={st['n']} min={st['min']:.3f} med={st['median']:.3f} p95={st['p95']:.3f} "
            f"p99={st['p99']:.3f} max={st['max']:.3f} mean={st['mean']:.3f}")


def report(path, out=print):
    rows = parse(path)
    out(f"file: {path}")
    for r in rows.get("info", []):
        out(f"  info: {r['detail']} rss_kb={r['rss_kb']}")
    frames = rows.get("frame", [])
    new, redraw = split_frames(frames)
    out(f"  frames: {len(frames)} drawn ({len(new)} new guest frames, {len(redraw)} redraws)")
    for label, group in (("new guest frames", new), ("redraws", redraw)):
        if not group:
            continue
        out(f"  {label}:")
        for col in PHASES:
            st = stats(nums(group, col))
            if st:
                out(f"    {col:14s} {fmt(st)}")
        rss = nums(group, "rss_kb")
        if rss:
            out(f"    rss_kb         first={int(rss[0])} max={int(max(rss))} last={int(rss[-1])}")
        for col, name in (("guest_w", "guest"), ("tex_w", "texture"), ("win_w", "window")):
            h = "guest_h" if col == "guest_w" else "tex_h" if col == "tex_w" else "win_h"
            sizes = sorted({(r[col], r[h]) for r in group})
            out(f"    {name} sizes: {sizes}")
    for kind in ("pack", "ground"):
        for r in rows.get(kind, []):
            out(f"  {kind}: seq={r['seq']} load_ms={r['total_ms']} rss_kb={r['rss_kb']} {r['detail']}")
    out("")


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    for p in argv[1:]:
        report(p)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
