#!/usr/bin/env python3
"""Writes a pack of large graphics (.s3hd) from own renderings, at factor 2 or 3 — the export step for graphics
   modelled and rendered outside this repository (for example in Blender). See docs/blender-export.md.
   tools/hd/blender_pack.py BASE.s3hd PLAN.json --factor 2|3 --out OUT.s3hd [--keep-unplanned]

BASE.s3hd supplies the entry keys (offset, clothes, kind, sequence, picture) of one of the game's graphics files;
it is only read. The plan names the entries to write and the rendered picture of each. The result contains exactly
the planned entries at the requested factor (a partial pack): a graphic it does not contain falls back on its own,
per graphic, to the next pack of matching factor or to the game's own graphic enlarged (s3/play/src/hdpack.rs).
With --keep-unplanned the unplanned entries are copied over as well, which needs a base pack of the same factor.

The plan is a JSON object: {"render_scale": R, "entries": [...], "file": NN}. R is the multiple of the game's pixels the
pictures were rendered at (6 is typical) and must be divisible by the factor. "file" is the two-digit number of the
game's graphics file; when the base pack's name is <NN>.s3hd, it must equal it, so a plan is never applied to the
pack of another file (the pack format itself carries no file number). Each entry is
  {"kind": 1|0, "sequence": S, "picture": P, "image": FILE, "canvas": [W, H], "anchor": [X, Y],
   "light": FILE, "share": FILE}
kind 1 is a picture (RGBA), kind 0 a shadow (only its coverage, the alpha channel); sequence and picture identify
the entry in the base pack. image is a PNG of exactly canvas * render_scale pixels; relative paths resolve against
the plan's folder. anchor is the object's position in the canvas, in the game's pixels: the written entry's left
and top edge become <crop> // factor - anchor. light and share are greyscale PNGs of the same size and carry the
brightness and the share of the player's colour; they are required exactly when the base entry has clothes
(a player-coloured graphic) and refused otherwise. An entry may carry its own "render_scale", overriding the plan's —
for channel pictures a pipeline has already reduced to the target size (then e.g. 3 at factor 3; the reduction is a no-op).

The picture is reduced by render_scale // factor (a box filter), cropped to its contents (alpha above 7, the crop
corner rounded down to a multiple of the factor so the anchor stays exact) and appended to the pack. Factor 2
writes S3HD0001 as before, factor 3 writes S3HD0002 with the factor as a little-endian u32 after the count; the
40-byte entries are unchanged (s3/play/src/hdpack.rs). The renderings are derived from the game's graphics or from
own models: keep the packs to yourself, like the game's files.

Needs only Pillow. Wrong factors, unknown or ambiguous keys, wrong picture sizes, empty pictures and entries
whose position or size does not fit the pack format fail with a message and write nothing.
"""
import argparse
import json
import os
import struct
import sys

from PIL import Image

ENTRY = '<IIHHHHhhHHQQ'
ALPHA_MIN = 7       # alpha above this counts as content when cropping


def read_pack(path):
    """A pack: (declared factor, [(offset, clothes, kind, sequence, picture, x, y, w, h, at, unused)], bytes)."""
    with open(path, 'rb') as f:
        b = f.read()
    if len(b) < 16:
        sys.exit(f'{path}: too short to be a pack')
    if b[:8] == b'S3HD0001':
        factor = 2
    elif b[:8] == b'S3HD0002':
        factor = struct.unpack_from('<I', b, 12)[0]
        if factor == 0:
            sys.exit(f'{path}: S3HD0002 names the factor 0')
    else:
        sys.exit(f'{path}: not a pack (magic {b[:8]!r})')
    n = struct.unpack_from('<I', b, 8)[0]
    if len(b) < 16 + 40 * n:
        sys.exit(f'{path}: shorter than its {n} entries')
    entries = [struct.unpack_from(ENTRY, b, 16 + 40 * i) for i in range(n)]
    return factor, entries, b


