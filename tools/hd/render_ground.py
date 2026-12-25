"""Renders one kind of ground for `s3play --hd-ground eigen` in Blender: a seamless tile seen from above, a real relief of
128 x 128 of the game's pixels, made from noise alone. Reads nothing of the game.
   blender --background --factory-startup --python tools/hd/render_ground.py -- KIND FOLDER
KIND: sand erde fels schnee schlamm wueste sumpf lava weg wasser (render_grass.py makes gras).
Writes KIND.png (768 x 768) and KIND_h.png, its heights in 8 bits. make_ground.py puts them together."""
import math
import sys

import bpy
import numpy as np

KINDS = 'sand erde fels schnee schlamm wueste sumpf lava weg wasser'.split()
args = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
if len(args) != 2 or args[0] not in KINDS:
    sys.exit(__doc__)
art, ziel = args
K = 128.0   # edge of the tile in the game's pixels
N = 768     # and in rendered ones
S = bpy.context.scene
for o in list(bpy.data.objects):
    bpy.data.objects.remove(o)
y, x = np.mgrid[0:N, 0:N] * (K / N)
fx = np.fft.fftfreq(N, 1 / N)
FX, FY = np.meshgrid(fx, fx)

def rausch(seed, f0, f1, p=1.0, w=0.0, s=1.0):
    """Periodic noise: f0 to f1 waves per tile, falling off as f^-p, turned by w degrees, stretched s times; deviation 1."""
    a = math.radians(w)
    u = FX * math.cos(a) + FY * math.sin(a)
    v = -FX * math.sin(a) + FY * math.cos(a)
    f = np.hypot(u * s, v)
    A = np.where((f >= f0) & (f <= f1), np.maximum(f, 1e-06) ** (-p), 0)
    r = np.fft.ifft2(np.fft.fft2(np.random.default_rng(seed).normal(size=(N, N))) * A).real
    return (r - r.mean()) / r.std()

def zellen(seed, n, sx=1.0, w=0.0, X=x, Y=y):
    """Distance to the nearest and second nearest of n points, number of the nearest (periodic, stretched)."""
    r = np.random.default_rng(seed)
    P = r.uniform(0, K, (n, 2))
    a = math.radians(w)
    c, s = (math.cos(a), math.sin(a))
    d1 = np.full((N, N), 1000000000.0)
    d2 = d1.copy()
    k = np.zeros((N, N), int)
    for i, (px, py) in enumerate(P):
        for ox in (-K, 0, K):
            for oy in (-K, 0, K):
                dx, dy = (X - px - ox, Y - py - oy)
                d = np.hypot((dx * c + dy * s) / sx, -dx * s + dy * c)
                m = d < d1
                d2 = np.where(m, d1, np.minimum(d2, d))
                d1 = np.where(m, d, d1)
                k = np.where(m, i, k)
    return (d1, d2, k)

def lin(c):
    c = np.asarray(c, float) / 255
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)

def verlauf(t, P):
    P = lin(P)
    t = np.clip(t, 0, 1) * (len(P) - 1.001)
    i = t.astype(int)
    u = (t - i)[..., None]
    return P[i] * (1 - u) + P[i + 1] * u
g = lambda t, a, b: np.clip((t - a) / (b - a), 0, 1) ** 2 * (3 - 2 * np.clip((t - a) / (b - a), 0, 1))

def steine(n, seed, r0, r1, h, C):
    """Puts single flat stones of the colour STEIN on the relief."""
    q = np.random.default_rng(seed)
    for _ in range(n):
        px, py, r, s, a = (q.uniform(0, K), q.uniform(0, K), q.uniform(r0, r1) * q.uniform(0.6, 1), q.uniform(0.6, 0.95), q.uniform(0, 3.14))
        f = q.uniform(0.75, 1.2)
        dx = (x - px + K / 2) % K - K / 2
        dy = (y - py + K / 2) % K - K / 2
        u = dx * math.cos(a) + dy * math.sin(a)
        v = (-dx * math.sin(a) + dy * math.cos(a)) / s
        e = 1 - (np.hypot(u, v) / r * (1 + 0.12 * rau)) ** 2
        m = e > 0
        z = np.sqrt(e.clip(0)) * r * 0.55
        m &= z + h > h
        h[m] = (h + z)[m]
        C[m] = lin(STEIN) * f * (0.9 + 0.1 * rau[m])[:, None]
    return (h, C)
rau = rausch(5, 30, 160, 0.6)

