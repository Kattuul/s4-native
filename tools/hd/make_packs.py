#!/usr/bin/env python3
"""Makes the large graphics for `s3play --hd` (<file>.s3hd, twice or three times the size) from your own copy of The Settlers III.
   tools/hd/make_packs.py <game folder> [--out folder] [--files 10,13] [--jobs n] [--factor 2|3] [--upscayl command] [--season name]
The game's files are only read. The packs contain the game's graphics: keep them to yourself.

--factor 2 (default) writes the format S3HD0001 exactly as before; --factor 3 writes S3HD0002 with the factor as a
little-endian u32 in the four header bytes after the count (see s3/play/src/hdpack.rs). The game uses a pack only when
its declared factor equals --hd-factor, so packs of different factors need separate --out folders: an existing pack of
another factor is refused with a message instead of being skipped or overwritten.

With --season spring|summer|autumn|winter the packs go into the subfolder <out>/<name>, from where `s3play --hd-seasons`
takes them before the packs without a season (a graphic without a season pack comes from the pack without a season,
then from the game's own graphic, enlarged by the composer's factor). The graphics themselves still come from your copy
of the game.

Needs Pillow and upscayl-bin with the models realesr-animevideov3-x2 and realesrgan-x4plus (factor 2) or
realesr-animevideov3-x3 and realesrgan-x4plus (factor 3; the 4x model's sheets are reduced to 3x); by default the one in
the Flatpak io.gitlab.theevilskeleton.Upscaler is run, without network access. Another one: --upscayl 'upscayl-bin -m models'.
Can be stopped at any time and started again: finished portions and packs are kept. The portions lie in
`work/<file>-x<factor>` below the output folder, so a restart reuses them only with the same --factor; with another
factor everything is enlarged anew, and work folders without the factor in their name (left by older versions) are
never read.

A graphic is taken apart into colour, coverage and, for the clothes, brightness and share of the player's colour. Each is
enlarged by the model. Colours and brightness get the original's back over larger distances, buildings also half of a
plain Lanczos enlargement, and the settlers' heads, too small for the model, come from Super-xBR."""
import argparse
import json
import os
import shlex
import shutil
import struct
import subprocess
import sys
import time
from multiprocessing import Pool

from PIL import Image, ImageChops, ImageDraw, ImageFilter

import s3gfx
import superxbr
from s3gfx import CLOTHES, FIGURE, SHADOW

FILES = '01 02 03 04 06 10 11 12 13 20 21 22 23 30 31 32 33 36 40 41 42 43 46 48 60 61'.split()
FLATPAK = 'flatpak run --unshare=network --filesystem={work} --command=upscayl-bin io.gitlab.theevilskeleton.Upscaler'
MARGIN = 16     # around every layer, so that the model sees no edge
SHEET = 200     # small layers share a sheet of this size: the model works on tiles as large, so there are no seams
BLUR = 6        # colours over larger distances than this (in output pixels) come from the original
LAYERS = 'cover', 'share', 'colour', 'light'

file = number = None    # the file being worked on
factor = 2              # the enlargement factor of the packs being written (2 or 3)


def settlers(n):
    """Files with settlers, and 06: many small pictures. The others have buildings and things in the landscape."""
    return n[0] in '1234' and n[1] in '012' or n == '06'


def heads(n):
    return settlers(n) and n != '06'


def graphics(f):
    """(kind, offset, clothes, sequence, picture), each graphic once. The clothes belong to the last sequences."""
    r = {}
    first = f.count(FIGURE) - f.count(CLOTHES)
    for kind, section in enumerate((SHADOW, FIGURE)):
        for i in range(f.count(section)):
            clothes = f.sequence(CLOTHES, i - first) if kind and f.count(CLOTHES) and i >= first else []
            for j, o in enumerate(f.sequence(section, i)):
                if all(f.size(o)[:2]):
                    c = clothes[j] if j < len(clothes) and all(f.size(clothes[j])[:2]) else 0
                    r.setdefault((kind, o), (kind, o, c, i, j))
    return sorted(r.values(), key=lambda q: (q[0], q[3], q[4]))


