#!/usr/bin/env python3
"""FSR 1 comparison tool (AP 4K-05) for Terra Renovata.

Compares upscalers on identical inputs at a target output size (default 3840x2160):
  (a) the existing SDL scaling (nearest/linear) via tools/renderer-probe/probe `scale` with an
      input file (real GPU readback on the chosen SDL backends),
  (b) FSR 1 (EASU, and EASU+RCAS) via tools/fsr1probe (WGSL compute pass on the real GPU, or the
      CPU reference),
  (c) a native reference image (ground truth), which for synthetic cases is the pattern generated
      directly at the target size and for real scenes a native high-resolution frame dump.

Synthetic inputs are derived from the reference by a documented box downscale (a simulation of a
lower-resolution input, labelled as such in the output); real-scene inputs are frame dumps the
caller provides. All image outputs (raws, contact sheets) and metrics go to the --out directory,
which must be outside the repository. Diagnostic output is English (cf. AGENTS.md).

Usage:
  fsr1_compare.py matrix --out DIR --probe BIN --fsr1probe BIN [options]
  fsr1_compare.py files  --out DIR --probe BIN --fsr1probe BIN --input RAW --in-w W --in-h H
                         --ref RAW --out-w W --out-h H [options]

Options (both): --backends vulkan,gpu (SDL backends for nearest/linear; default vulkan)
  --sharpness 0.2 (RCAS stops) --device gpu|cpu (fsr1probe device; default gpu)
  --methods nearest,linear,easu,fsr1 (default all four) --crops x,y,w,h;x,y,w,h (sheet crops)
  matrix only: --patterns scale,pixelart,text,edges,gradient
               --configs 320x180,1280x720,1920x1080,2560x1440 (input sizes, 16:9)
               --out-size 3840x2160
  files only: --label NAME (case name in the metrics), --ref-w/--ref-h (raw reference size;
               PPM references are auto-detected)

The tool needs Pillow. It runs the external binaries with a cleaned environment (LD_LIBRARY_PATH
and LD_LIBRARY_PATH_ORIG removed), like tools/renderer-probe/run.sh.
"""

from __future__ import annotations

import argparse
import math
import os
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

try:
    from PIL import Image as PILImage
except ImportError:  # pragma: no cover
    sys.exit("fsr1_compare.py needs Pillow (python3 -c 'import PIL')")

CLEAN_ENV_DROP = ("LD_LIBRARY_PATH", "LD_LIBRARY_PATH_ORIG")


# --------------------------------------------------------------------------- image IO

@dataclass
class Img:
    """An RGBA8 image (byte order R, G, B, A per pixel, row-major)."""

    w: int
    h: int
    px: bytes  # w*h*4 bytes

    @staticmethod
    def read_raw(path: Path, w: int, h: int) -> "Img":
        data = path.read_bytes()
        if len(data) != w * h * 4:
            raise ValueError(f"{path}: {len(data)} bytes, expected {w * h * 4} for {w}x{h} RGBA")
        return Img(w, h, data)

    @staticmethod
    def read_auto(path: Path, w: int | None = None, h: int | None = None) -> "Img":
        """Read raw RGBA (needs w/h) or a P6 PPM (auto-detected, alpha 255)."""
        data = path.read_bytes()
        if data[:2] == b"P6":
            return parse_ppm(data)
        if w is None or h is None:
            raise ValueError(f"{path}: raw input needs --in-w/--in-h (or --ref-w/--ref-h)")
        return Img.read_raw(path, w, h)

    def to_pil(self) -> PILImage.Image:
        return PILImage.frombytes("RGBA", (self.w, self.h), self.px)

    @staticmethod
    def from_pil(im: PILImage.Image) -> "Img":
        im = im.convert("RGBA")
        return Img(im.width, im.height, im.tobytes())


