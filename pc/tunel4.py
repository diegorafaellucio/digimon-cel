"""Refeitório da mina, TUNN04. Gerar com python -B pc/tunel4.py.

A soleira da saída 110 e as ilhas de colisão da panela e da mesa seguem
a grade do mapa 27. O espaço à direita da mesa é reservado à conversa.
"""

from math import sin, cos, tau, hypot, pi
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / 'src' / 'maps'))
import scene
from scene import beam, ball, box, cylinder, shadow, tri, quad, tint, ring

W,H = 640,512
rng=Random(270404)
u,pick = rng.uniform,rng.choice


def mix(a, b, k):
    k = min(1., max(0., k))
    return sum(round((a >> i & 255) * (1-k) + (b >> i & 255)*k) << i for i in (0,8,16))


def interp(p, t):
    for (a,b),(c,d) in zip(p, p[1:]):
        if t <= c:
            k = max(0, (t-a)/(c-a))
            return b+(d-b)*k
    return p[-1][1]



def tapete(func, z, incluir, xmin, xmax, ymin, ymax, dx=8, dy=5):
    ant=None
    for y in range(ymin,ymax,dy):
        nova = [(x+u(-.31,.31)*dx,y+u(-.31,.31)*dy,z) for x in range(xmin,xmax,dx)]
        if ant:
            for a,b,c,d in zip(ant,ant[1:],nova[1:],nova):
                if rng.random()<.5: a,b,c,d=b,c,d,a
                for face in ((a,b,c),(a,c,d)):
                    x,y,_=(sum(v)/3 for v in zip(*face))
                    if incluir(x,y): tri(*face,func(x,y))
        ant=nova


def pedra(x,y,z,r,cor,alto=.6):
    n=rng.randint(5,8)
    t=u(0,tau)
    base=[]; meio=[]; topo=[]
    for i in range(n):
        a=t+tau*i/n
        dx=r*cos(a)*u(.84,1.16); dy=.63*r*sin(a)*u(.85,1.14)
        base.append((x+dx,y+dy,z-.19*r))
        meio.append((x+.91*dx,y+.9*dy,z+r*alto*u(.28,.6)))
        topo.append((x+.56*dx-r*.06,y+.6*dy,z+r*alto*u(.75,.95)))
    for i in range(n):
        quad(base[i-1],base[i],meio[i],meio[i-1],tint(cor,u(.66,.89)))
        quad(meio[i-1],meio[i],topo[i],topo[i-1],tint(cor,u(.91,1.12)))
        tri(topo[i-1],topo[i],(x-r*.12,y,z+alto*r),tint(cor,1.12))
    shadow(x,y,z+.09,r*1.45,r*.72,.41)


ferro=0x374053
aco=0x697689
cobre=0xaa522f
amarelo=0xffbd56
preto=0x201f33
ouro=0xe29a45
teal=0x297e7a


def tubo(ps,r,c,n=10):
    for p,q in zip(ps,ps[1:]):
        beam(p,q,r,c,n)
    for p in ps[1:-1]:
        ball(*p,r,r*.60,r,c,n,6)


def cascalho(x,y,r,c):
    for j in range(8):
        dx=u(-r,r);dy=u(-r*.44,r*.44)
        pedra(x+dx,y+dy,.13,u(.74,3.04),tint(c,u(.68,1.27)),u(.31,.71))


def veio(x,y,z,l,c):
    # Minério sob a luz da lanterna. Faces de tamanhos irregulares.
    for i in range(5):
        a=2.4*i
        r=l*u(.16,.37)
        h=l*u(.39,1.22)
        dx=r*cos(a);dy=.61*r*sin(a)
        o=(x+dx*1.3,y+dy,z+h)
        for j in range(5):
            def p(t,q):
                b=1.256637*t
                return x+dx*q+r*cos(b),y+dy*q+.61*r*sin(b),z+h*.63*q
            tom=tint(c,u(.55,1.22))
            quad(p(j,0),p(j+1,0),p(j+1,1),p(j,1),tom)
            tri(p(j,1),p(j+1,1),o,mix(tom,0xffedcd,u(.19,.59)))