def splitter(seed, n, sx=1.0, w=0.0, X=x, Y=y):
    """Like zellen(), for many small cells: looks only around each point."""
    r = np.random.default_rng(seed)
    P = r.uniform(0, K, (n, 2))
    a = math.radians(w)
    c, s = (math.cos(a), math.sin(a))
    R0 = int(3.2 * sx * K / math.sqrt(n) * N / K)
    d1 = np.full((N, N), 1000000000.0)
    d2 = d1.copy()
    k = np.zeros((N, N), int)
    o = np.arange(-R0, R0 + 1)
    for i, (px, py) in enumerate(P):
        I = np.ix_((int(py * N / K) + o) % N, (int(px * N / K) + o) % N)
        dx = (X[I] - px + K / 2) % K - K / 2
        dy = (Y[I] - py + K / 2) % K - K / 2
        d = np.hypot((dx * c + dy * s) / sx, -dx * s + dy * c)
        a1 = d1[I]
        m = d < a1
        d2[I] = np.where(m, a1, np.minimum(d2[I], d))
        k[I] = np.where(m, i, k[I])
        d1[I] = np.where(m, d, a1)
    return (d1, d2, k)
# h: heights, C: linear colours
if art == 'fels':
    # flat scree of many small sharp pieces; drawn by colour, hardly by relief
    X = x + 0.8 * rausch(1, 6, 40, 1.0)
    Y = y + 0.8 * rausch(2, 6, 40, 1.0)
    q = np.random.default_rng(4)
    d1, d2, k = splitter(3, 1500, 1.7, 18, X, Y)
    e = d2 - d1
    D1, D2, g_ = splitter(13, 170, 1.8, 24, X + 2 * rausch(21, 8, 60, 0.8), Y + 2 * rausch(22, 8, 60, 0.8))
    E = D2 - D1
    st = q.uniform(-1, 1, 1500)[k]
    gr = q.uniform(-1, 1, 170)[g_]
    kip = q.uniform(-0.16, 0.16, (1500, 2))[k]
    px = np.random.default_rng(3).uniform(0, K, (1500, 2))[k]
    h = 0.34 * st + 0.42 * gr + kip[..., 0] * ((x - px[..., 0] + K / 2) % K - K / 2) + kip[..., 1] * ((y - px[..., 1] + K / 2) % K - K / 2) + 0.28 * rausch(6, 5, 40, 1.2) + 0.1 * rau - 0.4 * np.exp(-e / 0.35) - 0.35 * np.exp(-E / 0.6)
    t = 0.5 + 0.17 * st + 0.11 * gr + 0.09 * rausch(8, 3, 14, 1.1) + 0.07 * rausch(9, 60, 300, 0.3)
    C = verlauf(t, [(50, 50, 46), (82, 82, 74), (112, 111, 100), (150, 147, 132)])
    z = q.uniform(0, 1, 1500)[k]
    C = np.where((z < 0.15)[..., None], C * 0.45 + 0.55 * lin((92, 104, 126)) * (0.7 + 0.6 * t)[..., None], C)
    C = np.where((z > 0.91)[..., None], C * 0.45 + 0.55 * lin((112, 88, 56)) * (0.7 + 0.6 * t)[..., None], C)
    moos = (rausch(10, 2, 12, 1.2) + 0.75 * q.uniform(-1, 1, 1500)[k] + 0.2 * rau > 0.85) * 0.62
    C = C * (1 - moos[..., None]) + lin((84, 90, 38)) * (0.7 + 0.6 * t)[..., None] * moos[..., None]
elif art == 'weg':
    # trodden path: almost even, fine grain, small stones
    h = 0.16 * rausch(1, 4, 14, 1.2) + 0.12 * rausch(2, 20, 90, 0.9) + 0.07 * rau
    q = np.random.default_rng(6)
    d1, d2, k = splitter(5, 2600, 1.3, 0)
    st = q.uniform(-1, 1, 2600)[k]
    C = verlauf(0.5 + 0.11 * st + 0.1 * rausch(5, 3, 20, 1.0) + 0.1 * rausch(7, 60, 300, 0.2), [(92, 66, 40), (126, 96, 60), (154, 122, 80), (184, 152, 106)])
    STEIN = (158, 142, 114)
    h, C = steine(330, 9, 0.3, 0.85, h, C)
elif art == 'sand':
    ph = 0.9 * rausch(1, 1, 6, 1.6) + 0.25 * rausch(2, 5, 16, 1.0)
    r = np.sin(2 * math.pi * (5 * x + 13 * y) / K + 2.4 * ph)
    st = 0.55 + 0.45 * np.clip(rausch(3, 1, 5, 1.0), -1, 1)
    h = 0.42 * st * (r + 0.25 * np.cos(2 * math.pi * (10 * x + 26 * y) / K + 4.8 * ph)) + 0.8 * rausch(4, 2, 9, 1.4) + 0.05 * rau + 0.05 * rausch(6, 100, 300, 0)
    C = verlauf(0.5 + 0.1 * r * st + 0.12 * rausch(7, 2, 20, 1.0) + 0.07 * rausch(8, 90, 330, 0), [(150, 112, 54), (182, 142, 74), (206, 168, 98), (226, 194, 128)])
    STEIN = (170, 150, 112)
    h, C = steine(26, 9, 0.5, 1.1, h, C)
