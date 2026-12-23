"""Copas irregulares, raízes e moitas compartilhadas pelos cenários."""
from math import cos, sin, tau
from random import Random

from scene import beam, quad, shadow, tint, tri


_rng = Random(809317)
_rand = _rng.uniform
_leaf = (0x499851, 0x63AC42, 0x7CB542, 0x348456, 0x77B844)


def _tuft(x, y, z, w, d, h, color, size, big=False):
    """As bordas sobem e descem ao redor da copa, com folhas soltas nas pontas."""
    n = 8 if big else 6
    phase = _rand(0, tau)
    layers = []
    for dz, radius in [(-.55, .76), (-.04, 1), (.6, .74)]:
        band = []
        for i in range(n):
            a = phase + tau * (i + _rand(-.14, .14)) / n
            s = radius * _rand(.89, 1.17)
            band.append((x + w * s * cos(a), y + d * s * sin(a),
                         z + h * (dz + _rand(-.17, .17))))
        layers.append(band)
    bottom = (x + .13 * w, y - .05 * d, z - h)
    peak = (x - .22 * w, y - .1 * d, z + h)
    a, b, c = layers
    for j in range(n):
        i = j - 1
        tri(bottom, a[j], a[i], tint(color, .74))
        quad(a[i], a[j], b[j], b[i], tint(color, _rand(.82, .98)))
        quad(b[i], b[j], c[j], c[i], tint(color, _rand(.99, 1.1)))
        tri(c[i], c[j], peak, tint(color, _rand(1.08, 1.22)))
        if sin(phase + tau * j / n) < -.45 or _rng.random() < .18:
            continue
        px, py, pz = c[j] if j % 2 else b[j]
        for s in (-1, 1):
            r = size * _rand(.8, 1.2)
            tri((px, py, pz - 2.4*r),
                (px + s * 4.5*r, py + 1.5*r, pz + 2.9*r),
                (px - .7*s*r, py + 1.9*r, pz + 1.2*r),
                tint(color, _rand(1.15, 1.48)))


def bush(x, y, size=1., shade=1., z=0.):
    """Moita baixa de 40 × 24 px, ancorada na base."""
    s = size
    shadow(x, y, z+.07, 21*s, 9*s, .32)
    for i, (dx, dy, dz, r) in enumerate([
        (-11, 0, 8, 10), (10, -1, 9, 11), (1, 0, 15, 14),
        (-6, 5, 6, 8), (7, 6, 6, 7),
    ]):
        hue = _rng.choice(_leaf) if i != 2 else _rng.choice([0x8BBB42, 0x74B449, 0x70AF37])
        _tuft(x + dx*s, y + dy*s, z + dz*s, r*s, r*.6*s, r*.76*s, tint(hue, shade), s)


def tree(x, y, size=1., shade=1., z=0.):
    """Árvore frondosa de 105 × 126 px, ancorada no centro das raízes."""
    s = size
    shadow(x, y, z+.06, 47*s, 26*s, .22)
    shadow(x, y, z+.11, 13*s, 8*s, .46)
    wood = tint(_rng.choice([0x855137, 0x754C36, 0x724834]), shade)
    lean = _rand(-5, 5)
    def pos(dx, dy, dz):
        return (x + dx*s, y + dy*s, z + dz*s)

    for i in range(5):
        a = i * tau / 5 + .33
        beam(pos(0, 0, 9), pos(14*cos(a), 8*sin(a), .2), 4.8*s, wood, n=5, top=1.2*s)
    beam(pos(0, 0, .1), pos(lean, -1, 40), 7.7*s, wood, n=8, top=4.9*s)
    beam(pos(lean, -1, 39), pos(-lean, 0, 80), 5.5*s, wood, n=7, top=3.2*s)
    for i in range(5):
        a = i * tau / 5 + .13
        mid = pos(18*cos(a), 9*sin(a), 55 + _rand(-6, 6))
        beam(pos(lean, -1, 31 + i*3), mid, 3.8*s, wood, n=6, top=2.6*s)
        beam(mid, pos(29*cos(a), 17*sin(a), 81), 2.8*s, wood, n=6, top=1.7*s)

    # The shaded skirt, windward crown and sunlit top have different
    # silhouettes. Keep the lower branches visible between the lobes.
    phase = _rand(0, tau)
    for layer, (count, radius, z0, width, height, palette) in enumerate([
        (6, 29, 82, 24, 23, [0x2E7D49, 0x49964B, 0x478C3B]),
        (5, 21, 107, 24, 27, [0x639F3A, 0x82B542, 0x62AF4A]),
        (3, 11, 129, 21, 21, [0x86C043, 0x8AB741, 0xA2C84F]),
    ]):
        for i in range(count):
            a = phase + tau * i / count + layer * .47
            dx, dy = radius * cos(a) - layer * 3, radius * .63 * sin(a)
            p = pos(dx, dy, z0 + _rand(-6, 6))
            color = tint(_rng.choice(palette), shade * _rand(.94, 1.06))
            _tuft(*p, width*s, width*.59*s, height*s, color, 1.65*s, True)