def parse_ppm(data: bytes) -> Img:
    """Parse a binary PPM (P6, maxval 255) into an RGBA image (alpha 255)."""
    tokens = []
    pos = 0
    while len(tokens) < 4:
        while pos < len(data) and chr(data[pos]).isspace():
            pos += 1
        if pos < len(data) and data[pos] == ord("#"):
            while pos < len(data) and data[pos] != ord("\n"):
                pos += 1
            continue
        start = pos
        while pos < len(data) and not chr(data[pos]).isspace():
            pos += 1
        tokens.append(data[start:pos])
    if tokens[0] != b"P6":
        raise ValueError("not a P6 PPM")
    w, h, maxval = int(tokens[1]), int(tokens[2]), int(tokens[3])
    if maxval != 255:
        raise ValueError(f"unsupported PPM maxval {maxval}")
    pos += 1
    need = w * h * 3
    if len(data) < pos + need:
        raise ValueError("PPM data too short")
    px = bytearray(w * h * 4)
    for i in range(w * h):
        px[i * 4 : i * 4 + 3] = data[pos + i * 3 : pos + i * 3 + 3]
        px[i * 4 + 3] = 255
    return Img(w, h, bytes(px))


# --------------------------------------------------------------------------- metrics
#
# All metrics run on Pillow images (C speed) so that 3840x2160 comparisons stay fast. RGB
# channels only; alpha is ignored (game frames carry alpha 255).

from PIL import ImageChops, ImageFilter, ImageStat


def _rgb(img: Img) -> PILImage.Image:
    return img.to_pil().convert("RGB")


def _diff(a: Img, b: Img) -> PILImage.Image:
    if (a.w, a.h) != (b.w, b.h):
        raise ValueError("metric: size mismatch")
    return ImageChops.difference(_rgb(a), _rgb(b))


def psnr(a: Img, b: Img) -> float:
    """PSNR in dB over the RGB channels (alpha ignored); inf when identical."""
    d = _diff(a, b)
    stat = ImageStat.Stat(d)
    n = a.w * a.h
    sq = sum(stat.sum2)  # sum of squared differences over all three channels
    if sq == 0:
        return math.inf
    mse = sq / (3 * n)
    return 10.0 * math.log10(255.0 * 255.0 / mse)


def mae(a: Img, b: Img) -> float:
    """Mean absolute error over the RGB channels (0..255 scale)."""
    d = _diff(a, b)
    return sum(ImageStat.Stat(d).mean) / 3.0


def max_abs_diff(a: Img, b: Img) -> int:
    d = _diff(a, b)
    return max(lo_hi[1] for lo_hi in d.getextrema())


def pct_within(a: Img, b: Img, tol: int) -> float:
    """Percentage of RGB channel values within +-tol (0..100)."""
    d = _diff(a, b)
    ok = 0
    for ch in d.split():
        hist = ch.histogram()
        ok += sum(hist[: tol + 1])
    return 100.0 * ok / (3 * a.w * a.h)


def luma_image(img: Img) -> PILImage.Image:
    """Luma as an L-mode image (Pillow's ITU-R 601-2 luma)."""
    return img.to_pil().convert("L")


def edge_mask(ref: Img, threshold: int = 24, dilate: int = 1) -> PILImage.Image:
    """L-mode mask (255 where near a strong edge of the reference): local gradient above
    `threshold`, dilated by `dilate` pixels (3x3 max filter per step)."""
    lum = luma_image(ref)
    grad = None
    for dx, dy in ((1, 0), (0, 1)):
        shifted = ImageChops.offset(lum, dx, dy)
        d = ImageChops.difference(lum, shifted)
        grad = d if grad is None else ImageChops.lighter(grad, d)
    mask = grad.point(lambda v: 255 if v > threshold else 0)
    for _ in range(dilate):
        mask = mask.filter(ImageFilter.MaxFilter(3))
    return mask


def psnr_masked(a: Img, b: Img, mask: PILImage.Image) -> float:
    """PSNR over the masked pixels only (RGB channels); inf when identical there or the mask is
    empty."""
    d = _diff(a, b)
    stat = ImageStat.Stat(d, mask=mask)
    count = mask.histogram()[255]
    if count == 0:
        return math.inf
    sq = sum(stat.sum2)
    if sq == 0:
        return math.inf
    mse = sq / (3 * count)
    return 10.0 * math.log10(255.0 * 255.0 / mse)


def metric_row(a: Img, b: Img, mask: PILImage.Image | None = None) -> dict:
    """All metrics of image `a` against reference `b`."""
    row = {
        "psnr_db": psnr(a, b),
        "mae": mae(a, b),
        "max_abs": max_abs_diff(a, b),
        "pct_within_1": pct_within(a, b, 1),
        "pct_within_2": pct_within(a, b, 2),
    }
    if mask is not None:
        row["psnr_edge_db"] = psnr_masked(a, b, mask)
    return row