elif art == 'erde':
    h = 0.9 * rausch(1, 3, 14, 1.4) + 0.2 * rausch(2, 10, 60, 1.2) + 0.05 * rau + 0.03 * rausch(6, 90, 300, 0)
    d1, d2, k = zellen(3, 260)
    h -= 0.35 * np.exp(-(d2 - d1) / 0.35) * g(rausch(4, 2, 9, 1.0), 0, 0.9)
    C = verlauf(0.5 + 0.09 * rausch(5, 3, 16, 1.1) + 0.07 * rausch(7, 60, 300, 0.2) + 0.05 * h, [(104, 72, 42), (134, 98, 58), (158, 120, 74), (182, 146, 96)])
    STEIN = (150, 136, 112)
    h, C = steine(120, 9, 0.45, 1.5, h, C)
elif art == 'schnee':
    h = 1.0 * rausch(1, 3, 12, 1.4, -20, 1.8) + 0.22 * rausch(2, 8, 40, 1.2, -20, 2.5) + 0.06 * rausch(3, 80, 300, 0)
    C = verlauf(0.6 + 0.12 * rausch(4, 2, 14, 1.0) + 0.05 * rausch(3, 80, 300, 0), [(172, 188, 204), (204, 216, 226), (226, 234, 238), (240, 244, 244)])
elif art == 'wasser':
    h = 0.62 * rausch(1, 3, 14, 1.1, 20, 1.9) + 0.12 * rausch(2, 10, 30, 1.0, -15, 1.8)
    C = np.ones((N, N, 3)) * lin((60, 108, 150))
elif art == 'schlamm':
    h = 0.9 * rausch(1, 3, 16, 1.4) + 0.45 * rausch(2, 14, 70, 1.0) + 0.1 * rau
    h = np.maximum(h, -0.55 + 0.02 * rau)
    C = verlauf(0.5 + 0.22 * h + 0.08 * rausch(5, 30, 200, 0.3), [(34, 26, 16), (58, 46, 26), (82, 68, 36), (104, 92, 48)])
elif art == 'wueste':
    # fine, dense, broken ripples, almost level; drawn by colour
    ph = 1.1 * rausch(1, 2, 9, 1.3) + 0.35 * rausch(2, 8, 26, 1.0)
    r = np.sin(2 * math.pi * (3 * x + 27 * y) / K + 2.2 * ph)
    r2 = np.sin(2 * math.pi * (-4 * x + 38 * y) / K + 2.6 * rausch(12, 2, 11, 1.2))
    st = g(rausch(3, 2, 9, 1.0) + 0.25 * rausch(13, 10, 40, 0.8), -1.1, 0.9)
    r = r * st + 0.55 * r2 * (1 - st)
    h = 0.17 * r + 0.35 * rausch(4, 2, 9, 1.4) + 0.05 * rau
    C = verlauf(0.52 + 0.13 * r + 0.1 * rausch(7, 2, 20, 1.0) + 0.08 * rausch(8, 60, 330, 0.1), [(132, 88, 28), (166, 120, 44), (192, 146, 62), (216, 174, 92)])
    STEIN = (150, 118, 70)
    h, C = steine(18, 9, 0.4, 0.9, h, C)
elif art == 'sumpf':
    # wet moss in dark and light tufts, with small puddles
    b = rausch(1, 4, 22, 0.9, -12, 2.2)
    f = rausch(2, 24, 120, 0.5, -10, 1.8)
    q = rausch(3, 5, 30, 0.8, -6, 2.4) + 0.35 * rausch(4, 30, 120, 0.5)
    n = g(q, 1.35, 1.75)
    h = 0.3 * b + 0.16 * f + 0.05 * rau
    h = h * (1 - n) - 0.45 * n
    C = verlauf(0.5 + 0.15 * b + 0.12 * f + 0.06 * rausch(5, 60, 300, 0.2), [(10, 34, 22), (20, 62, 34), (36, 88, 42), (66, 116, 54)])
    t = np.clip(0.5 + 0.2 * rausch(6, 20, 90, 0.6), 0, 1)[..., None]
    C = C * (1 - 0.8 * n[..., None]) + 0.8 * n[..., None] * (lin((16, 62, 54)) * (1 - t) + lin((46, 108, 90)) * t)
