"""Academia Verde de PC. Execute python -B pc/academia.py.

Em TRAI00.MAP os grupos 84–99 (pedra), 100–108 (tronco) e 109–187
(cascata e espuma) aparecem como objetos separados do terreno. A malha
reconstrói esses volumes mantendo a posição das outras estações.
"""

from math import sin, cos, pi, tau, sqrt, hypot, ceil
from pathlib import Path
from random import Random
from unittest.mock import patch
import runpy
import struct
import sys

PC = Path(__file__).resolve().parent
MAPAS = PC.parent / 'src/maps'
sys.dont_write_bytecode = True
sys.path.insert(0, str(MAPAS))
import scene
import arvores
from scene import ball, beam, cylinder, quad, shadow, tri, tint
from gramado import grass, flowers

arvore_base = arvores.tree


def arvore(x,y,s,cor):
    # A copa junto à pista não atravessa a cinta da pedra.
    if (x,y) == (660,507):
        x,y,s = 680,524,.99
    return arvore_base(x,y,s,cor)


# Usar a geometria das placas, piso e vegetação sem chamar o gravador antigo.
with patch.object(scene, 'save', lambda *_: None), patch.object(arvores, 'tree', arvore):
    jardim = runpy.run_path(str(MAPAS / 'treino.py'))
pedra = jardim['pedra']
mix = jardim['mix']
rng = Random(33282)
u, pick = rng.uniform, rng.choice
ferro, esmalte, sombra, luz = 0x21445b, 0x297d89, 0x172437, 0x75c4ba
latão, cobre = 0xefad52, 0xa95633


def normal(v):
    r = hypot(*v)
    return tuple(x / r for x in v)


def cruz(a, b):
    x, y, z = a
    i, j, k = b
    return y*k-z*j, z*i-x*k, x*j-y*i


def lapidar(v, extra=0):
    # Eixos locais: direita, alto na tela e profundidade para o observador.
    x, y, z = v
    r = 116 + 2.8*sin(4*x-7*y+2*z) + 1.8*cos(8*z+5*x) + 1.1*sin(13*z+6*y)
    r += 1.1*sin(9*x+13*y+3*z) + extra
    return (620+r*x, 427+.6*r*(.8*z-.6*y), max(.02,107+r*(.6*z+.8*y)))


def face(x, y, extra):
    a, b = (x-620)/116, (341.4-y)/116
    return lapidar(normal((a, b, sqrt(max(.001, 1-a*a-b*b)))), extra)


def faixa(eixo, meio, largura):
    """Cinta de metal que contorna toda a rocha, presa por rebites."""
    n = normal(eixo)
    a = normal(cruz(n, (0, 0, 1)))
    b = cruz(n, a)

    def ponto(t, desloc, extra):
        l = meio + desloc / 116
        v = tuple(sqrt(1-l*l)*(x*cos(t)+y*sin(t)) + z*l
                  for x, y, z in zip(a, b, n))
        return lapidar(v, extra)

    perfil = [(-largura, -.6, sombra), (-largura, 2.1, ferro),
              (-largura+.9, 3.0, esmalte), (largura-1.2, 3, luz),
              (largura, 2.6, ferro), (largura, -.6, sombra)]
    for i in range(68):
        t, t2 = tau*i/68, tau*(i+1)/68
        for (w1, z1, cor), (w2, z2, _) in zip(perfil, perfil[1:]):
            quad(ponto(t,w1,z1), ponto(t2,w1,z1), ponto(t2,w2,z2),
                 ponto(t,w2,z2), tint(cor, u(.88,1.08)))
        if i % 5 == 2:
            beam(ponto(t,0,2.6), ponto(t,0,4.3), 2, sombra, 8)
            beam(ponto(t,0,4.3), ponto(t,0,5.5), 1.62, latão, 6, 1.16)
        if rng.random() < .47:
            w = u(-largura*.8,largura*.6)
            tri(ponto(t,w,3.1), ponto(t+.04,w+.4,3.16),
                ponto(t+.025,w+1.5,3.1), pick([cobre,ferro,0xc0774e]))


def tinta(linha, raio, cor, dist):
    """Molde do pincel sobre a superfície curva. Os extremos afinam."""
    for (x,y), (X,Y) in zip(linha, linha[1:]):
        dx, dy = X-x, Y-y
        r = hypot(dx,dy)
        n = max(2,ceil(r / 3.1))
        pares = []
        for i in range(n+1):
            t = i / n
            w = raio * (1.08-.19*t if i<n else .78) / r
            pares.append([face(x+dx*t+s*dy*w, y+dy*t-s*dx*w, dist)
                          for s in [-1,1]])
        for (a,b),(c,d) in zip(pares, pares[1:]):
            quad(a,b,d,c,cor)


