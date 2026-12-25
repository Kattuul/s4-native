"""Renders the grass for `s3play --hd-ground eigen` in Blender: a seamless tile of 80000 blades seen from above, 128 x 128
of the game's pixels. Reads nothing of the game.
   blender --background --factory-startup --python tools/hd/render_grass.py -- FOLDER
Writes gras.png (768 x 768). render_ground.py makes the other kinds, make_ground.py puts them together."""
import math
import os
import sys

import bpy
import numpy as np

R = np.random.default_rng(3)
K = 128.0
args = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
if len(args) != 1:
    sys.exit(__doc__)
ziel = os.path.join(args[0], 'gras.png')
S = bpy.context.scene
for o in list(bpy.data.objects):
    bpy.data.objects.remove(o)

def feld(n, fmax, seed):
    """Periodic noise of n waves, stretched along the blades."""
    r = np.random.default_rng(seed)
    W = []
    while len(W) < n:
        a, b = r.integers(-fmax, fmax + 1, 2)
        if a * a + b * b < 9 or abs(a * 0.9 - b * 0.44) > fmax * 0.4:
            continue
        W.append((a, b, r.uniform(0, 6.283), 1 / math.hypot(a, b) ** 0.6))
    N = math.sqrt(sum((w[3] ** 2 for w in W)) / 2)
    return lambda x, y: sum((w[3] * np.sin(2 * math.pi * (w[0] * x + w[1] * y) / K + w[2]) for w in W)) / N
f1, f2 = (feld(40, 9, 1), feld(40, 16, 2))

def lin(c):
    c = np.asarray(c, float) / 255
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
PAL = lin([(38, 62, 8), (70, 98, 10), (104, 124, 14), (142, 140, 26), (150, 112, 30)])

def farbe(t):
    t = np.clip(t, 0, 3.999)
    i = t.astype(int)
    u = (t - i)[:, None]
    return PAL[i] * (1 - u) + PAL[i + 1] * u
# Blades: place, colour, direction, length, width, height
n = 80000
x, y = (R.uniform(0, K, n), R.uniform(0, K, n))
t = 1.6 + 0.26 * f1(x, y) + 0.34 * f2(x, y) + R.normal(0, 0.35, n)
C = farbe(t) * R.uniform(0.8, 1.25, (n, 1))
w = np.radians(-26) + R.normal(0, 0.42, n)
L = R.uniform(2.5, 6, n)
B = R.uniform(0.28, 0.6, n)
H = R.uniform(0.8, 2.2, n) * (1 + 0.25 * f1(x, y).clip(-1, 1))
dx, dy = (np.cos(w), np.sin(w))
V = []
Fc = []
Vc = []
for ox in (-K, 0, K):
    for oy in (-K, 0, K):
        m = (x + ox > -12) & (x + ox < K + 12) & (y + oy > -12) & (y + oy < K + 12)
        X, Y = (x[m] + ox, y[m] + oy)
        a, b, l, q, h, c = (dx[m], dy[m], L[m], B[m], H[m], C[m])
        P = []
        for s, z, k in ((0, 0, 1), (0.45, 0.85, 0.9), (1, 1, 0.05)):
            for v in (-1, 1):
                P.append(np.stack([X + a * l * s - b * q * k * v / 2, Y + b * l * s + a * q * k * v / 2, h * z], 1))
        P = np.stack(P, 1)
        g = len(V) and sum((len(p) for p in V))
        V.append(P.reshape(-1, 3))
        Vc.append(np.repeat(c, 6, 0) * np.tile([0.55, 0.55, 0.95, 0.95, 1.2, 1.2], len(c))[:, None])
        i = np.arange(len(c))[:, None] * 6 + g
        Fc += [i + [0, 1, 3, 2], i + [2, 3, 5, 4]]
V, Vc, Fc = (np.concatenate(V), np.concatenate(Vc), np.concatenate(Fc))
me = bpy.data.meshes.new('gras')
me.from_pydata(V.tolist(), [], Fc.tolist())
at = me.color_attributes.new('f', 'FLOAT_COLOR', 'POINT')
at.data.foreach_set('color', np.concatenate([Vc, np.ones((len(Vc), 1))], 1).astype('f').ravel())

def mat(attr, c=None):
    M = bpy.data.materials.new('m')
    M.use_nodes = True
    T = M.node_tree
    b = T.nodes['Principled BSDF']
    b.inputs['Roughness'].default_value = 0.8
    b.inputs['Specular IOR Level'].default_value = 0.15
    if attr:
        q = T.nodes.new('ShaderNodeVertexColor')
        q.layer_name = 'f'
        T.links.new(q.outputs[0], b.inputs['Base Color'])
    else:
        b.inputs['Base Color'].default_value = (*c, 1)
    return M
me.materials.append(mat(1))
S.collection.objects.link(bpy.data.objects.new('gras', me))
bpy.ops.mesh.primitive_plane_add(size=400, location=(64, 64, 0))
bpy.context.object.data.materials.append(mat(0, lin((58, 62, 12))))
l = bpy.data.lights.new('s', 'SUN')
l.energy = 3.1
l.angle = 0.1
o = bpy.data.objects.new('s', l)
o.rotation_euler = (math.radians(34), 0, math.radians(-62))
S.collection.objects.link(o)
W = bpy.data.worlds.new('w')
S.world = W
W.use_nodes = True
W.node_tree.nodes['Background'].inputs[0].default_value = (0.8, 0.9, 1, 1)
W.node_tree.nodes['Background'].inputs[1].default_value = 0.55
c = bpy.data.cameras.new('c')
c.type = 'ORTHO'
c.ortho_scale = K
o = bpy.data.objects.new('c', c)
o.location = (64, 64, 50)
S.collection.objects.link(o)
S.camera = o
S.render.engine = 'CYCLES'
S.cycles.samples = 48
S.cycles.use_denoising = False
S.view_settings.view_transform = 'Standard'
S.render.resolution_x = S.render.resolution_y = 768
S.render.filepath = ziel
S.render.image_settings.color_mode = 'RGB'
bpy.ops.render.render(write_still=True)
print('done: gras')