elif art == 'lava':
    # cooled orange plates with a dark net of cracks
    X = x + 0.7 * rausch(1, 5, 40, 1.0)
    Y = y + 0.7 * rausch(2, 5, 40, 1.0)
    q = np.random.default_rng(4)
    d1, d2, k = splitter(3, 620, 1.8, 24, X, Y)
    e = d2 - d1
    st = q.uniform(-1, 1, 620)[k]
    br = 0.42 + 0.2 * rausch(14, 3, 20, 1.0)
    ri = np.exp(-(e / br.clip(0.12)) ** 2)
    h = 0.16 * st + 0.12 * rausch(6, 6, 50, 1.0) + 0.06 * rau - 0.45 * ri
    t = 0.56 + 0.13 * st + 0.13 * rausch(8, 2, 14, 1.1) + 0.09 * rausch(9, 50, 300, 0.3) - 0.16 * np.exp(-e / 1.1)
    C = verlauf(t, [(88, 36, 10), (140, 66, 14), (182, 96, 22), (214, 136, 48)])
    C = C * (1 - 0.88 * ri[..., None]) + lin((34, 18, 12)) * 0.88 * ri[..., None]
M = bpy.data.materials.new('m')
M.use_nodes = True
T = M.node_tree
b = T.nodes['Principled BSDF']
b.inputs['Roughness'].default_value = 0.42 if art == 'wasser' else 0.9
b.inputs['Specular IOR Level'].default_value = 0.5 if art == 'wasser' else 0.12
v = T.nodes.new('ShaderNodeVertexColor')
v.layer_name = 'f'
T.links.new(v.outputs[0], b.inputs['Base Color'])
# The mesh goes on beyond the tile, so that shadows and ambient light fit across its edges.
rd = 48
idx = np.arange(-rd, N + rd + 1)
I, J = np.meshgrid(idx, idx)
H = h[J % N, I % N]
n = len(idx)
V = np.stack([I * K / N, J * K / N, H], -1).reshape(-1, 3).astype('f')
q = (np.arange(n - 1)[:, None] * n + np.arange(n - 1)).ravel()
F = np.stack([q, q + 1, q + n + 1, q + n], 1)
me = bpy.data.meshes.new('b')
me.vertices.add(len(V))
me.vertices.foreach_set('co', V.ravel())
me.loops.add(F.size)
me.loops.foreach_set('vertex_index', F.ravel())
me.polygons.add(len(F))
me.polygons.foreach_set('loop_start', np.arange(0, F.size, 4))
me.update()
me.validate()
me.polygons.foreach_set('use_smooth', np.ones(len(F), bool))
at = me.color_attributes.new('f', 'FLOAT_COLOR', 'POINT')
at.data.foreach_set('color', np.concatenate([C[J % N, I % N].reshape(-1, 3).clip(0, 1), np.ones((len(V), 1))], 1).astype('f').ravel())
me.materials.append(M)
S.collection.objects.link(bpy.data.objects.new('b', me))
l = bpy.data.lights.new('s', 'SUN')
l.energy = 3.1
l.color = (1, 0.95, 0.86)
l.angle = 0.06
o = bpy.data.objects.new('s', l)
o.rotation_euler = (math.radians(46), 0, math.radians(-62))
S.collection.objects.link(o)
W = bpy.data.worlds.new('w')
S.world = W
W.use_nodes = True
W.node_tree.nodes['Background'].inputs[0].default_value = (0.8, 0.9, 1, 1)
W.node_tree.nodes['Background'].inputs[1].default_value = 0.45
c = bpy.data.cameras.new('c')
c.type = 'ORTHO'
c.ortho_scale = K
o = bpy.data.objects.new('c', c)
o.location = (64, 64, 50)
S.collection.objects.link(o)
S.camera = o
S.render.engine = 'CYCLES'
S.cycles.samples = 40
S.cycles.use_denoising = False
S.view_settings.view_transform = 'Standard'
S.render.resolution_x = S.render.resolution_y = N
S.render.image_settings.color_mode = 'RGB'
S.render.filepath = f'{ziel}/{art}.png'
bpy.ops.render.render(write_still=True)
lo, hi = np.percentile(h, (1, 99))
z = ((h - lo) / (hi - lo)).clip(0, 1)
im = bpy.data.images.new('h', N, N)
im.colorspace_settings.name = 'Non-Color'
im.pixels.foreach_set(np.repeat(z[..., None], 4, 2).astype('f').ravel())
im.filepath_raw = f'{ziel}/{art}_h.png'
im.file_format = 'PNG'
im.save()
print('done:', art)