def load_plane(folder, name, size, mode):
    """A PNG of exactly `size`, as `mode`; relative names resolve against the plan's folder."""
    path = name if os.path.isabs(name) else os.path.join(folder, name)
    if not os.path.exists(path):
        sys.exit(f'{path}: no such picture')
    im = Image.open(path).convert(mode)
    if im.size != size:
        sys.exit(f'{path}: is {im.size}, expected {size} (canvas * render_scale)')
    return im


def render(entry, folder, factor, render_scale, base):
    """One planned entry: (key fields, x, y, w, h, pixels) at the requested factor."""
    render_scale = entry.get('render_scale', render_scale)
    if not isinstance(render_scale, int) or render_scale < factor or render_scale % factor:
        sys.exit(f"{entry.get('image')}: render_scale must be an integer multiple of the factor {factor}, "
                 f"not {render_scale!r}")
    kind, sequence, picture = entry['kind'], entry['sequence'], entry['picture']
    offset, clothes = base['offset'], base['clothes']
    if kind == 0 and clothes:
        sys.exit(f'shadow entry sequence {sequence} picture {picture} names clothes; a shadow has none')
    canvas = tuple(entry['canvas'])
    size = canvas[0] * render_scale, canvas[1] * render_scale
    im = load_plane(folder, entry['image'], size, 'RGBA')
    small = im.reduce(render_scale // factor)
    box = small.getchannel('A').point(lambda v: 255 if v > ALPHA_MIN else 0).getbbox()
    if not box:
        sys.exit(f"{entry['image']}: no pixel above alpha {ALPHA_MIN}, nothing to write")
    l, t, r, b = box
    if l < 1 or t < 1 or r >= small.width or b >= small.height:
        print(f"warning: {entry['image']}: content touches the canvas edge {box}; check the anchor", file=sys.stderr)
    l, t = l // factor * factor, t // factor * factor
    small = small.crop((l, t, r, b))
    anchor = entry['anchor']
    x, y, w, h = l // factor - anchor[0], t // factor - anchor[1], r - l, b - t
    if not (-32768 <= x < 32768 and -32768 <= y < 32768 and 0 < w < 65536 and 0 < h < 65536):
        sys.exit(f"{entry['image']}: position and size {(x, y, w, h)} do not fit the pack format at factor {factor}")
    if kind == 0:
        pixels = small.getchannel('A').tobytes()
    else:
        pixels = small.tobytes()
        if clothes:
            if not entry.get('light') or not entry.get('share'):
                sys.exit(f"{entry['image']}: the base entry has clothes (player colour), so 'light' and 'share' "
                         f"pictures are required (see docs/blender-export.md)")
            light = load_plane(folder, entry['light'], size, 'L').reduce(render_scale // factor).crop((l, t, r, b))
            share = load_plane(folder, entry['share'], size, 'L').reduce(render_scale // factor).crop((l, t, r, b))
            pixels += Image.merge('LA', (light, share)).tobytes()
        elif entry.get('light') or entry.get('share'):
            sys.exit(f"{entry['image']}: 'light'/'share' are only for entries with clothes (player colour)")
    return (offset, clothes, kind, sequence, picture), (x, y, w, h), pixels


def main(args=None):
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('base', help='pack of the same graphics file, read only for the entry keys')
    a.add_argument('plan', help='JSON plan of the entries to write (see the module docstring)')
    a.add_argument('--factor', type=int, choices=(2, 3), required=True, help='enlargement factor of the output pack')
    a.add_argument('--out', required=True, help='the pack to write')
    a.add_argument('--keep-unplanned', action='store_true',
                   help='copy the entries the plan does not name (needs a base pack of the same factor)')
    a = a.parse_args(args)
    factor = a.factor
    if factor not in (2, 3):
        sys.exit(f'invalid factor {factor}; only 2 and 3 are supported')

    base_factor, entries, data = read_pack(a.base)
    by_key = {}
    for e in entries:
        key = e[2], e[3], e[4]      # kind, sequence, picture
        if key in by_key:
            sys.exit(f'{a.base}: two entries with kind {key[0]}, sequence {key[1]}, picture {key[2]}; '
                     f'the plan cannot name them apart')
        by_key[key] = e

    with open(a.plan) as f:
        plan = json.load(f)
    folder = os.path.dirname(os.path.abspath(a.plan))
    # The pack format carries no file number; when the plan names one and the base pack's name is <NN>.s3hd,
    # they must agree, so a plan is never applied to the pack of another file.
    stem = os.path.basename(a.base)
    if plan.get('file') and len(stem) == 7 and stem[:2].isdigit() and stem[2:] == '.s3hd' and stem[:2] != str(plan['file']).zfill(2):
        sys.exit(f'{a.plan}: plan is for file {plan["file"]}, but {a.base} is the pack of file {stem[:2]}')
    render_scale = plan.get('render_scale')
    if not isinstance(render_scale, int) or render_scale < factor or render_scale % factor:
        sys.exit(f'{a.plan}: render_scale must be an integer multiple of the factor {factor}, not {render_scale!r}')

    done, seen = [], set()
    for entry in plan.get('entries', []):
        for field in ('kind', 'sequence', 'picture', 'image', 'canvas', 'anchor'):
            if field not in entry:
                sys.exit(f'{a.plan}: an entry misses the field {field!r}')
        key = entry.get('kind'), entry.get('sequence'), entry.get('picture')
        if key in seen:
            sys.exit(f'{a.plan}: entry {key} is planned twice')
        seen.add(key)
        base = by_key.get(key)
        if base is None:
            sys.exit(f'{a.plan}: no entry with kind {key[0]}, sequence {key[1]}, picture {key[2]} in {a.base}')
        fields, place, pixels = render(entry, folder, factor, render_scale,
                                       {'offset': base[0], 'clothes': base[1]})
        done.append((fields, place, pixels))
        print(f"kind {key[0]} sequence {key[1]} picture {key[2]}: {entry['image']} -> "
              f"x {place[0]} y {place[1]} w {place[2]} h {place[3]}, {len(pixels)} bytes")

    if a.keep_unplanned:
        if base_factor != factor:
            sys.exit(f'{a.base}: factor {base_factor}, but --keep-unplanned needs the base factor {factor}; '
                     f'without it the result is a partial pack of the planned entries only')
        planned = {(e[2], e[3], e[4]) for e in entries} & seen
        for e in entries:
            if (e[2], e[3], e[4]) in planned:
                continue
            # 0 and from 0x80: shadows, also the further pictures of a moving one (s3/play/src/hdpack.rs)
            size = e[8] * e[9] * (1 if e[2] == 0 or e[2] >= 0x80 else 6 if e[1] else 4)
            done.append(((e[0], e[1], e[2], e[3], e[4]), (e[6], e[7], e[8], e[9]), data[e[10]:e[10] + size]))

    if not done:
        sys.exit(f'{a.plan}: no entries planned, nothing to write')
    with open(a.out + '.new', 'wb') as f:
        if factor == 2:
            f.write(b'S3HD0001' + struct.pack('<II', len(done), 0))
        else:
            f.write(b'S3HD0002' + struct.pack('<II', len(done), factor))
        at = 16 + 40 * len(done)
        body = b''
        for (offset, clothes, kind, sequence, picture), (x, y, w, h), pixels in done:
            body += bytes((-(at + len(body))) % 4)
            f.write(struct.pack(ENTRY, offset, clothes, kind, sequence, picture, 0, x, y, w, h, at + len(body), 0))
            body += pixels
        f.write(body)
    os.replace(a.out + '.new', a.out)
    print(f'{a.out}: {len(done)} entries, factor {factor}, {os.path.getsize(a.out)} bytes')


if __name__ == '__main__':
    main()