def inscricao():
    # A inscrição vermelha 超重量 acompanha a inclinação das cintas.
    caracteres = [
        [[(0,3),(5,3)],[(3,0),(3,6)],[(0,6),(5.2,6)],
         [(1.5,7.5),(.7,12.7)],[(3,6),(3,11)],[(3,8.8),(5.4,8.8)],
         [(1,10),(4,12),(11.4,12)],[(5.8,1),(11,1),(10.5,5.2),(9,5)],
         [(8,1),(7.6,3.7),(5.8,5.7)],[(6.3,10.4),(6.3,6.5),(10.7,6.5),
          (10.7,9.9),(6.3,9.9)]],
        [[(10,.2),(1.2,1.4)],[(0,3),(11.5,3)],[(5.8,.7),(5.8,12)],
         [(1.4,8.9),(1.4,4.7),(10,4.7),(10,8.5),(1.4,8.5)],
         [(1.4,6.6),(10,6.6)],[(1,10.3),(10.6,10.3)],[(0,12.2),(11.6,12.2)]],
        [[(2,3.8),(2,.1),(9.9,.1),(9.9,3.4),(2,3.4)],[(2,1.8),(9.9,1.8)],
         [(0,4.8),(11.9,4.8)],[(1.7,9.5),(1.7,6.2),(10,6.2),(10,9.2),(1.7,9.2)],
         [(1.7,7.7),(10,7.7)],[(5.8,6.2),(5.8,12.1)],[(1,10.7),(10.9,10.7)],
         [(0,12.2),(11.9,12.2)]]]
    for j, letra in enumerate(caracteres):
        for p in letra:
            q = []
            for x,y in p:
                a = 13.5*j+x
                q.append((543+2.21*a-.83*y, 294+1.04*a+3.23*y-.01*a*a))
            tinta([(x+.44,y+.9) for x,y in q], 1.98, 0x9a301e, .96)
            tinta(q, 1.58, 0xee291e, 1.42)


def peso():
    # A malha do granito é irregular, com planos secundários de quartzito.
    shadow(603,423,.03,128,54,.57)
    shadow(611,432,.1,84,40,.61)
    anterior = None
    for j in range(28):
        anel = []
        for i in range(52):
            r = 0 if j in (0,27) else .23
            t = (i + .36*(j%2) + u(-r,r))*tau/52
            p = (j + u(-r,r))*pi/27
            v = (cos(t)*sin(p),sin(t)*sin(p),cos(p))
            anel.append(lapidar(v))
        if anterior:
            for i,(a,b) in enumerate(zip(anterior,anel)):
                x,y,z = a
                tom = .49+.25*sin(x*.063+z*.15)+.14*cos(y*.18-z*.097)+u(-.13,.13)
                cor = mix(0x746674,0xc1a78b,tom)
                tri(anterior[i-1],a,b,cor)
                tri(b,anel[i-1],anterior[i-1],tint(cor,u(.88,1.10)))
        anterior = anel

    # Fissuras lascadas e pequenas manchas de mica no lado exposto.
    for pts in [[(533,274),(537,281),(534,291),(529,295),(531,300)],
                [(596,235),(598,254),(586,260),(588,272),(576,287)],
                [(588,272),(593,276),(592,281)],
                [(610,280),(617,285),(632,283),(636,292),(649,298)],
                [(517,324),(525,336),(524,342),(531,350),(523,352),(518,364)],
                [(525,336),(529,333),(532,337)],
                [(561,382),(567,393),(563,401),(549,410)],
                [(567,393),(580,391),(589,381),(593,382)]]:
        tinta([(x+1.2,y-.85) for x,y in pts], 1.12, 0xd8be96, .98)
        tinta(pts,1.12,0x503e44,1.54)
    for _ in range(278):
        x, y = u(510,650), u(229,448)
        if hypot(x-620,y-341) > 106:
            continue
        w, h = u(.6,4),u(.8,3.4)
        tri(face(x,y,.91),face(x+w,y-h,.9),face(x+.04,y-h-.64,1),
            pick([0x9d8477,0xbea587,0x7b6755,0x897369,0xdbc594]))
    faixa((.32,.94,.21),.81,4.7)
    faixa((.32,.94,.21),-.676,4.4)
    faixa((.77,-.615,-.08),.17,6)
    inscricao()
    for i in range(25):
        a = u(.5,2.35)
        x,y = 602+91*cos(a),422+42*sin(a)
        pedra(x,y,.1,u(1.7,5.7),pick([0xcb9d69,0xc09675,0x916e5f]),u(.43,.75))


