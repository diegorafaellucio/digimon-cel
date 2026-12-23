"""Pequenas touceiras e flores em escala do mapa, com gerador independente."""
from random import Random
from scene import tri, quad, tint, cos, sin, tau

_rng = Random(1393)
_u = _rng.uniform
_folhas = (0x8eb84b, 0x779d42, 0xb9d757, 0x66ae51, 0x81ba3f, 0xbad957)
def grass(x, y, size=1., shade=1., z=.04):
    cor = _rng.choice(_folhas)
    vento = _u(-.5, 1.05) * size
    for i in range(_rng.randint(3, 5)):
        lado = i * .66 - 1.05
        a, b = x + lado * size, y + _u(-.51, .51) * size
        largura = _u(.34, .75) * size
        h = _u(1.8, 4.2) * size * (1.15 - .24 * abs(lado))
        topo = a + lado * _u(.38, 1.32) * size + vento, b + _u(-.48, .48) * size, z + h
        tri((a-largura,b,z), (a+largura,b,z), topo, tint(cor, shade * _u(.84,1.18)))

def flowers(x, y, size=1., color=0xffed8f, z=.04):
    h = _u(3.15, 5.12) * size
    cx, cy = x + _u(-.8, .8) * size, y
    quad((x-.27*size,y,z), (x+.27*size,y,z),
         (cx+.18*size,cy,z+h), (cx-.18*size,cy,z+h), 0x508239)
    for s in [-1, 1]:
        tri((x,y,z+h*.3), (cx+s*2*size,cy,z+h*.59), (cx+s*.73*size,cy+.58*size,z+h*.62), 0x94c442)
    def pt(a, r, h0):
        return cx+r*cos(a)*size, cy+r*.79*sin(a)*size, z+h+h0*size
    t = _u(0, tau)
    for i in range(5):
        a = t + tau*i/5
        quad((cx,cy,z+h), pt(a-.47,1.26,.12), pt(a,1.77,.52), pt(a+.47,1.26,.12), color)
    tri(pt(t,.65,.34), pt(t+tau/3,.65,.34), pt(t+2*tau/3,.65,.34), 0xffad2f)