def paredao(x,y,z,r,d,h,cor):
    # Cada coluna de basalto tem patamares e veios próprios. O contorno da
    # rocha é irregular mas os anéis compartilham as arestas.
    n=rng.randint(7,11)
    a=u(0,1)
    perfil=[(r*cos(a+tau*j/n)*u(.79,1.14),d*sin(a+tau*j/n)*u(.86,1.1)) for j in range(n)]
    antes=None
    modos=[(-.09,1.06,.69),(.07,1,.65),(.24,.93,.87),(.31,.83,1.14),
           (.5,.98,.92),(.58,.91,1.1),(.68,.81,.98),(.91,.84,.89),
           (.98,.61,1.07)]
    inclinacao=u(-.26,.26)*r
    for t,k,l in modos:
        novo=[(x+dx*k*u(.9,1.09)+inclinacao*t,
               y+dy*k*u(.92,1.08)-d*.11*t,z+h*(t+u(-.042,.04))) for dx,dy in perfil]
        if antes:
            for j in range(n):
                cor1=tint(cor,l*u(.88,1.12))
                tri(antes[j-1],antes[j],novo[j],cor1)
                tri(antes[j-1],novo[j],novo[j-1],tint(cor1,u(.93,1.11)))
        antes=novo
    for j in range(n):
        tri(antes[j-1],antes[j],(x+inclinacao,y,z+h*1.08),tint(cor,u(.88,1.29)))
    shadow(x,y,z+.11,r*1.41,d*1.39,.53)


def lasca(x,y,c,r):
    quad((x-r,y,.11),(x,y-.24*r,.11),
         (x+r,y+.1,.11),(x+.28*r,y+.16*r,.11),c)


def rebite(x,y,z,r=1.4,c=aco):
    cylinder(x,y,z,r,.92,c,6)
    cylinder(x,y,z+.91,.6*r,.2,tint(c,1.21),6)


def lampiao(x,y,z,r):
    cilindros=[(0,.67,.2,ferro,.71),(.2,.7,.11,ouro,.57),(.31,.51,1.03,0xffba39,.54),
               (1.34,.68,.24,cobre,.38),(1.58,.38,.14,ouro,.39)]
    for t,w,h,c,b in cilindros:
        cylinder(x,y,z+r*t,r*w,r*h,c,10,r*b)
    for j in range(4):
        a=j*pi/2+.6
        beam((x+.54*r*cos(a),y+.33*r*sin(a),z+.22*r),
             (x+.54*r*cos(a),y+.33*r*sin(a),z+1.4*r),r*.062,ferro,5)
    ball(x,y+.24*r,z+.74*r,.33*r,.18*r,.42*r,0xffef9f,9,5)
    tubo([(x+dx*r,y,z+dz*r) for dx,dz in [(-.4,1.62),(-.44,1.98),(-.17,2.24),
         (.17,2.24),(.44,1.98),(.4,1.62)]],r*.049,ferro,6)



def chao(x,y):
    k=.59+.12*sin(.051*x-.065*y)+.08*cos(.088*x+.049*y)+.036*sin(.17*x-.22*y)
    k+=.36*max(0,1-hypot((x-219)/101,(y-335)/57))
    k-=max(0,(173-y)/71,(y-361)/114,(160-x)/128,(x-391)/163)
    return tint(mix(0x534042,0xeeb375,k),u(.96,1.04))


def piso():
    tapete(chao,0,lambda x,y: True,-15,666,-15,535,7,5)
    for i in range(2460):
        x,y=u(22,589),u(107,487)
        if i%23:
            lasca(x,y,tint(chao(x,y),pick([.81,.93,1.09,1.18])),u(.85,5.11))
        else:
            cascalho(x,y,11,tint(chao(x,y),.96))
    # Passarela de saída e seção ao fundo da galeria.
    for j in range(13):
        tabua(344+(j-4)*3.44,170-(j-4)*6.15,62,6,.36,.239)
    for x,y,w,n,a in [(186,216,52,11,.36),(232,222,59,3,.32),
                      (277,248,49,5,.27),(323,257,73,3,.35),
                      (328,202,47,5,.35),(356,279,81,3,.36),
                      (312,355,73,2,.27),(158,268,71,4,.32)]:
        for j in range(n):
            k=11*j
            tabua(x-k*sin(a),y+.6*k*cos(a),w*u(.89,1.09),6.45,u(.4,1.2),a+u(-.04,.04))
    for x,y,h in [(214,239,53),(236,243,53),(263,282,69),(298,220,59),
                  (289,219,59),(376,292,64),(363,295,54)]:
        tabua(x,y,h,6.2,1.5,1.91)


def tabua(x,y,w,d,z,a):
    c=pick([0xb77239,0xbe8747,0xc28650,0xa86337,0xcd884c])
    box(x,y,z-.56,w,d,1.12,c,a)
    def p(k,l):
        return (x+k*cos(a)-l*sin(a), y+.6*(k*sin(a)+l*cos(a)),z+.08)
    for j in range(7):
        v=u(-.32,.32)*w;b=u(-.68,.68)*d
        tri(p(v,b),p(v+u(2,7),b+.44),p(v-u(3,8),b-.2),tint(c,pick([.82,1.19])))
    for k in [-1,1]:
        cylinder(*p(k*(w*.5-3),.12),.68,.28,0x544344,6)


