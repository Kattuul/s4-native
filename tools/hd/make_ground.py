#!/usr/bin/env python3
"""Puts the tiles for `s3play --hd-ground eigen` together: takes the ones rendered by render_grass.py and render_ground.py,
and gives them the mean colours of the ground in your copy of the game, a little darker and calmer. Needs Pillow.
   tools/hd/make_ground.py GAME RENDERED [--out FILE] [--scale 2|3]
The result is derived from the game's graphics: keep it, like the packs, on your computer. s3play finds it by S3_HD_BODEN.

File, little-endian: edge of a tile in pixels (128 x scale) and number of tiles, 32 bits each; then for every tile, in
the order of KINDS, its pixels of 4 bytes: red, green, blue, height."""
import argparse
import os
import struct
import sys

from PIL import Image, ImageStat

import s3gfx

KINDS = 'gras sand erde fels schnee schlamm wueste sumpf lava weg wasser'.split()
EDGE = 768      # of the rendered tiles: 6 pixels for one of the game's
# The picture in the game's ground file (00) with the colour of a kind; path and water keep their own.
MODEL = dict(gras=0, sand=31, erde=35, fels=21, schnee=24, schlamm=4, wueste=18, sumpf=7, lava=36)
# Brightness and saturation in comparison with it, and contrast in comparison with the rendered tile.
TONE = dict(gras=(.92, .8), schnee=(.95, .8), sand=(.82, .6), wueste=(.88, .8), sumpf=(.95, .62), lava=(.92, .74), weg=(1, 1))
CONTRAST = dict(fels=1.35, weg=1.35, wueste=1.4, lava=.85)


def byte(v):
    return max(0, min(255, round(v)))


def model(file, kind):
    """Mean and deviation of the three colours in the game's ground, without the red line along its seams."""
    pixels = [p for p in file.ground(MODEL[kind]) if kind == 'lava' or not (p[0] > 90 and p[1] < 40)]
    mean = [sum(p[c] for p in pixels) / len(pixels) for c in range(3)]
    return mean, [(sum((p[c] - mean[c]) ** 2 for p in pixels) / len(pixels)) ** .5 for c in range(3)]


def rendered(folder, name, mode):
    im = Image.open(os.path.join(folder, name + '.png')).convert(mode)
    if im.size != (EDGE, EDGE):
        sys.exit(f'{name}.png: not {EDGE} x {EDGE}')
    return im


def grass(file, folder, less):
    """The grass has no heights: they come from its brightness."""
    im = rendered(folder, 'gras', 'RGB')
    small = ImageStat.Stat(im.reduce(6))
    mean, dev = model(file, 'gras')
    im = Image.merge('RGB', [
        b.point(lambda v, c=c: byte(mean[c] + (v - small.mean[c]) * min(1., dev[c] / small.stddev[c])))
        for c, b in enumerate(im.split())]).reduce(less)
    height = im.convert('L')
    middle = ImageStat.Stat(height).mean[0]
    return im, height.point(lambda v: byte(128 + (v - middle) * 3.2))


def tile(file, folder, kind, scale):
    less = EDGE // 128 // scale
    if kind == 'gras':
        im, height = grass(file, folder, less)
    else:
        im, height = rendered(folder, kind, 'RGB').reduce(less), rendered(folder, kind + '_h', 'L').reduce(less)
    if kind != 'wasser':
        now = ImageStat.Stat(im).mean
        want = model(file, kind)[0] if kind in MODEL and kind != 'gras' else now
        grey = .3 * want[0] + .59 * want[1] + .11 * want[2]
        bright, colourful = TONE.get(kind, (.92, .82))
        want = [bright * (grey + (v - grey) * colourful) for v in want]
        contrast = CONTRAST.get(kind, 1)
        im = Image.merge('RGB', [
            b.point(lambda v, c=c: byte(want[c] + (v - now[c]) * contrast * want[c] / max(now[c], 1)))
            for c, b in enumerate(im.split())])
    return Image.merge('RGBA', (*im.split(), height)).tobytes()


def main(args=None):
    data = os.environ.get('XDG_DATA_HOME') or os.path.expanduser('~/.local/share')
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('game', help='folder of the game, with GFX in it')
    a.add_argument('rendered', help='folder with the rendered tiles')
    a.add_argument('--out', default=os.path.join(data, 's3-native', 'hd', 'ground.bin'), help='file to write (%(default)s)')
    a.add_argument('--scale', type=int, choices=(2, 3), default=2, help='s3play takes 2 (%(default)s)')
    a = a.parse_args(args)
    path = s3gfx.path_of(a.game, '00')
    if not path:
        sys.exit(f'{a.game}: no GFX/siedler3_00.f8007e01f.dat')
    with open(path, 'rb') as f:
        file = s3gfx.GraphicsFile(f.read())
    tiles = struct.pack('<2I', 128 * a.scale, len(KINDS)) + b''.join(tile(file, a.rendered, k, a.scale) for k in KINDS)
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    with open(a.out, 'wb') as f:
        f.write(tiles)
    print(f'{a.out}: {len(KINDS)} tiles of {128 * a.scale} x {128 * a.scale}')


if __name__ == '__main__':
    main()
