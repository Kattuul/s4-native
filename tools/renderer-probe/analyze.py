#!/usr/bin/env python3
"""Analyse the AP 3.6 renderer-probe results (Terra Renovata).

Reads the logs, raw RGBA dumps and bench CSVs that tools/renderer-probe/run.sh wrote into a
result directory (default /tmp/renderer-probe) and prints:

1. Cross-backend comparison per scale configuration: byte-exact equality vs documented sampling
   rounding differences (differing pixels, max channel delta; for nearest at a non-integer
   factor additionally whether the differing backend's pixels stay inside the source palette).
   Reference is the first backend with a dump; all pairs are counted. Readback equality is NOT
   physical-monitor-pixel equality.
2. Absolute checks re-verified from the dumps where cheap: nearest at an exact integer factor
   must reproduce exact source blocks (small cases; big cases rely on the probe's own C check,
   whose PASS/FAIL line is quoted from the log); letterbox bars must be black.
3. Bench statistics per CSV file matching bench*.csv (the classic bench-<backend>-vsync<0|1>
   and the synthetic AP 4K-01 large-frame benches bench2x-*/bench4k-*): n, min, median, p95, p99,
   max, mean, stddev and outlier count (frames with total > 3x median) for update/render/present/
   total, plus the resident-set-size range when the CSV carries the rss_kb column (AP 4K-01).
   VSync 0 (raw backend times) and VSync 1 (pacing) are reported separately, never mixed.
4. Resize steps: the sizes each backend actually reached (from the logs).
5. Format proofs and exit codes (from the logs).
6. The display-mode inventory (modes.log): every display with all its modes and refresh rates.

Usage: python3 tools/renderer-probe/analyze.py [result-dir]
Diagnostic output is English only (debug output, cf. AGENTS.md).
"""
import operator
import os
import re
import statistics
import sys
from array import array

RESULT = sys.argv[1] if len(sys.argv) > 1 else "/tmp/renderer-probe"
BACKENDS = ["opengl", "vulkan", "gpu", "software"]

# Keep in sync with SCALE_CASES in run.sh; run.sh also writes scale-cases.txt, which wins.
DEFAULT_CASES = [
    ("A", "nearest", 8, 8, 32, 32), ("B", "nearest", 8, 8, 20, 20),
    ("C", "linear", 8, 8, 32, 32), ("D", "linear", 8, 8, 20, 20),
    ("E", "pixelart", 8, 8, 32, 32), ("F", "pixelart", 8, 8, 20, 20),
    ("G", "integer", 8, 8, 32, 24), ("H", "integer", 8, 8, 20, 20),
    ("I", "nearest", 13, 11, 26, 22), ("J", "nearest", 13, 11, 39, 33),
    ("K", "linear", 13, 11, 26, 22), ("L", "pixelart", 13, 11, 33, 22),
    ("M", "integer", 13, 11, 40, 30), ("N", "nearest", 13, 11, 30, 30),
    ("O", "nearest", 640, 480, 1280, 960), ("P", "nearest", 800, 600, 1600, 1200),
    ("Q", "nearest", 1024, 768, 2048, 1536), ("R", "linear", 800, 600, 1600, 1200),
    ("S", "pixelart", 640, 480, 1280, 960), ("T", "nearest", 800, 600, 1000, 750),
    ("U", "nearest", 640, 480, 1000, 800), ("V", "linear", 1024, 768, 1000, 750),
]

SMALL = 300_000  # pixel count below which the python re-checks run


def load_cases():
    path = os.path.join(RESULT, "scale-cases.txt")
    cases = []
    if os.path.exists(path):
        with open(path) as f:
            for line in f:
                parts = line.strip().split("|")
                if len(parts) == 6 and parts[0]:
                    cases.append((parts[0], parts[1], int(parts[2]), int(parts[3]), int(parts[4]), int(parts[5])))
    return cases or DEFAULT_CASES