# --------------------------------------------------------------------------- external tools

def run_clean(argv: list[str], log: Path | None = None) -> subprocess.CompletedProcess:
    """Run a command with the LD_LIBRARY_PATH variables removed (like run.sh)."""
    env = {k: v for k, v in os.environ.items() if k not in CLEAN_ENV_DROP}
    proc = subprocess.run(argv, capture_output=True, text=True, env=env, timeout=600)
    if log is not None:
        log.write_text(proc.stdout + proc.stderr)
    if proc.returncode != 0:
        raise RuntimeError(f"{' '.join(argv)} failed ({proc.returncode}):\n{proc.stdout}\n{proc.stderr}")
    return proc


def fsr1probe_pattern(fsr1probe: Path, kind: str, w: int, h: int, out: Path) -> None:
    run_clean([str(fsr1probe), "pattern", kind, str(w), str(h), str(out)])


def fsr1probe_run(
    fsr1probe: Path,
    input_path: Path,
    out_path: Path,
    in_w: int,
    in_h: int,
    out_w: int,
    out_h: int,
    method: str,
    sharpness: float,
    device: str,
    log: Path | None = None,
) -> None:
    run_clean(
        [
            str(fsr1probe), "run", str(input_path), str(out_path),
            "--in-w", str(in_w), "--in-h", str(in_h),
            "--out-w", str(out_w), "--out-h", str(out_h),
            "--method", method, "--sharpness", str(sharpness), "--device", device,
        ],
        log,
    )


def probe_scale(
    probe: Path,
    backend: str,
    mode: str,
    in_path: Path,
    out_path: Path,
    in_w: int,
    in_h: int,
    out_w: int,
    out_h: int,
    log: Path | None = None,
) -> None:
    run_clean(
        [str(probe), "scale", backend, mode, str(in_w), str(in_h), str(out_w), str(out_h), str(out_path), str(in_path)],
        log,
    )


def downscale_box(ref: Img, w: int, h: int) -> Img:
    """Derive a lower-resolution input from the reference with a box (area) filter.

    This simulates a lower-resolution rendering of the same content; it is labelled as a
    simulation in the outputs, not a real lower-resolution render.
    """
    im = ref.to_pil().convert("RGB").resize((w, h), PILImage.BOX)
    return Img.from_pil(im)


# --------------------------------------------------------------------------- contact sheets