def paredes():
    # Faces ao fundo e maciços laterais. A crista frontal é mais baixa nas
    # zonas projetadas sobre o jogador.
    for y in [57,112,164,211,257,295,337]:
        for x in range(510,690,37):
            if y>=295:
                x+=47
            paredao(x+u(-9,9),y,0,u(37,63),u(27,45),u(94,225),
                    pick([0x765040,0x5c4140,0x775241,0x664842]))
    for x in range(-12,662,29):
        y=interp([(-25,395),(107,420),(210,477),(332,466),(439,411),(635,341)],x)
        for j in range(4):
            z=y+j*38
            if x<495:
                z=max(z,493-abs(x-258)*.24)
            r=u(24,39)
            paredao(x+u(-13,13),z+13,0,r,.58*r,
                    u(19,34)+j*21,pick([0x573c38,0x604143,0x433741]))
    for x,y in [(462,293),(481,274),(467,258),(502,313),(491,349),
                (80,396),(154,430),(331,449),(433,412),(544,383)]:
        for j in range(13):
            r=u(2,17)
            pedra(x+u(-15,15),y+u(-6,6),0,r,pick([0x775644,0x9b6840,0x84574c]),u(.55,1.57))
    for x,y,r in [(479,293,14),(467,265,10),(536,361,21),(143,426,13)]:
        veio(x,y,3,r,pick([0x379995,0x168d84,0xd77a42]))



def chapa(x,y,z,w,d,h):
    box(x,y,z,w,d,h,ferro)
    box(x,y+d*.5,z,w-4,1.5,h-4,tint(aco,u(.69,.92)))
    for t in [-1,1]:
        for v in [-1,1]:
            a=x+t*(w*.5-5);b=z+v*(h*.5-6)
            beam((a,y+d*.5,b),(a,y+d*.5+1.75,b),1.19,ferro,6)


def registro(x,y,z):
    beam((x,y-13,z),(x,y,z),3.41,cobre)
    def p(i,r):
        a=tau*i/16
        return x+r*cos(a),y,z+r*sin(a)
    for i in range(16):
        beam(p(i,12),p(i+1,12),1.71,0xda5730,6)
        if not i%4:
            beam((x,y,z),p(i,12),1.26,ouro,6)
    beam((x,y,z),(x,y+2,z),4.1,ouro,6)
    beam((x,y+2,z),(x,y+3,z),2.21,ferro,6)


def forro():
    # Volume atrás da porta inteiramente escuro para destacar as travessas.
    box(359,84,105,219,14,235,0x1a1a2b)
    for j in range(9):
        x=339+j*6
        beam((x,91,0),(x,91,211),1.71,0x2b2535)
    for x in [36,105,174,243,443]:
        y=106 if x<201 else 148
        for k in range(3):
            chapa(x,y,44+93*k,68,46,92)
    for x,y in [(216,166),(266,168),(426,164)]:
        cylinder(x,y,0,22,221,ferro,14)
        for z in [3,48,119,185]:
            cylinder(x,y,z,24,7,aco,14)
            ring(x,y,z+5,24,.79,0xc3a479)
        cylinder(x+9,y+11,11,5,202,0x845044,10)
    tubo([(201,177,204),(201,177,44),(211,177,27),
          (244,177,27),(255,177,39),(255,177,212)],8.11,0x617081)
    for x in (201,255):
        for z in [52,174]:
            cylinder(x,177,z,9,6,cobre,10)
    registro(211,191,51)
    # Travessas do portão. A faixa acima do corredor fica acima da cabeça.
    for x,y in [(286,183),(402,185)]:
        box(x,y,119,17,15,238,ferro)
        box(x,y+7,118,11,3,216,0x8a5436)
        for z in (5,115,161,214):
            box(x,y,z,22,19,9,0x566276)
            beam((x,y+9,z),(x,y+11,z),2.51,ouro,6)
        for j in range(3):
            cylinder(x-4,y+10,55+j*10,2.19,5,0xfeb34e,6)
        lampiao(x,y+15,84,10)
    box(344,180,174,105,15,81,ferro)
    for j in range(7):
        box(344,189,146+j*9,102,3,7,0x536170)
    box(344,184,133,124,17,12,0x262938)
    for k in range(10):
        x=282+k*12
        quad((x,193,128),(x+6,193,128),(x+11,193,138),(x+5,193,138),ouro)
    for j in range(5):
        beam((158,127,89+j*15),(183,127,89+j*15),1.54,0xd39f67)
    for x in (158,183):
        cylinder(x,127,74,2,118,0xadbcb8)
    # Tubulação externa à direita, fora da conversa.
    tubo([(586,457,0),(588,447,122),(600,425,146),(653,399,146)],12,ferro)
    tubo([(604,366,0),(601,366,235),(554,315,233),(541,279,208),(592,218,202),
          (677,210,202)],16,0x333443)
    for z in range(19,123,21):
        cylinder(588,450,z,13,5,0x586376)
    for x,y,h,r in [(4,362,206,43),(69,346,150,17),(12,197,252,31)]:
        cylinder(x,y,0,r,h,ferro,14)
        for z in range(10,h,43):
            cylinder(x,y,z,r+3,6,aco,14)
            ring(x,y,z+6,r+3,.81,ouro)
    tubo([(35,262,208),(35,262,127),(55,262,111),(61,262,92),(61,262,0)],
         10,0x685546)
    tubo([(33,221,240),(168,221,240),(191,204,240),(191,117,240)],14,ferro)


