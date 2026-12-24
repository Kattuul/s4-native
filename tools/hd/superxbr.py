"""Super-xBR: enlarges a picture to twice its size along its edges. Plain Python, needs only Pillow.

The method is Super-xBR by Hyllian. Written after two versions of it, both under the MIT licence below:
  https://github.com/libretro/common-shaders/blob/master/xbr/shaders/super-xbr/super-xbr-pass0.cg
  https://github.com/n0spaces/py-super-xbr/blob/HEAD/superxbr/superxbr.pyx (a port of the CPU version)
It follows the CPU version, except where the shader does it differently: the limits are taken anew for every point, the
third pass uses the brightness at the right point and reads only finished values of the second, and values are rounded
only at the end.

Copyright (c) 2015, 2016 Hyllian
Copyright (c) 2020 Matthew Schwartz

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit
persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""
from PIL import Image

G = .129633
WA = (2, 1, -1, 4, -1, 1)
WB = (2, 0, 0, 0, 0, 0)


def edge(l, w):
    """Compares the two diagonals of 4x4 brightnesses l[4*sx+sy]; <= 0: the one through 3, 6, 9, 12 wins."""
    d = lambda a, b: abs(l[a] - l[b])
    p = w[0] * (d(2, 5) + d(5, 8) + d(7, 10) + d(10, 13))
    q = w[0] * (d(1, 6) + d(6, 11) + d(4, 9) + d(9, 14))
    if w[1]:
        p += (w[1] * (d(3, 6) + d(9, 12)) + w[2] * (d(3, 9) + d(6, 12)) + w[3] * d(6, 9)
              + w[4] * (d(2, 8) + d(7, 13)) + w[5] * (d(1, 4) + d(11, 14)))
        q += (w[1] * (d(0, 5) + d(10, 15)) + w[2] * (d(0, 10) + d(5, 15)) + w[3] * d(5, 10)
              + w[4] * (d(4, 14) + d(1, 11)) + w[5] * (d(2, 7) + d(8, 13)))
    return p - q


def point(planes, at, e):
    """The new point between the 16 at the indices `at`, along the winning diagonal, within the values of the inner four."""
    a, b, c, d = (3, 12, 6, 9) if e <= 0 else (0, 15, 5, 10)
    r = []
    for p in planes:
        inner = p[at[5]], p[at[6]], p[at[9]], p[at[10]]
        v = -G * (p[at[a]] + p[at[b]]) + (G + .5) * (p[at[c]] + p[at[d]])
        r.append(max(min(v, max(inner)), min(inner)))
    return r


def enlarge(im):
    """An RGB or L picture in twice the size."""
    w, h = im.size
    W, H = 2 * w, 2 * h
    old = [[float(v) for v in b.tobytes()] for b in im.split()]
    new = [[0.] * (W * H) for _ in old]
    if len(old) > 2:
        light = lambda p, i: .2126 * p[0][i] + .7152 * p[1][i] + .0722 * p[2][i]
    else:
        light = lambda p, i: p[0][i]
    X = lambda x: 0 if x < 0 else W - 1 if x >= W else x
    Y = lambda y: 0 if y < 0 else H - 1 if y >= H else y
    R = range(-1, 3)
    for y in range(h):              # 1: the point in the middle of four of the picture's
        for x in range(w):
            at = [min(max(y + t, 0), h - 1) * w + min(max(x + s, 0), w - 1) for s in R for t in R]
            n = point(old, at, edge([light(old, i) for i in at], WA))
            j = 2 * y * W + 2 * x
            for o, q, v in zip(new, old, n):
                o[j] = o[j + 1] = o[j + W] = q[y * w + x]
                o[j + W + 1] = v
    for y in range(0, H, 2):        # 2: the other points, on the grid turned by 45 degrees
        for x in range(0, W, 2):
            for px, py in (x + 1, y), (x, y + 1):
                at = [Y(s - t + py) * W + X(s + t - 1 + px) for s in R for t in R]
                n = point(new, at, edge([light(new, i) for i in at], WB))
                for o, v in zip(new, n):
                    o[py * W + px] = v
    end = [[0.] * (W * H) for _ in new]
    R = range(-2, 2)
    for y in range(H):              # 3: smooths, and moves the grid by half a point to where it belongs
        for x in range(W):
            at = [Y(y + t) * W + X(x + s) for s in R for t in R]
            n = point(new, at, edge([light(new, i) for i in at], WA))
            for z, v in zip(end, n):
                z[y * W + x] = v
    bands = [Image.frombytes('L', (W, H), bytes(int(max(0, min(255, v + .5))) for v in z)) for z in end]
    return Image.merge(im.mode, bands) if len(bands) > 1 else bands[0]