def fill(px, size):
    """A picture of the known pixels; the others get the mean of their neighbours, ring by ring."""
    w, h = size
    px = dict(px)
    rest = {(x, y) for x in range(w) for y in range(h)} - set(px)
    while rest and px:
        new = {}
        for x, y in rest:
            near = [px[q] for a in (-1, 0, 1) for b in (-1, 0, 1) if (q := (x + a, y + b)) in px]
            if near:
                new[x, y] = tuple(sum(c) // len(near) for c in zip(*near))
        px.update(new)
        rest -= set(new)
    im = Image.new('RGB', size)
    for p, c in px.items():
        im.putpixel(p, c)
    return im


def plain(px, size):
    """A picture of the values, black elsewhere."""
    im = Image.new('L', size)
    for p, v in px.items():
        im.putpixel(p, v)
    return im.convert('RGB')


def split_clothes(px):
    """The game's palette for the clothes: 0-21 is the player's colour, darker to brighter; from 22 on 26 groups of 9
    steps from a fixed colour to the player's. Returns the brightness, the share of the player's colour, the fixed colour."""
    steps = 37, 115, 201
    light, share, fixed = {}, {}, {}
    for p, v in px.items():
        if v < 22:
            light[p], share[p] = v * 255 // 21, 255
            continue
        group, step = divmod(v - 22, 9)
        group += 1
        share[p] = step * 255 // 8
        if step:
            light[p] = 255
        if step < 8:
            fixed[p] = steps[group % 3], steps[group // 3 % 3], steps[group // 9]
    return light or {next(iter(px), (MARGIN, MARGIN)): 255}, share, fixed


def layers(q):
    """The graphic's layers with their margin, the position of their contents, and the middle of the head."""
    kind, o, clothes = q[:3]
    parts = [(section, i, file.size(i)) for section, i in ((FIGURE if kind else SHADOW, o), (CLOTHES, clothes)) if i]
    left, top = min(s[2] for *_, s in parts) - 2, min(s[3] for *_, s in parts) - 2
    size = (max(s[2] + s[0] for *_, s in parts) + 2 - left + 2 * MARGIN,
            max(s[3] + s[1] for *_, s in parts) + 2 - top + 2 * MARGIN)
    px = [{(x + s[2] - left + MARGIN, y + s[3] - top + MARGIN): v for (x, y), v in file.pixels(section, i).items()}
          for section, i, s in parts]
    if not kind:
        return q, (left, top), None, {'cover': plain(px[0], size)}
    r = {}
    colour, cover = px[0], dict.fromkeys(px[0], 255)
    if clothes:
        light, share, fixed = split_clothes(px[1])
        r['share'] = plain(share, size)
        r['light'] = fill({p: (v,) * 3 for p, v in light.items()}, size)
        colour = colour | fixed
        cover |= dict.fromkeys(px[1], 255)
    r['colour'] = fill(colour, size)
    r['cover'] = plain(cover, size)
    head = None
    if heads(number) and cover:
        y = min(y for _, y in cover)
        xs = [p[0] for p in cover if p[1] < y + 10]
        head = sum(xs) / len(xs), y + 6
    return q, (left, top), head, r


def sheets(sizes, small):
    """Where the layers go: [(sheet size, [(graphic, layer, x, y)])]; `sizes` has a graphic's {layer: size}."""
    todo = sorted(((h, w, i, LAYERS.index(n)) for i, s in enumerate(sizes) for n, (w, h) in s.items()), reverse=True)
    r = []
    x = y = row = 0
    current = None
    for h, w, i, n in todo:
        if w > SHEET or h > SHEET or not small:
            r.append(((w, h), [(i, LAYERS[n], 0, 0)]))
            continue
        if current is not None and x + w > SHEET:
            x, y, row = 0, y + row, 0
        if current is None or y + h > SHEET:
            current = []
            r.append(((SHEET, SHEET), current))
            x = y = row = 0
        current.append((i, LAYERS[n], x, y))
        x += w
        row = max(row, h)
    return r


def match_colours(large, plain_large):
    """The details of `large` with the original's colours over larger distances."""
    blur = ImageFilter.GaussianBlur(BLUR)
    offset = ImageChops.subtract(plain_large.filter(blur), large.filter(blur), 1, 128)
    return ImageChops.add(large, offset, 1, -128)


def clean(cover):
    """Nearly empty is empty, nearly full is full."""
    return cover.point(lambda v: 0 if v < 10 else 255 if v > 245 else v)


def head_mask(size, head):
    x, y = factor * head[0] + factor // 2, factor * head[1] + factor // 2
    rx, ry = (17 * factor + 1) // 2, (15 * factor + 1) // 2
    m = Image.new('L', size)
    ImageDraw.Draw(m).ellipse((x - rx, y - rx, x + rx, y + ry), fill=255)
    return m.filter(ImageFilter.GaussianBlur(3 * factor // 2))


def crop(cover):
    """The rectangle with something in it, from a multiple of the factor on, or None."""
    r = cover.getbbox()
    return r and (r[0] // factor * factor, r[1] // factor * factor, r[2], r[3])


def finish(job):
    """Puts a graphic together from its enlarged layers: the graphic, position and size, pixels."""
    q, (left, top), head, small, large = job
    done = {}
    for n, s in small.items():
        m = large[n]
        if m.size != (factor * s.width, factor * s.height):
            raise ValueError(f'layer {n} enlarged to {m.size}, expected {(factor * s.width, factor * s.height)} '
                             f'at factor {factor}')
        if n in ('colour', 'light'):
            lanczos = s.resize(m.size, Image.LANCZOS)
            m = match_colours(m, lanczos)
            if not settlers(number):
                m = Image.blend(m, lanczos, .5)
        if head:
            x, y = int(head[0]), int(head[1])
            c = max(x - 16, 0), max(y - 16, 0), min(x + 17, s.width), min(y + 17, s.height)
            part = s.crop(c)
            part = superxbr.enlarge(part) if n == 'colour' else superxbr.enlarge(part.getchannel(0)).convert('RGB')
            if factor != 2:
                part = part.resize((factor * (c[2] - c[0]), factor * (c[3] - c[1])), Image.LANCZOS)
            face = m.copy()
            face.paste(part, (factor * c[0], factor * c[1]))
            m = Image.composite(face, m, head_mask(m.size, head))
        e = factor * MARGIN
        m = m.crop((e, e, m.width - e, m.height - e))
        done[n] = m if n == 'colour' else m.convert('L') if n == 'light' else clean(m.convert('L'))
    r = crop(done['cover'])
    if not r:
        return q, (0, 0, 0, 0), b''
    done = {n: m.crop(r) for n, m in done.items()}
    if q[0]:
        done['colour'].putalpha(done['cover'])
        pixels = done['colour'].tobytes()
        if q[2]:
            pixels += Image.merge('LA', (done['light'], done['share'])).tobytes()
    else:
        pixels = done['cover'].tobytes()
    return q, (left + r[0] // factor, top + r[1] // factor, r[2] - r[0], r[3] - r[1]), pixels


def upscale(command, source, target, model, factor):
    r = subprocess.run([*command, '-i', source, '-o', target, '-n', model, '-z', str(factor), '-s', str(factor), '-f', 'png'],
                       capture_output=True, text=True)
    if r.returncode or len(os.listdir(target)) != len(os.listdir(source)):
        sys.exit(f'{shlex.join(command)} failed ({r.returncode}):\n{r.stderr[-2000:]}')


def portion(pool, todo, target, work, command):
    """Makes the graphics `todo` and writes their pixels to <target>.bin and the rest to <target>.json."""
    source, result = os.path.join(work, 'in'), os.path.join(work, 'out')
    for d in (source, result):
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d)
    parts = pool.map(layers, todo, chunksize=4)
    plan = sheets([{n: im.size for n, im in p[3].items()} for p in parts], settlers(number))
    for j, (size, items) in enumerate(plan):
        sheet = Image.new('RGB', size)
        for i, n, x, y in items:
            sheet.paste(parts[i][3][n], (x, y))
        sheet.save(os.path.join(source, f'{j:05}.png'), compress_level=1)
    # The model and its own enlargement per target factor; sheets come back at the model's size and are reduced to
    # the target factor when the two differ (factor 2: settlers 2x, others 4x reduced to 2x, as before).
    model, mf = {2: ('realesr-animevideov3-x2', 2), 3: ('realesr-animevideov3-x3', 3)}[factor] if settlers(number) \
        else ('realesrgan-x4plus', 4)
    upscale(command, source, result, model, mf)
    large = [{} for _ in parts]
    for j, (size, items) in enumerate(plan):
        sheet = Image.open(os.path.join(result, f'{j:05}.png')).convert('RGB')
        if sheet.size != (mf * size[0], mf * size[1]):
            sys.exit(f'{os.path.join(result, f"{j:05}.png")}: the upscaler returned {sheet.size}, '
                     f'expected {(mf * size[0], mf * size[1])} (model {model} at {mf}x)')
        if mf != factor:
            sheet = sheet.resize((factor * size[0], factor * size[1]), Image.BOX)
        for i, n, x, y in items:
            w, h = parts[i][3][n].size
            large[i][n] = sheet.crop((factor * x, factor * y, factor * (x + w), factor * (y + h)))
    entries = []
    with open(target + '.bin', 'wb') as f:
        for q, place, pixels in pool.imap(finish, [(*p, m) for p, m in zip(parts, large)], chunksize=4):
            if pixels:
                entries.append((q, place, f.tell()))
                f.write(pixels + bytes(-len(pixels) % 4))
    with open(target + '.new', 'w') as f:
        json.dump(entries, f)
    os.replace(target + '.new', target + '.json')


def write_pack(path, portions):
    """One pack from the portions; its format is described in s3/play/src/hdpack.rs."""
    entries = []
    at = 0
    for p in portions:
        with open(p + '.json') as f:
            entries += [(q, place, at + o) for q, place, o in json.load(f)]
        at += os.path.getsize(p + '.bin')
    start = 16 + 40 * len(entries)
    with open(path + '.new', 'wb') as f:
        if factor == 2:
            f.write(b'S3HD0001' + struct.pack('<II', len(entries), 0))
        elif factor == 3:
            f.write(b'S3HD0002' + struct.pack('<II', len(entries), factor))
        else:
            sys.exit(f'invalid factor {factor}; only 2 and 3 are supported')
        for (kind, offset, clothes, i, j), (x, y, w, h), o in entries:
            if not (-32768 <= x < 32768 and -32768 <= y < 32768 and 0 < w < 65536 and 0 < h < 65536):
                sys.exit(f'graphic at {offset:#x}: position and size {(x, y, w, h)} do not fit the pack format '
                         f'at factor {factor}')
            f.write(struct.pack('<IIHHHHhhHHQQ', offset, clothes, kind, i, j, 0, x, y, w, h, start + o, 0))
        for p in portions:
            with open(p + '.bin', 'rb') as b:
                shutil.copyfileobj(b, f)
    os.replace(path + '.new', path)
    return len(entries)


def begin(f, n, fac=2):
    """In this process and in every one of the pool: the file to work on and the pack factor."""
    global file, number, factor
    file, number, factor = f, n, fac


def make(n, game, out, jobs, command):
    if factor not in (2, 3):
        sys.exit(f'invalid factor {factor}; only 2 and 3 are supported')
    path, source = os.path.join(out, n + '.s3hd'), s3gfx.path_of(game, n)
    if os.path.exists(path):
        with open(path, 'rb') as f:
            head = f.read(16)
        if head[:8] == b'S3HD0001':
            have = 2
        elif head[:8] == b'S3HD0002' and len(head) == 16:
            have = struct.unpack_from('<I', head, 12)[0]
        else:
            have = None
        if have != factor:
            sys.exit(f'{path}: the existing pack has factor {have}, requested is {factor}; '
                     f'packs of different factors need separate --out folders')
        print(f'{n}: {path} is there already', flush=True)
        return
    if not source:
        sys.exit(f'{game} has no GFX/siedler3_{n}.f8007e01f.dat')
    with open(source, 'rb') as f:
        begin(s3gfx.GraphicsFile(f.read()), n, factor)
    todo = graphics(file)
    step = 1200 if settlers(n) else 240
    work = os.path.join(out, 'work', f'{n}-x{factor}')
    os.makedirs(work, exist_ok=True)
    portions = [os.path.join(work, f'{i:03}') for i in range(-(-len(todo) // step))]
    with Pool(jobs, begin, (file, n, factor)) as pool:
        for i, p in enumerate(portions):
            if not os.path.exists(p + '.json'):
                t = time.time()
                portion(pool, todo[i * step:(i + 1) * step], p, work, command)
                print(f'{n}: portion {i + 1} of {len(portions)}, {time.time() - t:.0f} s', flush=True)
    count = write_pack(path, portions)
    shutil.rmtree(work)
    print(f'{n}: {count} graphics, {os.path.getsize(path) / 1e6:.0f} MB, factor {factor}', flush=True)


def main(args=None):
    global factor
    data = os.environ.get('XDG_DATA_HOME') or os.path.expanduser('~/.local/share')
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('game', help='folder of the game, with GFX in it')
    a.add_argument('--out', default=os.path.join(data, 's3-native', 'hd'), help='folder for the packs (%(default)s)')
    a.add_argument('--files', default=','.join(FILES), help='numbers of the graphics files (all: %(default)s)')
    a.add_argument('--jobs', type=int, default=max(1, (os.cpu_count() or 2) - 2), help='processes (%(default)s)')
    a.add_argument('--factor', type=int, choices=(2, 3), default=2,
                   help='enlargement factor of the packs: 2 writes S3HD0001 as before, 3 writes S3HD0002 (%(default)s)')
    a.add_argument('--upscayl', metavar='COMMAND', help='upscayl-bin with its options (default: the one in the Flatpak)')
    a.add_argument('--season', choices='spring summer autumn winter'.split(),
                   help='write the packs into the subfolder of that name, for season graphics (s3play --hd-seasons)')
    a = a.parse_args(args)
    factor = a.factor
    files = a.files.split(',')
    if unknown := set(files) - set(FILES):
        sys.exit(f'no such graphics file: {", ".join(sorted(unknown))}')
    out = os.path.abspath(a.out)
    if a.season:
        out = os.path.join(out, a.season)
    os.makedirs(out, exist_ok=True)
    command = shlex.split(a.upscayl) if a.upscayl else [p.format(work=os.path.join(out, 'work')) for p in FLATPAK.split()]
    for n in files:
        make(n, a.game, out, a.jobs, command)


if __name__ == '__main__':
    main()