def find_crops(ref: Img, n: int = 2, size: int = 256) -> list[tuple[int, int, int, int]]:
    """Deterministic interesting crops: the centre plus the n-1 regions with the highest edge
    density (on a coarse grid), each `size` x `size` (clamped to the image)."""
    w, h = ref.w, ref.h
    size = min(size, w, h)
    crops = [(max(0, (w - size) // 2), max(0, (h - size) // 2), size, size)]
    if n <= 1:
        return crops
    lum = luma_image(ref).load()
    step = max(1, size // 4)
    best: list[tuple[int, int, int]] = []  # (score, x, y)
    for y in range(0, max(1, h - size), step):
        for x in range(0, max(1, w - size), step):
            score = 0
            for yy in range(y, min(y + size, h), 4):
                for xx in range(x, min(x + size, w), 4):
                    c = lum[xx, yy]
                    if xx + 1 < w:
                        score += abs(c - lum[xx + 1, yy])
                    if yy + 1 < h:
                        score += abs(c - lum[xx, yy + 1])
            best.append((score, x, y))
    best.sort(reverse=True)
    taken = [crops[0]]
    for score, x, y in best:
        if len(taken) >= n:
            break
        if all(abs(x - tx) > size // 2 or abs(y - ty) > size // 2 for tx, ty, _, _ in taken):
            taken.append((x, y, size, size))
    return taken[:n]


def contact_sheet(
    rows: list[tuple[str, Img]],
    crops: list[tuple[int, int, int, int]],
    out_path: Path,
    zoom: int = 2,
    full_width: int = 480,
) -> None:
    """Write a contact sheet PNG: one row per method, one column per crop (zoomed, nearest) plus
    a full-frame column (downscaled). Row labels are drawn as text."""
    from PIL import ImageDraw

    cell_w = max(c[2] for c in crops) * zoom
    cell_h = max(c[3] for c in crops) * zoom
    label_w = 130
    full_h = int(full_width * rows[0][1].h / rows[0][1].w)
    cols = len(crops) + 1
    sheet_w = label_w + cols * cell_w
    sheet_h = len(rows) * max(cell_h, full_h) + 18
    sheet = PILImage.new("RGB", (sheet_w, sheet_h), (30, 30, 30))
    draw = ImageDraw.Draw(sheet)
    for r, (label, img) in enumerate(rows):
        y0 = r * max(cell_h, full_h) + 18
        draw.text((4, y0 + 4), label, fill=(255, 255, 180))
        pil = img.to_pil().convert("RGB")
        for c, (cx, cy, cw, ch) in enumerate(crops):
            crop = pil.crop((cx, cy, cx + cw, cy + ch)).resize((cw * zoom, ch * zoom), PILImage.NEAREST)
            sheet.paste(crop, (label_w + c * cell_w, y0))
        full = pil.resize((full_width, full_h), PILImage.LANCZOS)
        sheet.paste(full, (label_w + len(crops) * cell_w, y0))
    draw.text((4, 2), "rows: method | columns: zoomed crops (nearest) + full frame", fill=(200, 200, 200))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path)


# --------------------------------------------------------------------------- comparison driver

@dataclass
class CaseResult:
    case: str
    method: str
    backend: str
    metrics: dict
    note: str


def compare_case(
    name: str,
    input_img: Img,
    ref: Img,
    out_dir: Path,
    probe: Path,
    fsr1probe: Path,
    backends: list[str],
    methods: list[str],
    sharpness: float,
    device: str,
    note: str,
    crops: list[tuple[int, int, int, int]] | None,
) -> list[CaseResult]:
    """Run all methods on one input and metric them against the reference."""
    out_w, out_h = ref.w, ref.h
    raw_dir = out_dir / "raws"
    log_dir = out_dir / "logs"
    raw_dir.mkdir(parents=True, exist_ok=True)
    log_dir.mkdir(parents=True, exist_ok=True)
    in_path = raw_dir / f"{name}.input.raw"
    in_path.write_bytes(input_img.px)
    results: list[CaseResult] = []
    sheet_rows: list[tuple[str, Img]] = [("reference(native)", ref)]

    mask = edge_mask(ref)
    for method in methods:
        if method in ("nearest", "linear"):
            for backend in backends:
                out_path = raw_dir / f"{name}.{method}.{backend}.raw"
                probe_scale(probe, backend, method, in_path, out_path, input_img.w, input_img.h, out_w, out_h,
                            log_dir / f"{name}.{method}.{backend}.log")
                img = Img.read_raw(out_path, out_w, out_h)
                results.append(CaseResult(name, method, backend, metric_row(img, ref, mask), note))
                sheet_rows.append((f"{method}({backend})", img))
        elif method in ("easu", "fsr1"):
            out_path = raw_dir / f"{name}.{method}.{device}.raw"
            fsr1probe_run(fsr1probe, in_path, out_path, input_img.w, input_img.h, out_w, out_h,
                          method, sharpness, device, log_dir / f"{name}.{method}.{device}.log")
            img = Img.read_raw(out_path, out_w, out_h)
            results.append(CaseResult(name, method, device, metric_row(img, ref, mask), note))
            sheet_rows.append((f"{method}({device})", img))
        else:
            raise ValueError(f"unknown method {method}")

    if crops is None:
        crops = find_crops(ref)
    contact_sheet(sheet_rows, crops, out_dir / "sheets" / f"{name}.png")
    return results


def write_metrics(out_dir: Path, results: list[CaseResult]) -> None:
    cols = ["case", "method", "backend", "psnr_db", "psnr_edge_db", "mae", "max_abs", "pct_within_1", "pct_within_2", "note"]
    lines = [",".join(cols)]
    md = ["| " + " | ".join(cols) + " |", "|" + "---|" * len(cols)]
    for r in results:
        m = r.metrics

        def fmt(v: object) -> str:
            if isinstance(v, float):
                return "inf" if math.isinf(v) else f"{v:.3f}"
            return str(v)

        row = [r.case, r.method, r.backend, fmt(m["psnr_db"]), fmt(m.get("psnr_edge_db", math.inf)),
               fmt(m["mae"]), str(m["max_abs"]), fmt(m["pct_within_1"]), fmt(m["pct_within_2"]), r.note]
        lines.append(",".join(row))
        md.append("| " + " | ".join(row) + " |")
    (out_dir / "metrics.csv").write_text("\n".join(lines) + "\n")
    (out_dir / "metrics.md").write_text("\n".join(md) + "\n")


# --------------------------------------------------------------------------- CLI

def parse_size(s: str) -> tuple[int, int]:
    w, h = s.lower().split("x")
    return int(w), int(h)


def parse_crops(s: str | None) -> list[tuple[int, int, int, int]] | None:
    if not s:
        return None
    out = []
    for part in s.split(";"):
        x, y, w, h = (int(v) for v in part.split(","))
        out.append((x, y, w, h))
    return out


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="cmd", required=True)

    def common(p: argparse.ArgumentParser) -> None:
        p.add_argument("--out", required=True, type=Path)
        p.add_argument("--probe", required=True, type=Path)
        p.add_argument("--fsr1probe", required=True, type=Path)
        p.add_argument("--backends", default="vulkan")
        p.add_argument("--methods", default="nearest,linear,easu,fsr1")
        p.add_argument("--sharpness", type=float, default=0.2)
        p.add_argument("--device", default="gpu", choices=["gpu", "cpu"])
        p.add_argument("--crops", default=None)

    m = sub.add_parser("matrix", help="synthetic patterns with a derived lower-res input")
    common(m)
    m.add_argument("--patterns", default="scale,pixelart,text,edges,gradient")
    m.add_argument("--configs", default="320x180,1280x720,1920x1080,2560x1440")
    m.add_argument("--out-size", default="3840x2160")

    f = sub.add_parser("files", help="one input file against one reference file")
    common(f)
    f.add_argument("--input", required=True, type=Path)
    f.add_argument("--in-w", type=int, default=None)
    f.add_argument("--in-h", type=int, default=None)
    f.add_argument("--ref", required=True, type=Path)
    f.add_argument("--ref-w", type=int, default=None)
    f.add_argument("--ref-h", type=int, default=None)
    f.add_argument("--out-w", type=int, required=True)
    f.add_argument("--out-h", type=int, required=True)
    f.add_argument("--label", default="case")
    f.add_argument("--note", default="")

    args = ap.parse_args(argv)
    backends = [b for b in args.backends.split(",") if b]
    methods = [m_ for m_ in args.methods.split(",") if m_]
    crops = parse_crops(args.crops)
    args.out.mkdir(parents=True, exist_ok=True)
    results: list[CaseResult] = []

    if args.cmd == "matrix":
        out_w, out_h = parse_size(args.out_size)
        for kind in [k for k in args.patterns.split(",") if k]:
            ref_path = args.out / "raws" / f"ref.{kind}.{out_w}x{out_h}.raw"
            ref_path.parent.mkdir(parents=True, exist_ok=True)
            fsr1probe_pattern(args.fsr1probe, kind, out_w, out_h, ref_path)
            ref = Img.read_raw(ref_path, out_w, out_h)
            for cfg in [c for c in args.configs.split(",") if c]:
                in_w, in_h = parse_size(cfg)
                if in_w > out_w or in_h > out_h:
                    continue
                name = f"{kind}.{in_w}x{in_h}to{out_w}x{out_h}"
                input_img = downscale_box(ref, in_w, in_h)
                note = f"synthetic; input=box-downscale of native reference (simulation of a lower-res input)"
                results += compare_case(name, input_img, ref, args.out, args.probe, args.fsr1probe,
                                        backends, methods, args.sharpness, args.device, note, crops)
                print(f"case {name} done", flush=True)
    else:
        ref = Img.read_auto(args.ref, args.ref_w, args.ref_h)
        if (ref.w, ref.h) != (args.out_w, args.out_h):
            raise ValueError(f"reference is {ref.w}x{ref.h}, expected {args.out_w}x{args.out_h}")
        input_img = Img.read_auto(args.input, args.in_w, args.in_h)
        results += compare_case(args.label, input_img, ref, args.out, args.probe, args.fsr1probe,
                                backends, methods, args.sharpness, args.device, args.note, crops)

    write_metrics(args.out, results)
    print(f"wrote {args.out / 'metrics.csv'} and {args.out / 'metrics.md'}; sheets in {args.out / 'sheets'}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