def makiwara():
    """Tronco oco com dois braços, casca estriada e aros rebitados."""
    x,y = 104,593
    shadow(x+7,y,.19,58,30,.53)
    shadow(x,y,.15,43,25,.67)

    def p(t,r,z):
        return x+cos(t)*r-.032*z, y+.60*sin(t)*r, z

    cylinder(x-3.4,y,75,23,4,0x472936,24)
    for z in [85,93]:
        beam(p(-.51,24,z),p(pi-.51,24,z),3,ferro)
    for j in range(22):
        a,b = tau*j/22,tau*(j+1)/22
        c = pick([0x944928,0x9c512f,0x994925,0xb86831,0x995029,0x8d4327])
        r = u(29,30.8)
        h = u(102.5,106)
        quad(p(a,r,0),p(a,r+1,h),p(b,r+1,h+.7),p(b,r,0),c)
        quad(p(a,23,75),p(a,23,h),p(b,23,h+.7),p(b,23,75),tint(c,.63))
        quad(p(a,r+1,h),p(a,23,h),p(b,23,h+.7),p(b,r+1,h+.7),0xf4b570)
        quad(p(a,23.1,h),p(a,23.1,h-4.4),p(b,23.1,h-3.8),p(b,23.1,h+.7),0xd99752)
        quad(p(a,r+.92,3),p(a,r+.92,h),p(a+.022,r+.92,h),p(a+.018,r+.92,3),0x693823)
        for _ in range(5):
            t,z = u(a+.04,b-.05),u(12,h-8)
            tri(p(t,r+1.3,z), p(t+u(.03,.085),r+1.2,z-.7), p(t+.01,r+1.2,z-u(6,35)),
                pick([0x642f26,0x763d23,0xcc7b3a]))
    for z in (7,75,93):
        for dz,w,h,c in [(-5,32.35,10,sombra),(-3.8,33,7.6,ferro),
                         (-2.9,33.2,5.9,esmalte),(3.2,33,1.1,luz)]:
            # O aro superior precisa manter o vão interno livre.
            for i in range(28):
                a,b = tau*i/28,tau*(i+1)/28
                quad(p(a,w,z+dz),p(b,w,z+dz),p(b,w,z+dz+h),p(a,w,z+dz+h),c)
                if dz > 0:
                    quad(p(a,w,z+dz+h),p(b,w,z+dz+h),p(b,30,z+dz+h),p(a,30,z+dz+h),c)
        for k in range(10):
            a = tau*k/10
            beam(p(a,33,z),p(a,34.65,z),1.76,latão,6,1.38)
    for t,z,h in [(pi+.39,63,56),(-.95,53,61),(.49,47,62)]:
        beam(p(t,23,z),p(t,35,z),9,sombra,8,9.9)
        beam(p(t,34,z),p(t,h,z),7,0xa85c32,9,6)
        for j in range(6):
            beam(p(t,h-5-j*2.15,z),p(t,h-6.85-j*2.15,z),7.28,
                 0xf5ca85 if j<4 else 0xd4532e,9)
        beam(p(t,h,z),p(t,h+.86,z),5.03,0xf4be6c,9)
        beam(p(t,h+.83,z),p(t,h+1.05,z),2.52,0xc7854c,8)
    for j in range(15):
        a=u(0,tau)
        X,Y,_=p(a,u(35,49),0)
        grass(X,Y,u(.57,1.36),.88)