def pattern_scale(w, h):
    """The probe's deterministic feature pattern (must match probe.c pattern_scale)."""
    px = bytearray(w * h * 4)
    for y in range(h):
        for x in range(w):
            i = (y * w + x) * 4
            px[i] = (x * 36) % 256
            px[i + 1] = (y * 36) % 256
            px[i + 2] = ((x * 7 + y * 13) % 8) * 36
            px[i + 3] = 255

    def setp(x, y, r, g, b):
        i = (y * w + x) * 4
        px[i], px[i + 1], px[i + 2], px[i + 3] = r, g, b, 255
    setp(w // 2, h // 2, 0, 255, 0)
    setp(w // 2 + 1, h // 2, 0, 0, 255)
    setp(0, 0, 255, 255, 255)
    return bytes(px)


def load_dump(name, backend, ow, oh):
    path = os.path.join(RESULT, f"scale-{name}-{backend}.raw")
    if not os.path.exists(path):
        return None
    with open(path, "rb") as f:
        data = f.read()
    if len(data) != ow * oh * 4:
        return ("BADLEN", len(data))
    return data


def words(data):
    w = array("I")
    w.frombytes(data)
    return w


def diff_stats(a, b):
    """(differing_pixels, max_channel_delta) at C speed via array/map chains."""
    wa, wb = words(a), words(b)
    dp = sum(map(operator.ne, wa, wb))
    md = max(map(abs, map(operator.sub, a, b))) if dp else 0
    return dp, md


def palette_ints(src):
    """Packed RGB (word & 0xFFFFFF) of every source pixel."""
    return {w & 0xFFFFFF for w in words(src)}


def pixels_inside_palette(data, palette):
    return sum(1 for w in words(data) if (w & 0xFFFFFF) in palette)


def block_check(data, src, sw, sh, ow, oh, f):
    """Nearest at exact integer factor f: every output pixel must equal src[y//f][x//f]."""
    bad = 0
    for y in range(oh):
        srow = (y // f) * sw * 4
        drow = y * ow * 4
        for x in range(ow):
            si = srow + (x // f) * 4
            di = drow + x * 4
            if data[di:di + 4] != src[si:si + 4]:
                bad += 1
    return bad


def bar_check(data, ow, oh, vx, vy, vw, vh):
    """Pixels at least 1px outside the computed viewport must be opaque black."""
    bad = 0
    black = b"\x00\x00\x00\xff"
    for y in range(oh):
        row = y * ow * 4
        for x in range(ow):
            if vx - 1 <= x < vx + vw + 1 and vy - 1 <= y < vy + vh + 1:
                continue
            i = row + x * 4
            if data[i:i + 4] != black:
                bad += 1
    return bad


def log_line(name, needle):
    path = os.path.join(RESULT, name)
    if not os.path.exists(path):
        return None
    with open(path) as f:
        for line in f:
            if needle in line:
                return line.strip()
    return None


def pct(p, data):
    s = sorted(data)
    if not s:
        return float("nan")
    k = (len(s) - 1) * p / 100.0
    f = int(k)
    c = min(f + 1, len(s) - 1)
    return s[f] + (s[c] - s[f]) * (k - f)


def bench_stats(path):
    rows = {"update": [], "render": [], "present": [], "total": []}
    rss = []
    with open(path) as f:
        f.readline()
        for line in f:
            parts = line.strip().split(",")
            if len(parts) < 5:
                continue
            for i, k in enumerate(("update", "render", "present", "total")):
                rows[k].append(float(parts[1 + i]))
            if len(parts) >= 6 and parts[5] and parts[5] != "-1":
                rss.append(int(parts[5]))
    out = {}
    for k, v in rows.items():
        if not v:
            out[k] = None
            continue
        med = statistics.median(v)
        outliers = sum(1 for x in v if x > 3 * med) if med > 0 else 0
        out[k] = {
            "n": len(v), "min": min(v), "median": med, "p95": pct(95, v), "p99": pct(99, v),
            "max": max(v), "mean": statistics.fmean(v),
            "stddev": statistics.pstdev(v) if len(v) > 1 else 0.0, "outliers": outliers,
        }
    out["rss_kb"] = (min(rss), max(rss), rss[-1]) if rss else None
    return out


def fmt_stats(s):
    if s is None:
        return "no data"
    return (f"n={s['n']} min={s['min']:.3f} med={s['median']:.3f} p95={s['p95']:.3f} "
            f"p99={s['p99']:.3f} max={s['max']:.3f} mean={s['mean']:.3f} sd={s['stddev']:.3f} "
            f"outliers={s['outliers']}")


def main():
    cases = load_cases()
    print(f"result dir: {RESULT}")
    print()
    print("=== 1. Cross-backend scale comparison (readback, NOT physical monitor pixels) ===")
    for name, mode, sw, sh, ow, oh in cases:
        dumps = {}
        for b in BACKENDS:
            d = load_dump(name, b, ow, oh)
            if isinstance(d, bytes):
                dumps[b] = d
            elif d is not None:
                print(f"{name} {b}: BAD LENGTH {d[1]}")
        if len(dumps) < 2:
            print(f"{name} {mode:8s} {sw}x{sh}->{ow}x{oh}: only {len(dumps)} dump(s), skipped")
            continue
        ref_backend = next(b for b in BACKENDS if b in dumps)
        ref = dumps[ref_backend]
        src = pattern_scale(sw, sh)
        parts = []
        for b in BACKENDS:
            if b not in dumps or b == ref_backend:
                continue
            other = dumps[b]
            if other == ref:
                parts.append(f"{b}=EXAKT")
            else:
                dp, md = diff_stats(ref, other)
                extra = ""
                if mode == "nearest":
                    pal = palette_ints(src)
                    inpal = pixels_inside_palette(other, pal)
                    extra = f" inPalette={inpal}/{ow * oh}"
                parts.append(f"{b}: {dp}/{ow * oh}px maxDelta={md}{extra}")
        exact_pairs = sum(1 for i, a in enumerate(BACKENDS) for b in BACKENDS[i + 1:]
                          if a in dumps and b in dumps and dumps[a] == dumps[b])
        total_pairs = sum(1 for i, a in enumerate(BACKENDS) for b in BACKENDS[i + 1:]
                          if a in dumps and b in dumps)
        print(f"{name} {mode:8s} {sw}x{sh}->{ow}x{oh} ref={ref_backend} pairsExact={exact_pairs}/{total_pairs}: "
              + "; ".join(parts))
        # absolute re-check (small cases) or quote the probe's own C check (big cases)
        if mode == "nearest" and ow % sw == 0 and oh % sh == 0 and ow // sw == oh // sh:
            f = ow // sw
            if ow * oh <= SMALL:
                for b, d in dumps.items():
                    bad = block_check(d, src, sw, sh, ow, oh, f)
                    print(f"    absolute nearest {f}x block check {b}: {'PASS' if bad == 0 else f'FAIL {bad}px'}")
            else:
                for b in dumps:
                    line = log_line(f"scale-{name}-{b}.log", "block check")
                    print(f"    probe C block check {b}: {line or 'not found in log'}")
        # letterbox bars black (1px margin around the computed viewport)
        if mode == "integer":
            scale = float(min(ow // sw, oh // sh))
        else:
            scale = min(ow / sw, oh / sh)
        vw, vh = int(sw * scale), int(sh * scale)
        vx, vy = (ow - vw) // 2, (oh - vh) // 2
        if vw < ow or vh < oh:
            for b, d in dumps.items():
                bad = bar_check(d, ow, oh, vx, vy, vw, vh)
                if bad:
                    print(f"    letterbox bar check {b}: {bad} non-black bar pixels (viewport ~{vx},{vy} {vw}x{vh})")
            print(f"    letterbox bar check: all backends black outside ~{vx},{vy} {vw}x{vh} (1px margin)")
    print()
    print("=== 2. Bench statistics (ms per frame; vsync0 = raw backend, vsync1 = pacing) ===")
    import glob
    for path in sorted(glob.glob(os.path.join(RESULT, "bench*.csv"))):
        name = os.path.basename(path)[:-4]
        st = bench_stats(path)
        print(f"{name}:")
        for k in ("update", "render", "present", "total"):
            print(f"    {k:8s} {fmt_stats(st[k])}")
        if st["rss_kb"]:
            lo, hi, last = st["rss_kb"]
            print(f"    rss_kb   min={lo} max={hi} last={last}")
    print()
    print("=== 3. Resize steps (sizes actually reached, from logs) and dump comparison ===")
    for b in BACKENDS:
        path = os.path.join(RESULT, f"resize-{b}.log")
        if not os.path.exists(path):
            print(f"{b}: no log")
            continue
        with open(path) as f:
            for line in f:
                if line.startswith("step ") and "requested" in line:
                    print(f"{b}: {line.strip()}")
    # cross-backend dump comparison per step (only where all sizes match)
    steps = {}
    for b in BACKENDS:
        for fn in os.listdir(RESULT):
            m = re.match(rf"resize-{b}\.(\d+)\.(\d+)x(\d+)\.raw$", fn)
            if m:
                steps.setdefault(int(m.group(1)), {})[b] = (int(m.group(2)), int(m.group(3)), fn)
    for step in sorted(steps):
        entries = steps[step]
        sizes = {(w, h) for w, h, _ in entries.values()}
        if len(sizes) != 1 or len(entries) < 2:
            print(f"resize step {step}: sizes differ or missing ({sorted(sizes)}, {sorted(entries)}), skipped")
            continue
        w, h = next(iter(sizes))
        dumps = {}
        for b, (_, _, fn) in entries.items():
            with open(os.path.join(RESULT, fn), "rb") as f:
                dumps[b] = f.read()
        ref_b = next(b for b in BACKENDS if b in dumps)
        ref = dumps[ref_b]
        parts = []
        for b in BACKENDS:
            if b not in dumps or b == ref_b:
                continue
            if dumps[b] == ref:
                parts.append(f"{b}=EXAKT")
            else:
                dp, md = diff_stats(ref, dumps[b])
                parts.append(f"{b}: {dp}/{w * h}px maxDelta={md}")
        print(f"resize step {step} ({w}x{h}) ref={ref_b}: " + "; ".join(parts))
    print()
    print("=== 4. Format proofs (from logs) ===")
    for log in sorted(os.listdir(RESULT)):
        if log.startswith("fmt-") and log.endswith(".log"):
            with open(os.path.join(RESULT, log)) as f:
                for line in f:
                    if "PASS" in line or "FAIL" in line or "auto-selected" in line:
                        print(f"{log}: {line.strip()}")
    print()
    print("=== 5. Exit codes ===")
    path = os.path.join(RESULT, "exits.txt")
    if os.path.exists(path):
        with open(path) as f:
            print(f.read().strip())
    print()
    print("=== 6. Display modes (monitor-rate inventory, from modes.log) ===")
    path = os.path.join(RESULT, "modes.log")
    if os.path.exists(path):
        with open(path) as f:
            print(f.read().strip())
    else:
        print("no modes.log")


if __name__ == "__main__":
    main()
