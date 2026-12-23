"""Margem do canteiro de Vegiemon, TROP03. Gerar com python -B pc/tropical3.py.

A projeção, as quatro passagens e os limites de vegetação seguem o mapa 14.
O canteiro é permanente. A cena do jogo sobrepõe o broto com o aspecto
adequado ao progresso da missão, usando o pivô (149, 324).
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

W, H = 640, 768
rng = Random(140303)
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


# Linhas de costa e clareiras lidas na grade da ilha e na arte de TROP03.
margem=[(-30,444),(5,461),(18,493),(33,493),(50,478),(80,440),
        (117,418),(136,429),(160,426),(183,438),(213,479),(244,503),
        (283,539),(297,571),(320,583),(351,590),(389,583),(407,573),
        (421,523),(429,481),(449,463),(484,448),(525,433),(560,424),
        (618,410),(677,414),(732,401),(787,389)]
norte=[(-20,130),(88,110),(106,88),(166,65),(211,42),(220,-15),(640,-150)]
oeste=[(0,210),(100,80),(120,-28),(183,-41),(213,71),(246,202),(265,112),
       (286,101),(330,79),(361,85),(396,152),(417,201),(458,131),(481,71),
       (499,-31),(661,-38),(696,99),(780,187)]
sul=[(-33,702),(90,678),(173,635),(215,621),(270,601),(328,591),(429,524)]
manchas=[(148,137,26,8,-.09),(297,146,15,8,.12),(269,182,10,14,.53),
         (149,324,27,12,.025),(177,323,13,6,-.09),(347,322,11,7,.31),
         (375,340,17,12,.43),(324,296,28,4,.08),(257,476,16,6,-.28),
         (180,499,22,15,-.52),(347,517,23,14,.36),(511,396,9,8,.22),
         (562,357,35,34,0),(541,366,24,17,-.19),(446,229,11,5,.05)]


def costa(y):
    return interp(margem,y)+1.7*sin(y*.26)+1.1*sin(y*.46)


def sol(x,y):
    d=min(y-interp(norte,x),x-interp(oeste,y),interp(sul,x)-y)
    k=.52+.16*sin(x*.028+y*.072)+.12*sin(x*.077-y*.041+cos(y*.053))
    return k+.08*cos(x*.18+y*.14)+.12*cos(.009*x+.031*y)-max(0,(18-d)/83)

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



# O fundo do rio fica 30 unidades abaixo da clareira. Os reflexos seguem
# o contorno da barranca e ficam mais escuros sob a ponte e junto às raízes.
Z=-30


def agua(x,y):
    d=x-costa(y)
    t=.44+.23*sin(.025*x+.011*y)+.13*sin(.09*x+.053*y)
    t+=.07*sin(.065*x+.28*y)+.07*cos(.28*y-.19*x)
    t-=max(0,1-abs(y-335)/61)*.26
    claro=mix(0x10636f,0x38baab,t)
    return mix(0x10434e,claro,(d-6)/81+.09*cos(.1*y))


def onda(x,y,z,w,d,c):
    quad((x-w,y,z),(x-w*.14,y-d,z),(x+w,y+.03,z),(x+w*.39,y+d*.76,z),c)


def vitoria(x,y,r,flor=False):
    a0=u(0,tau)
    k=pick([0x3c9355,0x63b75f,0xa0c651,0x76be41])
    shadow(x,y,Z+.08,r*1.26,r*.69,.61)
    for j in range(9):
        a=a0+j*.64
        def p(t):
            return x+r*cos(t),y+.56*r*sin(t),Z+.53
        tri((x,y,Z+.31),p(a),p(a+.64),tint(k,u(.92,1.10)))
        tri((x,y,Z+.4),p(a),p(a+.04),tint(k,1.18))
    if flor:
        for j in range(12):
            cor=mix(0xf264a6,0xfff6f2,j/12)
            folha(x,y,Z+.76,j*2.4,r*.18,r*(.2+.044*j),r*(.72-.037*j),cor)
        ball(x,y,Z+.54*r,r*.18,r*.11,r*.16,0xffc944,7,4)


def rio():
    tapete(agua,Z,lambda x,y: True,315,685,-54,796,11,5)
    for i in range(1350):
        y=u(-30,768);x=u(costa(y),655)
        c=mix(agua(x,y),0xb3f7df,pick([.05,.09,.16,.23,.39]))
        onda(x,y,Z+.06,u(1,11),u(.16,.56),c)
        if rng.random()<.09:
            onda(x+3,y+.6,Z+.1,u(1,4),.35,0xaff8e7)
    for x,y in [(535,39),(499,139),(505,176),(577,227),(603,269),
                (565,437),(504,490),(460,583),(506,643),(449,719)]:
        pedra(x,y,Z,14,0x6b7771,.71)
        pedra(x+11,y+1,Z,7,0x82735b,.58)
        for r in [15,21,24]:
            for j in range(16):
                a=j*.38
                if rng.random()<.61:
                    quad((x+r*cos(a),y+.46*r*sin(a),Z+.17),
                         (x+r*cos(a+.37),y+.46*r*sin(a+.37),Z+.17),
                         (x+(r+.4)*cos(a+.37),y+.46*(r+.6)*sin(a+.37),Z+.17),
                         (x+(r+.4)*cos(a),y+.46*(r+.6)*sin(a),Z+.17),0x7fd8bc)
    for x,y in [(533,9),(486,102),(478,162),(521,180),(581,245),
                (559,441),(486,504),(460,597),(496,656),(439,722)]:
        vitoria(x,y,9.5,True)
        for i in range(12):
            a=2.4*i;r=u(12,33)
            vitoria(x+r*cos(a),y+.55*r*sin(a),u(2.9,7.9),i==5)


def planicie():
    # O último vértice de cada linha é comum ao piso e à falésia.
    anterior=None
    borda=[]
    for y in range(-15,H+17,5):
        x=costa(y)
        linha=[(-13+(j+u(-.26,.26))*(x+13)/70,y+u(-1.1,1.1),0) for j in range(70)]
        linha.append((x,y,0))
        if anterior:
            for a,b,c,d in zip(anterior,anterior[1:],linha[1:],linha):
                if rng.random()<.5:
                    a,b,c,d=b,c,d,a
                for face in ((a,b,c),(a,c,d)):
                    px,py,_=(sum(v)/3 for v in zip(*face))
                    tri(*face,cor_chao(px,py))
        anterior=linha
        borda.append([(x,y,0),(x+2,y,-1.3),(x+u(2,5),y,u(-6,-3)),
                      (x+u(3,7),y,u(-15,-10)),(x+7,y,-24),(x+11,y,-33)])
    for p,q in zip(borda,borda[1:]):
        for i,c in enumerate([0x8cb537,0x567638,0x955b39,0x79503d,0x55463e]):
            quad(p[i],q[i],q[i+1],p[i+1],tint(c,u(.85,1.12)))
        x,y,_=p[0]
        if 285<y<410:
            continue
        if rng.random()<.67:
            pedra(x+6,y,Z,u(7,18),pick([0x8d6951,0x966846,0x7f5941]),u(.93,1.58))
        if rng.random()<.64:
            pedra(x+1,y,-8,u(4,10),pick([0x82992d,0x728532,0x726742]),.76)
        if rng.random()<.29:
            a=(x-6,y,-.3)
            for i in range(4):
                b=(x+3+i*2.62,y+u(-4,4)+i,-i*6-4)
                beam(a,b,2.5-i*.53,0x8a5533,6,1.9-i*.51)
                a=b
        for i in range(3):
            grass(x-u(.5,8),y+u(-2,2),u(1.25,1.99),u(.88,1.1))


def canteiro():
    # Ninho rebaixado de terra, com o centro livre para o broto dinâmico.
    for j in range(44):
        a=j*2.4
        x=149+u(19,27)*cos(a);y=324+u(8,13)*sin(a)
        if j%3==0:
            pedra(x,y,.1,u(1.41,3.68),pick([0xb7a27d,0xb47c38,0xd99352]),.53)
        else:
            onda(x,y,.19,u(1.5,5.8),u(.41,1.04),pick([0x97603b,0xe7b858,0x966236]))
    for dx,dy in [(-35,-1),(-24,13),(27,-9)]:
        for i in range(7):
            flowers(149+dx+u(-6,5),324+dy+u(-2,2),u(.8,1.18),
                    pick([0xffe39a,0xfffbc9,0xa3e4fb]))


def prado():
    for i in range(3240):
        y=u(0,H);x=u(0,costa(y)-5)
        if x>535 and 293<y<418:
            continue
        k=sol(x,y)
        d=terra(x,y)
        if d<.71:
            for j in range(rng.randint(2,5)):
                grass(x+u(-6,6),y+u(-4,4),u(.62,1.34),min(1.23,max(.48,.79+.35*k)))
        c=tint(cor_chao(x,y),pick([.84,.92,1.09,1.15]))
        r=u(.88,5.14)
        onda(x,y,.11,r,r*.21,c)
        if d>.18 and rng.random()<.38:
            pedra(x,y,.1,u(.91,2.91),pick([0xe3be89,0xb17c50,0xc9936b]),.43)
    for i in range(91):
        y=u(7,688);x=u(0,costa(y)-15)
        if terra(x,y)>.2 or (.55*(x-149))**2+(y-324)**2<640:
            continue
        for j in range(rng.randint(3,10)):
            flowers(x+u(-13,13),y+u(-6,6),u(.54,1.08),
                    pick([0xfff799,0xfce75e,0xffdf9e,0xfffef8]))
    canteiro()



def ponte():
    # Tábuas na mesma cota do gramado. Os pilares ficam fora da passagem.
    for y in [304,353,400]:
        box(604,y,-6,109,8,8,0x573729)
    for i in range(9):
        x=557+11*i
        z=u(.26,.64)
        c=pick([0x945939,0xac6c3c,0xb9814c,0x9d6340,0xc18851])
        box(x,353,z-1.91,10.84,u(105,110),3.82,c)
        box(x-4.8,353,z,.58,103,.2,tint(c,1.18))
        for j in range(15):
            y=u(309,396)
            d=u(2,15)
            cx=x+u(-4.6,4.6)
            tri((cx,y-d,z+.04),(cx+u(.18,.8),y,z+.04),(cx+.21,y+d,z+.04),tint(c,pick([.7,1.21])))
        for y in [305,352,401]:
            cylinder(x,y,z,.83,.39,0x503c35,7)
    for y in [296,411]:
        for x in [559,601,643]:
            h=17 if y<350 else 9
            cylinder(x,y,-31,4.5,h+31,0x7a472d,9,4)
            cylinder(x,y,h,4.02,.47,0xcd985e,9)
            for i in range(3):
                ring(x,y,h-3-i*1.24,4.18,.77,0xd39849,10)
            if x==643 or y>400:
                continue
            for i in range(10):
                def corda(j):
                    return x+4.2*j,y,h-4-.23*(10-j)*j
                beam(corda(i),corda(i+1),1.16,0xe8b465,6)


def instalacao():
    # Bomba antiga em diagonal. O cilindro desemboca junto à curva do rio.
    a=-.57
    def p(x,y,z):
        return 361+x*cos(a)-y*sin(a),596+.6*(x*sin(a)+y*cos(a)),z

    def painel(x,y,z,w,d,h,c):
        box(*p(x,y,z),w,d*.6,h,c,a)

    def tubo(x1,x2,r,c):
        beam(p(x1,-24,10),p(x2,-24,10),r,c,14)

    tubo(-149,111,9.44,0x5c635c)
    for j in range(-144,109,24):
        tubo(j,j+3,10.23,0x8f5537)
        tubo(j,j+.9,10.54,0xe99f5c)
        for k in range(13):
            t=u(.14,3)
            y=-24+9.32*cos(t);z=10+9.32*sin(t)
            painel(u(j+3,j+21),y,z,u(1.8,5),1,1,pick([0x975337,0x725547,0x747457]))
    for j in [-81,54,100]:
        tubo(j-3,j+3,13.1,0x42505a)
        tubo(j-1,j+1,13.54,0xbf7841)
        for k in range(5):
            t=k*.72
            y=-24+10.85*cos(t);z=10+10.85*sin(t)
            beam(p(j+3,y,z),p(j+4.6,y,z),1.52,0xe3bd82,6)
    beam(p(111,-24,10),p(111,-24,-18),9.44,0x655343,12)
    ball(*p(111,-24,10),9.6,5.86,9.58,0x695849,12,7)
    for x in [-43,43]:
        for y in [-19,19]:
            cylinder(*p(x,y,-11),5.3,27,0x504334,8)
    painel(0,0,9,98,46,15,0x415059)
    painel(0,0,17,95,46,2,0x9e5035)
    painel(0,0,19,91,43,3,0xaf8a57)
    painel(0,0,20.5,86,37,.8,0x60948d)
    for i in range(133):
        x=u(-43,43); y=u(-18,18)
        if min(43-abs(x),18-abs(y))<u(1,9):
            painel(x,y,21.12,u(.5,5),u(.3,2.2),.25,pick([0xba7140,0xa15031,0xe2a767]))
    for x in [-40,-20,20,40]:
        for y in [-16,16]:
            cylinder(*p(x,y,21),1.38,1.1,0x43454a,6)
            cylinder(*p(x,y,22),.91,.24,0xc4b5a2,6)
    for x in range(0,32,4):
        painel(x,0,21.3,2.4,21,.94,0x334345)
        painel(x-.71,0,21.91,.59,21,.41,0xa7b5a1)
    for x in range(-32,38,8):
        painel(x,23.3,9,4,1,8,0x213338)
    # Manômetro com agulha e haste de comando vermelha.
    x,y,z=p(-21,0,21)
    cylinder(x,y,z,11,2.2,0x2e4554,20)
    ring(x,y,z+2,9.7,1.28,0xbd733d)
    cylinder(x,y,z+2,8.89,.28,0xffdda1,20)
    for i in range(10):
        t=.82*pi+.47*i
        beam((x+6*cos(t),y+3.6*sin(t),z+2.5),
             (x+8*cos(t),y+4.8*sin(t),z+2.5),.54,0x483733 if i<7 else 0xdf4136,5)
    beam((x,y,z+3),(x+3.5,y-3,z+3),.85,0xc53739,6,.31)
    cylinder(x,y,z+2.55,1.61,1.2,0x4b3830)
    x,y,z=p(-53,-24,17)
    cylinder(x,y,z,5.8,5.36,0xd88c36)
    cylinder(x,y,z+5,4.3,2,0x463a33)
    beam((x,y,z+6),(x-4,y-2,z+25),1.4,0x40414b,8)
    ball(x-4,y-2,z+25,5,3,5,0xe63924,10,6)
    ball(x-5.4,y-3,z+28,1.7,.86,1.14,0xffb566,6,3)
    for i in range(15):
        pedra(u(380,409),u(609,686),.2,u(5,13),pick([0x785143,0x867353,0x708143]))



def selva():
    # Aberturas a oeste entre as ilhas do sub-bosque. Manter a vegetação bem
    # baixa na face norte das ilhas para liberar a visão de quem se aproxima.
    for x,y,s,dx,dy in [
        (14,98,1.29,12,6),(79,114,.96,-8,6),(116,73,.72,5,3),
        (8,297,.66,-6,8),(47,304,.61,5,8),(86,266,.36,9,15),
        (15,364,1.18,-13,3),(54,354,.75,-22,6),(4,453,1.14,5,7),
        (64,465,.68,9,9),(142,459,.36,3,13),
        (43,825,1.23,-17,12),(113,792,.81,-14,4),(212,759,1.12,13,2),
        (277,723,.82,-28,-4),(295,811,1.38,29,-11),(365,752,.88,0,0)]:
        palmeira(x,y,s,dx,dy)

    for x,y,s in [(116,90,.85),(20,332,1.19),(178,257,.47),(197,427,.51),
                  (61,444,.84),(89,764,1.12),(188,694,.81),(376,695,.93)]:
        iuca(x,y,s)

    bordas=[]
    for i in range(71):
        x=u(-23,173)
        bordas.append((x,interp(norte,x)-u(4,61),u(.72,1.39)))
    for i in range(96):
        y=u(231,462)
        x=u(-14,max(24,interp(oeste,y)-17))
        bordas.append((x,y,u(.62,1.25) if x<96 else u(.41,.81)))
    for i in range(113):
        x=u(-13,388)
        y=interp(sul,x)+u(56,166)
        bordas.append((x,y,u(.82,1.63)))
    for i in range(61):
        y=u(23,699)
        if y<286 or y>436:
            bordas.append((costa(y)-4,y,u(.24,.55)))

    for x,y,s in bordas:
        if x>298 and y>565 and y<685:
            y+=50
        if (216<y<400 and x>63) or (y<119 and x>99):
            s=min(s,.86)
        if x<399 and rng.random()<.52:
            bush(x,y,s,u(.66,.97))
        bromelia(x,y,s,None,u(.68,1.08))
        if rng.random()<.24:
            for i in range(6):
                pinada(x-5*s,y+4*s,8*s,i*.93,4*s,(8+i*1.73)*s,
                       s*u(15,26),pick([0x448739,0x57ae4b,0x85b732]),7)
    for x,y,s in [(68,106,1),(163,68,.84),(180,51,.87),(101,266,.8),
                  (47,289,.91),(73,362,.9),(130,434,.75),(63,470,.81),
                  (211,649,1.3),(293,625,.86),(393,703,1.3),(56,711,1.29),
                  (417,154,.49),(473,225,.6),(513,280,.49),(466,436,.44)]:
        cor=pick([0xe9315b,0xf64a57,0xff6833,0xff9f24,0xf96a28])
        for i in range(3):
            bromelia(x+u(-12,12)*s,y+u(-7,7)*s,u(.56,1.02)*s,cor,u(.84,1.11))
        for i in range(10):
            flowers(x+u(-17,17)*s,y+u(4,14)*s,u(.92,1.59)*s,pick([cor,0xffe577,0xfffaf0]))
        hibisco(x,y,35*s,7*s,0xf2365d)
        hibisco(x+7*s,y-1,29*s,4.4*s,0xff7741)


rio()
planicie()
prado()
ponte()
instalacao()
selva()

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I', b'DWC2', W,H, len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tropical3.mesh').write_bytes(cab+f+s)
print(f'TROP03 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')