def oficina():
    # Pregos, suportes, martelo de bancada e capacete do turno da noite.
    x,y=428,235
    shadow(x,y,.15,44,27,.65)
    box(x,y,21,58,35,42,ferro,-.25)
    box(x,y,43,64,44,5,aco,-.25)
    for i in range(3):
        box(411,259,10+i*10,23,3,7,0x865338,-.25)
        box(412,261,11+i*10,11,1.5,2,ouro,-.25)
    for k in range(19):
        rebite(u(420,442),u(232,243),45.76,1.11)
    beam((430,242,47),(444,231,47),1.71,0xbf8044)
    beam((439,228,48),(450,233,48),3.12,ferro,6)
    lampiao(415,225,46,10.4)
    cylinder(436,217,46,10.45,1.31,ouro)
    ball(436,217,47,9,5.52,7,amarelo)
    beam((436,221,51),(436,222,51),2.34,0xfff4cb)
    for i in range(8):
        y=117-(i//2)*14;x=43+44*(i%2)
        box(x,y,20,42,14,39,0x975335)
        for t in range(4):
            box(x,y+6,8+8*t,40,6,7,tint(0xb77e43,u(.87,1.1)))
        beam((x-16,y+10,5),(x+16,y+10,37),2.5,0xc88d59)



def beliche():
    # Colchões de palha trançada, tiras e postes de metal nos pés da cama.
    a=.39
    def p(i,j,z):
        return 112+i*cos(a)-j*sin(a),196+.6*(i*sin(a)+j*cos(a)),z
    for i in [-37,37]:
        for j in [-76,76]:
            cylinder(*p(i,j,.1),3,119,ferro,8)
            cylinder(*p(i,j,119),3.54,3,ouro,8)
            for z in range(12,100,25):
                cylinder(*p(i,j,z),3.5,4,aco,8)
        for z in (23,86):
            beam(p(i,-76,z),p(i,76,z),3.69,ferro,8)
    for j in [-76,76]:
        for z in (18,24,40,82,95):
            beam(p(-37,j,z),p(37,j,z),2.67,0x71412b,8)
    for z in [27,89]:
        box(*p(0,0,z),74,89,7,0xb8873c,a)
        box(*p(0,0,z+7),71,89,9,0xf7d388,a)
        for j in range(-74,75,6):
            box(*p(0,j,z+10.9),71,3.28,1.31,
                pick([0xf5cc77,0xebc057,0xffde83,0xffe59c]),a)
        for k in range(580):
            x,y=u(-36,36),u(-73,73)
            x1=x+u(-5,5);y1=y+u(-5,5)
            cor=pick([0xc08d37,0xffdd76,0xffecaa,0xdca04c])
            tri(p(x,y,z+11.69),p(x+.72,y+.61,z+11.71),p(x1,y1,z+u(12.15,14.36)),cor)
            if k%3==0:
                x=pick([-35,35])
                q=y+u(-3,3)
                tri(p(x,y,z+7),p(x,y+2,z+7),p(x*1.17,q,z+u(1,10)),cor)
        for x in (-23,23):
            box(*p(x,0,z+12.29),3.5,89,1.4,0xa56931,a)
        box(*p(0,-55,z+15),49,16,7,0xf7e8b4,a)
    for k in range(5):
        beam(p(19,79,15+k*14),p(37,79,15+k*14),1.49,aco)
    cylinder(*p(19,79,0),1.84,98,ferro,8)


def panela():
    x,y=208,338
    shadow(x,y,.12,47,27,.59)
    cylinder(x,y,.12,30,2,0x41323b,12)
    for j in range(11):
        a=tau*j/11
        def p(r,z):
            return x+r*cos(a),y+.6*r*sin(a),z
        beam(p(3,6),p(40,4),5.16,0x6c3828,9,5.76)
        beam(p(40,4),p(40.9,4),4.35,0xd39555,9)
        beam(p(41,4),p(41.3,4),2.81,0xa86b3a,8)
        beam(p(12,7),p(18,19),6.7,0xfc6d18,7,.32)
        beam(p(15,7),p(17,14),3.77,0xffdf47,6,.42)
        for b in [a-.16,a+.12]:
            tx=x+28*cos(b);ty=y+16*sin(b)
            beam((tx,ty,6),(tx+3*cos(b),ty,11+4*sin(3*b)),3.49,0xff6530,6,.31)
            beam((tx,ty+.92,6),(tx,ty+.61,10),2.3,0xffc741,6,.41)
    for z,r,h,b,c in [(12,19,6,28,preto),(18,28,13,32,ferro),
                      (31,32,12,33,0x3f4654),(43,33,2.5,34,ferro)]:
        cylinder(x,y,z,r,h,c,24,b)
    ring(x,y,46,33,2.15,aco,28)
    ring(x,y,22,29.81,1.25,cobre,24)
    cylinder(x,y,46,29.2,.48,0xc9611d,32)
    ring(x,y,46.54,28.51,.59,0xf59232,24)
    for lado in (-1,1):
        for z in [29,35]:
            beam((x+30*lado,y,z),(x+39*lado,y,z),1.64,ferro)
        cylinder(x+39*lado,y,29,1.64,6,ouro,7)
    for j in range(39):
        a=u(0,tau);r=u(1,25)
        px=x+r*cos(a);py=y+.6*r*sin(a)
        if j%3==0:
            ring(px,py,46.75,u(1.1,2.34),.32,0xffcd70,8)
        else:
            box(px,py,46.91,u(2.58,6.36),u(1.9,3.86),u(.55,2.16),
                pick([0xf5b556,0xe97d2d,0x97a442,0xfad078]),a)
    beam((x+10,y-2,46),(x+21,y-22,67),1.33,0xdeaa68)
    ball(x+10,y-2,47,5.26,3.72,2.39,aco,10,5)


def mesa():
    a=-.52
    def p(i,j,z):
        return 300+i*cos(a)-j*sin(a),316+.6*(i*sin(a)+j*cos(a)),z
    shadow(300,318,.1,51,30,.45)
    for k in range(7):
        box(*p(0,k*15-45,.52),73,8.79,.76,0x69676b if k%2 else 0x545964,a)
    for i in [-18,18]:
        for j in [-21,21]:
            cylinder(*p(i,j,1),3.46,21,ferro,8)
            cylinder(*p(i,j,4),4.43,2,cobre,8)
    box(*p(0,0,22),47,37,5,ferro,a)
    box(*p(0,0,25),46,36,1.46,0x957354,a)
    for i in (-20,20):
        for j in (-27,27):
            rebite(*p(i,j,26))
    # Croqui do túnel sobre a mesa e bússola de latão.
    box(*p(-3,3,26.2),29,24,.64,0xffe8b5,a)
    xy=[(-13,0),(-6,-4),(-9,-8),(4,-11),(6,-4),(2,0),(4,12),(-6,14)]
    for i in range(7):
        beam(p(*xy[i],26.72),p(*xy[i+1],26.72),.57,0x77462f,5)
    for j in (-17,23):
        beam(p(-18,j,27.3),p(12,j,27.3),1.29,0xedce8f,7)
    cylinder(*p(-10,10,26.83),4.28,1.46,ouro)
    cylinder(*p(-10,10,28.29),3.33,.2,0x395177)
    tri(p(-10,12,28.6),p(-10,7,28.6),p(-8,10,28.6),0xff6c44)
    lampiao(*p(11,-18,26),6.7)
    cylinder(*p(11,16,26),4,7.7,0xd9d3bd,10)
    cylinder(*p(11,16,33.71),3,.21,0x775043,10)


piso()
paredes()
forro()
oficina()
beliche()
panela()
mesa()

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I', b'DWC2', W,H, len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tunel4.mesh').write_bytes(cab+f+s)
print(f'TUNN04 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')

