"""Clareira da Selva Tropical, TROP02. Gerar com python -B pc/tropical2.py.

Piso em coordenadas do mapa, elevação em z. As quatro passagens, o sanitário
e os canteiros respeitam as ilhas de colisão do mapa 13.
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
from gramado import grass, flowers
from arvores import bush

W, H = 768, 640
rng = Random(130202)
u, pick = rng.uniform, rng.choice


def mix(a, b, k):
    k = min(1., max(0., k))
    return sum(round((a >> i & 255) * (1-k) + (b >> i & 255)*k) << i for i in (0,8,16))


def interp(p, t):
    for (a,b),(c,d) in zip(p, p[1:]):
        if t <= c:
            k = max(0, (t-a)/(c-a))
            return b+(d-b)*k
    return p[-1][1]



# Nuvens de luz entre as copas e marcas de terra batida do mapa.
norte=[(-25,130),(90,112),(169,73),(269,82),(314,67),(345,-32),(416,-32),
       (447,47),(533,80),(668,92),(784,136)]
oeste=[(-10,176),(100,115),(180,63),(260,102),(335,74),(395,32),(483,-5),(666,-67)]
sul=[(-5,759),(178,690),(246,564),(345,530),(487,565),(658,508),(778,602)]
manchas=[(265,196,41,11,-.06),(285,292,69,10,-.51),(245,342,36,10,-.47),
         (440,113,34,13,-.19),(488,108,17,10,.38),(366,395,24,10,.38),
         (80,572,48,10,-.29),(97,603,20,7,-.25),(686,182,38,9,.53),
         (681,364,22,12,.69),(219,539,24,13,0),(310,407,26,9,-.61),
         (135,191,18,8,.18),(722,481,32,9,.62),(10,620,43,10,-.14)]


def sol(x,y):
    d=min(y-interp(norte,x),x-interp(oeste,y),interp(sul,x)-y,
          hypot(.46*(x-540),y-283)-57, hypot(.7*(x-782),y-310)-64)
    k=.49+.12*sin(x*.028+y*.072)+.10*sin(x*.077-y*.041+cos(y*.053))
    return k+.088*cos(x*.18+y*.14)+.14*cos(.009*x+.031*y)-max(0,(23-d)/81)


def terra(x,y):
    return max([0.]+[1.42-((x-a)/w)**2-((y-b-(x-a)*t)/h)**2
                    for a,b,w,h,t in manchas if abs(x-a)<1.3*w])


def cor_chao(x,y):
    k=sol(x,y)
    verde=mix(0x156753,mix(0x5ab355,0xbddd4c,k),k+1)
    return tint(mix(verde,mix(0x965f40,0xe2b667,k),.73*terra(x,y)),u(.979,1.021))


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


tapete(cor_chao,0,lambda x,y: True,-12,790,-12,660,7,5)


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




# Troncos anelados e folhas de coqueiro com nervura central elevada.
def pinada(x,y,z,a,largura,h,comprimento,cor,n=12):
    c,s=cos(a),sin(a)
    def p(t,l,d):
        return (x+comprimento*c*t-l*s, y+.6*(comprimento*s*t+l*c),
                z+h*sin(.92*pi*t)-.31*comprimento*t*t+d)
    for i in range(n):
        t=i/n; q=(i+1)/n
        r=(sin(pi*(t+q)*.5)**.69)*largura
        a0=p(t,0,0);a1=p(q,0,0)
        for lado in (-1,1):
            k=r*lado*u(.83,1.09)
            b=p(min(t+.118,1.03),k,-r*.49)
            d=p(min(q+.094,1.05),k*.81,-r*.54)
            quad(a0,a1,d,b,tint(cor,u(.84,1.02) if lado<0 else u(.96,1.17)))
            if i%3==0:
                tri(a0,b,p(t+.1,k*.94,-r*.39),tint(cor,1.22))
        if i%2==0:
            quad(p(t,-.48,.33),p(q+1/n,-.25,.33),p(q+1/n,.25,.33),p(t,.48,.33),tint(cor,1.26))


def folha(x,y,z,a,w,h,l,cor):
    c,s=cos(a),sin(a)
    def p(t,j,d):
        return x+c*l*t-s*j,y+.60*(s*l*t+c*j),z+h*(t+.26*sin(pi*t))+d
    v=[(0,.04),(.35,.76),(.62,1),(.84,.71),(1.03,.02)]
    for (k,r),(t,b) in zip(v,v[1:]):
        for d in (-1,1):
            quad(p(k,0,0),p(t,0,0),p(t,b*w*d,-b*w*.42),p(k,r*w*d,-r*w*.42),tint(cor,1.09 if d>0 else .86))
    tri(p(.18,0,.34),p(.63,-.7,.56),p(.99,0,.44),tint(cor,1.38))


def palmeira(x,y,r,dx,dy):
    def trunk(t):
        return (x+dx*t*t,y+dy*t,z+t*r*97)
    z=0
    sombra=u(.81,1.06)
    shadow(x,y,.1,22*r,12*r,.38)
    for i in range(11):
        c=tint(pick([0x8e5b39,0xab763e,0xaa6a3c]),sombra)
        t=i/11
        p,q=trunk(t),trunk((i+1)/11)
        beam(p,q,r*(8.45-3.2*t),c,8,r*(7.54-3.4*t))
        beam(p,trunk(t+.014),r*(8.69-3.22*t),tint(c,.69),8)
    for i in range(5):
        a=tau*i/5
        beam((x,y,13*r),(x+cos(a)*14*r,y+sin(a)*8*r,.3),4.6*r,0x6c4831,6,.58)
    x,y,z=trunk(1.)
    fase=u(0,1)
    for i in range(11):
        cor=pick([0x488d38,0x339348,0x66a63e,0x318a51,0x27904c,0x6ba83b])
        pinada(x,y,z,i*2.4+fase,r*u(9,17),r*(16+i*2.1),r*u(56,87),tint(cor,sombra*(.78+i*.035)))
    for i in range(4):
        a=i*1.57
        ball(x+6*r*cos(a),y+4*r*sin(a),z-5*r,6*r,4*r,6.4*r,pick([0x93a02e,0xd9a62e,0xa1b834]),7,4)


def bromelia(x,y,s,flor=None,shade=1.):
    d=u(0,2)
    shadow(x,y,.1,19*s,9*s,.31)
    for i in range(7):
        c=pick([0x399559,0x389438,0x75b53e,0x117554,0x559f33,0x7bba46])
        folha(x,y,.2,i*2.39+d,s*u(4.4,8.6),s*(8+i*3.3),s*u(13,28),tint(c,shade))
    if flor:
        for i in range(5):
            folha(x,y,s*14,i*2.42+d,4.2*s,s*(6+3*i),s*u(5,11),tint(flor,1+i*.045))
        ball(x,y,30*s,2.3*s,1.55*s,4*s,0xffb828,5,3)



# Painéis de aço corten, nervuras, rebites e vegetação nas frestas.
def muro(x,y):
    c=pick([0x925134,0x774433,0x92563a,0x854333,0x7d4b40])
    box(x,y-34,64,63,67,136,c)
    box(x,y,53,56,2,87,tint(c,.78))
    for z in [12,67,95]:
        box(x,y+2,z,59,4,3,tint(c,.71))
    for i in range(4):
        box(x-21+14*i,y+1.35,39,13,2,50,tint(c,u(.82,1.12)))
    for a in [x-30,x+30]:
        box(a,y+3,53,6,10,118,0x563e33)
        box(a,y+6,26,7,8,56,0x66412f)
        for z in [13,50,68,91]:
            ball(a,y+10,z,1.5,1.2,1.5,0xa18258,6,3)
    for i in range(13):
        a=x+u(-30,30); alto=u(26,129)
        c=pick([0x284735,0x305d39,0x74923c,0x538039])
        beam((a,y+6,0),(a,y+6,alto),1.1,c,5,.32)
        for j in range(int(alto/9)):
            folha(a,y+6,8*j,pi*(j%2)+u(-.41,.47),2.74,u(3,9),u(3,8),c)


for i,y in enumerate([80,67,47,31,39,25,23,18,31,41,45,57,69]):
    if i not in (5,6):muro(i*62+2,y)


def cabine():
    # Azulejos esmaltados e louça da cabine aberta.
    shadow(252,128,.21,48,27,.49)
    box(250,126,6,62,44,12,0x455555)
    for i in range(6):
        for j in range(6):
            box(227+9.2*i,108+6.6*j,12.3,8.7,6.15,.92,
                0x98c2a9 if (i+j)%2 else 0x6a9b8d)
    box(250,106,60,58,5,100,0x75998f)
    for x in [221,279]:
        box(x,126,60,4,42,100,0x78958a)
        box(x,146,60,5,4,100,0xd3d0a8)
        for z in (9,96,106):
            box(x,146,z,6,5,4,0x465557)
            ball(x,149,z,1.2,.9,1.2,0xb6955a,7,3)
    box(250,145,101,59,6,13,0x568578)
    box(250,126,110,64,46,5,0x465753)
    box(250,126,113,62,43,1.5,0xd7c89f)
    for x in [219,281]:
        box(x,126,115,2.5,46,5,0x78837b)
    for y in [104,148]:
        box(250,y,115,64,2,5,0xadb19d)
    for i in range(8):
        box(226+7*i,126,114,1,41,.81,0xbeb695)
    box(250,149,103,20,3,14,0xcca05c)
    box(250,151,103,18,2,12.7,0x245760)
    for i in range(2):
        x=245+i*10
        ball(x,152.35,106.05,1.4,.96,1.4,0xffefc2,6,3)
        box(x,152.5,101.65,2.2,1,4.7,0xffefc2)
        if i:box(x,152.5,100.9,4,1,1,0xffefc2)
    # Canos com luvas de cobre e válvula.
    cylinder(235,133,114,5,3,0x4e4d3a)
    pts=[(235,133,116),(235,133,136),(231,132,140),(190,122,140),(186,121,137),(186,121,107)]
    for a,b in zip(pts,pts[1:]):
        beam(a,b,2.6,0xb96b3c,10)
        ball(*b,2.75,1.63,2.77,0xd58845,8,4)
    beam((220,129,140),(202,125,140),4.5,0xc2854a,10)
    for i in [203,219]:
        beam((i,125+.25*(i-203),140),(i+2,125.5+.25*(i-203),140),5,0x76482b,10)
    cylinder(186,121,112,4,7,0x7d6249)
    box(254,112,47,24,7,24,0xbadbd8)
    box(254,112,59,26,8,3,0xfff2da)
    cylinder(254,112,60,2,1.42,0x7a8f89)
    cylinder(254,123,13,8,13,0xd3ebe5,14,6)
    cylinder(254,124,25,7,9,0xf9edd6,14,12)
    cylinder(254,124,34,10.5,.75,0x326f7f,16)
    ring(254,124,35,10.6,2.4,0xfffae3)
    ball(254,116,47,12.5,1.51,12.6,0xfff9df,14,6)


def tambor(x,y):
    shadow(x,y,.18,22,12,.39)
    cylinder(x,y,0,14,37,0xb26039,24)
    for z in [1,12,27,37]:
        cylinder(x,y,z,14.7,2.2,0x545756,24)
        ring(x,y,z+2,14.3,.73,0x919178)
    cylinder(x,y,39,13.5,.55,0xda8a4e,24)
    for a in range(27):
        t=u(0,tau); p=x+14.17*cos(t); q=y+8.5*sin(t)
        z=u(14,26)
        beam((p,q,z),(p,q,z-u(1,12)),u(.6,1.22),pick([0x794433,0xd67b42]),4,.05)
    for i in [-1,1]:
        cylinder(x+6*i,y-2*i,39.5,3,1.4,0x7a6350)
        cylinder(x+6*i,y-2*i,40.9,2,1,0x534d40,6)


cabine()
tambor(220,545)


# Clareira. O chão de grama é contínuo nas quatro rotas, com terra à vista
# e manchas de brilho quebrando a regularidade dos polígonos.
for _ in range(3990):
    x,y=u(0,W),u(0,H)
    k=sol(x,y)
    d=terra(x,y)
    if d<.75:
        for i in range(rng.randint(2,5)):
            grass(x+u(-9,9),y+u(-4,4),u(.64,1.33),min(1.22,max(.51,.8+.34*k)))
    c=tint(cor_chao(x,y),pick([.86,.92,1.09,1.15]))
    r=u(.81,5.32)
    quad((x-r,y,.11),(x,y-.23*r,.11),(x+r,y+.11,.11),(x+.1*r,y+.16*r,.11),c)
    if d>.18 and rng.random()<.34:
        pedra(x,y,.1,u(.92,2.96),pick([0xe3be89,0xb17c50,0xc9936b]),.42)

for i in range(105):
    x,y=u(0,W),u(0,H)
    if terra(x,y)>.18:continue
    cor=pick([0xfffdde,0xffc753,0xffe783,0xffad5d])
    for j in range(rng.randint(3,9)):
        flowers(x+u(-12,12),y+u(-5,5),u(.68,1.25),cor)


# A ilha no meio da clareira divide o tráfego em dois caminhos distintos.
# Coqueiros da borda inferior ficam plantados além da margem da tela.
for x,y,s,dx,dy in [
        (0,124,.93,18,0),(28,148,.93,-26,8),(68,96,.86,-13,4),
        (30,243,.88,-31,0),(19,320,.91,-28,3),(7,377,.81,-35,6),
        (152,72,.87,24,8),(194,69,.7,-4,12),(493,64,.78,18,4),
        (681,79,.81,40,4),(760,302,.76,39,12),
        (438,304,.91,5,1),(533,306,.99,-14,8),(631,294,.77,9,1),
        (327,668,1.14,-13,2),(441,671,1.16,-18,4),
        (641,656,1.12,10,3),(726,690,1.14,9,5)]:
    palmeira(x,y,s,dx,dy)


def iuca(x,y,r):
    shadow(x,y,.1,25*r,13*r,.33)
    cylinder(x,y,0,5.81*r,31*r,0x6e482d,8,3*r)
    a=u(0,6)
    for i in range(49):
        t=i/49; b=a+i*2.4
        c=mix(0x397f3d,0xc7d958,t)
        x1=x+r*(43-27*t)*cos(b)
        y1=y+r*(27-17*t)*sin(b)
        z1=r*(9+67*t)
        p=(x,y,20*r)
        q=(x1,y1,z1)
        dx=-sin(b)*u(2.4,4.9)*r;dy=cos(b)*2.28*r
        def meio(lado):
            return .49*x+.51*x1+dx*lado,.49*y+.51*y1+dy*lado,.51*z1+15*r-abs(lado)*2
        for lado in [-1,1]:
            quad(p,meio(lado),q,meio(0),tint(c,u(.89,1.24)))


for x,y,s in [(26,215,1.24),(481,56,1.09),(717,92,1.23),(476,315,1.08),
              (236,642,1.34),(652,578,1.39),(754,282,.83)]:
    iuca(x,y,s)

# Sub-bosque com folhagens em leque e samambaias.
bordas=[]
for i in range(60):
    x=u(0,W)
    if not 314<x<430:
        bordas.append((x,interp(norte,x)-u(4,29)))
for i in range(47):
    y=u(75,439)
    bordas.append((interp(oeste,y)-u(15,48),y))
for i in range(44):
    x=u(232,780)
    bordas.append((x,interp(sul,x)+u(8,43)))
for i in range(12):
    bordas.append((u(737,803),u(270,346)))
for i in range(43):
    x=u(400,685)
    bordas.append((x,280+u(-34,47)*max(.25,1-((x-512)/180)**2)))
for x,y in bordas:
    if 208<x<292 and y>506 and y<565:continue
    if rng.random()<.45:bush(x,y,u(.79,1.64),u(.63,.91))
    bromelia(x,y+6,u(.69,1.62),None,u(.72,1.03))
    if rng.random()<.26:
        for i in range(6):
            pinada(x-6,y+8,8,i*.89,4,7+i*1.37,u(15,26),pick([0x448739,0x57ae4b,0x85b732]),7)

for x,y in [(67,132),(55,253),(78,317),(137,93),(205,93),(301,87),(462,65),(573,88),
            (708,111),(402,285),(465,322),(536,307),(610,278),(665,291),(733,348),
            (281,564),(403,584),(534,595),(611,561),(728,581)]:
    cor=pick([0xe9315b,0xf64a57,0xff6833,0xf49a1d])
    for i in range(3):
        bromelia(x+u(-12,12),y+u(-7,7),u(.56,1.02),cor,u(.84,1.11))
    for i in range(12):
        flowers(x+u(-19,19),y+u(4,13),u(.84,1.5),pick([cor,0xffe577,0xfffaf0]))


# Hibiscos inclinados para fora, com pétalas dobradas em duas tonalidades.
def hibisco(x,y,z,r,cor):
    beam((x-2,y-1,0),(x,y,z),.88,0x366d48,5,.45)
    for i in range(3):
        folha(x,y,z-11,i*2.4,.87*r,5+2*i,r*1.7,0x659b3d)
    for i in range(5):
        a=.33+tau*i/5
        def p(t,w,l):
            dx=r*(cos(a)*t-sin(a)*w)
            dy=r*(sin(a)*t+cos(a)*w)
            return x+dx,y+.44*dy+.4*l,z-.68*dy+.69*l
        for j in [-1,1]:
            quad((x,y,z),p(.7,.52*j,3),p(.97,.39*j,3.6),p(.98,0,2.2),
                 tint(cor,1+.09*j))
            tri((x,y,z),p(.62,-.29*j,2.2),p(.68,0,2.12),tint(cor,.69))
    beam((x,y,z),(x+2,y+4,z+5),.69,0xffbc39,6,.49)
    ball(x+2,y+4,z+5,1.25,.84,1.1,0xffed95,6,4)


for x,y,z in [(72,277,36),(426,308,31),(532,320,34),(584,305,39),
              (610,274,41),(557,83,40),(297,578,39),(637,606,41)]:
    hibisco(x,y,z,7.1,0xf53164)
    hibisco(x+7,y-1,z-6,4.2,0xff7141)


f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I', b'DWC2', W,H, len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tropical2.mesh').write_bytes(cab+f+s)
print(f'TROP02 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')