def leito():
    # Abrir uma concavidade na pedreira. Quaisquer triângulos removidos
    # pertencem ao miolo de rocha. O piso e a parede de trás são mantidos.
    alvo = bytearray()
    for item in struct.iter_unpack('<9fI',scene._faces):
        x,y,z = [sum(item[k:9:3])/3 for k in range(3)]
        if z > .4 and (x-401)**2/85**2 + (y-59)**2/74**2 < 1:
            continue
        alvo.extend(struct.pack('<9fI',*item))
    scene._faces[:] = alvo
    for i in range(2):
        for s in (-1,1):
            for j in range(4):
                x = 401+s*(73+u(2,11)+i*9-j*2.1)
                y = 30+20*j+u(-7,7)
                z = 4+i*25
                r = u(16,25)
                pedra(x,y,z,r,pick([0x79767a,0x767370,0x736763,0x837665]),1.4)
                if i and j%2:
                    pedra(x-3,y,z+r*1.02,r*.86,pick([0x8bb34b,0x66953d]),.47)

    # Âncoras da bacia e dos reflexos horizontais.
    def borda(a, r, z):
        return (401+79*cos(a)*r, 87+39*sin(a)*r,z)

    for j in range(48):
        a,b = tau*j/48,tau*(j+1)/48
        for r1,r2,c in [(0,.57,0x5bd4d4),(.57,.79,0x48beca),
                        (.79,.91,0x279da8),(.91,1,0x216576)]:
            quad(borda(a,r1,16),borda(a,r2,16),borda(b,r2,16),borda(b,r1,16),
                 tint(c,u(.93,1.07)))
        quad(borda(a,1,16),borda(b,1,16),borda(b,.99,.1),borda(a,.99,.1),0x486579)
        if j%2 == 0:
            x,y,_=borda(a,u(.98,1.06),16)
            r = u(10.4,17.4)
            pedra(x,y,4,r,pick([0x7b7172,0x928378,0x807474,0x605d68]),1.21)
            if j%6 == 0:
                pedra(x-2,y+1,11+r*.78,r*.68,0x7a9c45,.35)
    for i in range(91):
        a = u(-.3,pi+.3)
        r = u(.26,.91)
        x,y,_ = borda(a,r,16.19)
        c=pick([0x6fefdc,0xb4fff7,0x86f2ec,0x4adde7])
        w=u(2,11)
        tri((x-w*.5,y,16.42),(x+w*.5,y,16.42),(x+.9,y+u(.47,1.25),16.42),c)


def queda():
    """Lençol d'água com canais e veios de larguras variadas."""
    leito()

    def p(x,z,d=0):
        # O arco e a saliência inferior arredondam a borda da água.
        f=(x-401)/74
        t = (120-z)/103
        y=74+17*t*t-17*f*f + 1.67*cos(x*.235)+.68*cos(x*.71)
        return x+1.78*t*sin(x*.11)+f*3.45*t,y+d,z

    for i in range(49):
        x,X = 327+i*3,330+i*3
        c = mix(0x167db5,0x74e5ed,u(.1,.88)+.2*cos(.28*x))
        for j in range(8):
            z,Z = j*15+10,j*15+25
            cor = mix(c,0xa4f5f3,max(0,.75-j*.27))
            quad(p(x,z),p(X,z),p(X,Z),p(x,Z),cor)
    for _ in range(175):
        x,z = u(327,472),u(22,133)
        w = u(.33,2.05)
        comprimento = u(9,59)
        c = pick([0xaefaff,0x89ebe8,0x97ebee,0x52d2e1,0xe3fffc,0xf0ffff,0x54cacf])
        d = u(.7,1.5)
        ultimo = None
        for j in range(7):
            t=j/6
            a=x+.72*t
            h=max(17,z-comprimento*t)
            r=w*(.12+.94*sin(t*pi))
            par = (p(a-r,h,d),p(a+r,h,d))
            if ultimo:
                quad(*ultimo,*reversed(par),c)
            ultimo = par
    # Três planos de espuma irregular, da sombra da piscina aos respingos.
    for k in range(3):
        for j in range(29):
            x=331+j*5+u(-2.8,2.8)
            y=99-k*2.35-.0047*(x-401)**2+u(-2.5,2.5)
            r=u(4,9)
            z=16+k*4.35+u(-.8,1.9)
            cor=pick([[0x2a9fc7,0x42bfdb],[0x64d2df,0x7bdfe6],[0xd4ffff,0xe2ffff]][k])
            ball(x,y,z,r*1.33,r*.75,r*.86,cor,9,5)
    for j in range(39):
        x=u(328,474)
        y=97-.0047*(x-401)**2+u(1,12)
        z=u(24,42)
        r=u(.5,1.43)
        quad((x-r,y,z),(x,y+.21,z+.78*r),(x+r,y,z),
             (x+.18*r,y,z-1.34*r),pick([0xe7ffff,0x9aefef]))
    for s in [-1,1]:
        for j in range(14):
            x,y=401+s*u(65,82),u(76,120)
            grass(x,y,u(1,2),u(.74,.96),u(15,27))
            if j%3==1:
                flowers(x+1,y+2,1.36,pick([0xffc956,0xfff4b1]),21)


def gerar():
    queda()
    makiwara()
    peso()
    f, s = scene._faces,scene._shadows
    cab = struct.pack('<4s4I',b'DWC2',640,768,len(f)//40,len(s)//24)
    destino=PC/'recursos/mapas/treino.mesh'
    destino.parent.mkdir(parents=True,exist_ok=True)
    destino.write_bytes(cab+f+s)
    print(f'{destino.name} {len(f)//40:,} triângulos, {len(s)//24} sombras')


if __name__ == '__main__':
    gerar()

