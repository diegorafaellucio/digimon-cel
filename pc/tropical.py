"""Enseada da selva, TROP01. Gerar a partir da raiz com python -B pc/tropical.py.

Os marcos seguem a costa, o vau, as quatro passagens e o piso do disco.
As coordenadas são do mapa: z sobe, y cresce em direção ao observador.
"""
from math import sin, cos, tau, hypot, pi
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / 'src' / 'maps'))
import scene
from scene import beam, ball, box, cylinder, shadow, tri, quad, tint
from gramado import grass, flowers
from arvores import bush

W, H = 1024, 384
rng = Random(120102)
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


# A boca do braço de mar afunila entre duas margens assimétricas.
areia = [(-24,243),(46,250),(135,253),(181,269),(230,281),(273,284),
         (334,316),(389,309),(463,335),(545,337),(610,351),(635,347),
         (687,323),(712,303),(727,279),(739,246),(750,207),(788,163)]
canal = [(-20,777),(39,741),(70,738),(110,768),(155,778),(202,750),(245,750),(274,728)]
lama = [(-20,895),(51,878),(98,831),(150,810),(182,808),(217,782),(242,791),(266,832)]
falésia = [(770,232),(833,258),(873,283),(920,302),(976,331),(1045,341)]
verde = [(-20,135),(72,138),(160,155),(238,159),(323,189),(418,201),
         (493,191),(569,224),(627,233),(697,221),(752,204)]


def duna(x, y):
    return min((interp(areia,x)-y)*1.27, interp(canal,y)-x)


def mangue(x, y):
    return min((interp(falésia,x)-y)*1.18, x-interp(lama,y))


def mata(x, y):
    return min(interp(verde,x)-y, 706-x) + 4*sin(.068*x+.12*y)+2*cos(.25*x-.07*y)


def sombra_mata(x, y):
    centro = min(hypot((x-575)/169,(y-37)/110),hypot((x-64)/176,(y-24)/89))
    return min(1.,max(0.,(centro-.80)*2.6))


def luz(x,y):
    return .60 + .17*cos(x*.031+y*.073) + .14*sin(x*.072-y*.045+cos(.04*y)) + .09*cos(x*.18+y*.12)


def solo(x,y):
    d = duna(x,y)
    sol = luz(x,y)
    palha = mix(0xe6b775, 0xffe2a3, sol)
    cor = mix(0xc98f65, palha, d/25)
    cor = mix(cor, 0xd7d457, (mata(x,y)+14)/21)
    grama = mix(0x157152, mix(0x58ae51,0xa8db55,sol), sombra_mata(x,y))
    cor = mix(cor, grama, (mata(x,y)+3)/14)
    return tint(cor,u(.984,1.016))


def lodo(x,y):
    d=mangue(x,y)
    sol=luz(x,y)
    musgo=mix(0x225949,0x729343,sol)
    trilha=abs(x-945-y*.023)+max(0,y-230)*1.35
    if y>125: trilha=min(trilha,abs(y-217)+max(0,805-x))
    return mix(musgo,mix(0x73503a,0xbc8d58,sol),(92-trilha)*.024+min(0,(d-24)/34))


def mar(x,y):
    d = -duna(x,y)
    f = -mangue(x,y)
    k = 4*sin(.023*x+.17*y)+3*sin(.052*x-.08*y)+2*cos(.12*x+.37*y)
    r = 0.22*sin(.075*y+.011*x)+.13*cos(x*.091+.1*y)
    cor = mix(0x9ce3c1,0x21bfbd,(d+k)/38)
    cor = mix(cor,0x116795,(d+k-23)/105+r*.54)
    cor = mix(cor,0x0b4056,(56-f-k)/65)
    return tint(cor,u(.96,1.04))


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


tapete(mar,-5,lambda x,y: duna(x,y)<37 and mangue(x,y)<37,-18,1044,-18,408)
tapete(solo,0,lambda x,y: duna(x,y)>5,-18,795,-18,375)
tapete(lodo,0,lambda x,y: mangue(x,y)>5,761,1044,-18,373)


def contorno(pontos):
    linha=[]
    for (x,y),(a,b) in zip(pontos,pontos[1:]):
        n=max(1,round(hypot(a-x,b-y)/4.6))
        linha.extend((x+(a-x)*j/n,y+(b-y)*j/n) for j in range(n))
    for i,(x,y) in enumerate(linha):
        a,b = linha[max(0,i-2)]
        c,d = linha[min(len(linha)-1,i+2)]
        n=hypot(d-b,c-a)
        k=1.8*sin(.083*x+.076*y)+.71*sin(.254*x-.107*y)
        # Normal exterior alisada para não abrir buracos nas curvas.
        nx,ny=-(d-b)/n,(c-a)/n
        yield x+k*nx,y+k*ny,nx,ny


# Aresta úmida, lâmina de espuma irregular e espelho da arrebentação.
borda=areia[:-1]+[(758,188),(778,155),(768,110),(738,70),(741,39),(777,-20)]
ant=None
crista=None
for i,(x,y,nx,ny) in enumerate(contorno(borda)):
    def p(d,z):
        return x+nx*d,y+ny*d,z
    k=1.4*sin(i*.39)+u(-.5,.5)
    perfil=[p(-19,.03),p(-8,.04),p(-2,-.26),p(1,-1.38),p(3+k,-1.81),p(6+k,-3.2),p(11,-4.66),p(14,-5.4)]
    cores=[solo(x-12*nx,y-12*ny),0xebbf85,0xd9ab77,0xfffbe4,0xb7fff1,0x83e6d2,0x69ddce]
    if ant:
        for j,c in enumerate(cores):
            quad(ant[j],ant[j+1],perfil[j+1],perfil[j],tint(c,u(.955,1.05)))
    d=17+1.3*cos(i*.56)+4*sin(i*.24)
    l=sin(i*.28)+.41*sin(i*.63)
    f=p(d,-4.57)
    g=p(d+max(.12,l),-4.57)
    if crista and l>0.02 and not (x>703 and 180<y<278):
        quad(crista[0],crista[1],g,f,0xd9fff1)
    crista=f,g
    ant=perfil

# Reflexos curtos na corrente e pontos de luz em losangos.
for _ in range(2860):
    x,y=u(0,W),u(0,H)
    if duna(x,y)>-6 or mangue(x,y)>0: continue
    r=u(.94,10.5)
    z=-4.81
    cor=pick([0xa1ffff,0x46dfe7,0x54cae0,0x48afb4,0x82e9db,0xffffff])
    if mangue(x,y)>-36: cor=mix(cor,0x104a61,.56)
    quad((x-r,y,z),(x-.2*r,y-.53,z),(x+r,y+.16,z),(x+.3*r,y+.69,z),cor)
    if rng.random()<.074:
        for dx,dy in [(1.6,0),(0,2.8)]:
            quad((x-dx,y-dy,z+.12),(x-dy*.26,y+dx*.29,z+.12),(x+dx,y+dy,z+.12),(x+dy*.26,y-dx*.29,z+.12),0xf2ffff)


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


linha=[(x,y) for y,x in lama[:-1]]+falésia[1:]
ant=None
for i,(x,y,nx,ny) in enumerate(contorno(linha)):
    def p(d,z):
        return x+nx*d,y+ny*d,z
    perfil=[p(-17,.14),p(-8,.37),p(-1,.14),p(2,-1.4),p(4,-3.2),p(4,-6.4)]
    if ant:
        for j,c in enumerate((0x63964c,0x447949,0x73503d,0x56393a,0x202f38)):
            quad(ant[j],ant[j+1],perfil[j+1],perfil[j],tint(c,u(.84,1.10)))
    ant=perfil
    if 193<y<243: continue
    if rng.random()<.59:
        pedra(x+nx*4,y+ny*4,-5,u(3,10),pick([0x715346,0x756a5a,0x4f6c58]),u(.66,1.09))
    grass(x-nx*3,y-ny*3,u(.8,1.73),.77,.32)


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


def manguezal(x,y,h,r,giro):
    for i in range(7):
        a=giro+i*2.4
        c=pick([0x583a35,0x66422d,0x493533,0x77482f])
        pts=[(x+cos(a)*d*r,y+.6*sin(a)*d*r,z*r) for d,z in [(0,26),(14,16),(31,15),(44,6),(53,-6)]]
        for j in range(4):
            beam(pts[j],pts[j+1],(5.8-j*1.06)*r,c,7,(4.81-j*1.14)*r)
    a=(x,y,0)
    for i in range(6):
        b=(x+r*7*sin(giro+i*.97),y+r*6*sin(giro+i*.79),h*(1+i)/6)
        beam(a,b,(14-i)*r,0x604538,9,(13-i)*r)
        if i>=2:
            s=1 if i%2 else -1
            q=(b[0]+s*23*r,b[1],b[2]+25*r)
            beam(b,q,5.5*r,0x6e4932,7,3.3*r)
            beam(q,(q[0]+s*8*r,q[1],q[2]+31*r),3.4*r,0x58412e,7,1.1*r)
            bush(q[0],q[1],1.42*r,.72,q[2]+10*r)
        a=b
    shadow(x,y,.2,39*r,21*r,.41)


# Grupos na borda da mata, sem ocupar a abertura superior ou os pontos dos NPCs.
for _ in range(2900):
    x,y=u(0,1024),u(0,384)
    if duna(x,y)>14 and not(693<x<844 and 193<y<242):
        if mata(x,y)>-3:
            for i in range(5):
                grass(x+u(-9,9),y+u(-5,5),u(.67,1.35),.71+.35*luz(x,y))
        else:
            r=u(.7,5)
            quad((x-r,y,.12),(x,y-.33*r,.12),(x+r,y+.21,.12),(x+.1*r,y+.15*r,.12),
                 tint(solo(x,y),pick([.86,.92,1.06,1.14])))
            if rng.random()<.06:
                pedra(x,y,.02,u(1.1,3.4),pick([0xf0dbb3,0xb98e65,0xc7966e]),.35)
    if mangue(x,y)>5 and not(693<x<844 and 193<y<242):
        r=u(.8,4.6)
        tri((x-r,y,.13),(x+r,y+.12,.13),(x,y+r*.39,.13),tint(lodo(x,y),pick([.82,.9,1.12,1.31])))
        if rng.random()<.37:
            for j in range(4):
                grass(x+u(-6,6),y+u(-4,4),u(.5,1.12),.67)

for x,y,s,dx,dy in [(-6,82,.91,17,0),(35,61,1.1,27,8),(66,85,.73,-20,7),(117,104,1.16,-21,4),
                     (151,67,.92,16,10),(186,82,.81,-18,9),(205,33,.81,-32,2),(462,51,.67,38,9),
                     (475,88,.94,12,9),(492,67,.81,21,5),(505,113,1.09,-17,8),(572,111,1.01,27,9),
                     (621,89,.84,-12,8),(642,123,1.25,-17,4),(692,87,.84,22,7),(577,76,1.2,19,6)]:
    palmeira(x,y,s,dx,dy)

for _ in range(110):
    x,y=u(-20,736),u(2,139)
    if (x<155 and y<96 or x<210 and y<73 or 423<x<714 and y<112+18*sin(x*.026)):
        if rng.random()<.4:bush(x,y,u(.85,1.52),u(.63,.92))
        bromelia(x+10,y+6,u(.81,1.72),None,u(.74,1.05))
for x,y in [(32,98),(136,108),(202,66),(235,43),(420,98),(470,119),(531,129),(591,139),
            (619,132),(688,123),(711,87),(823,181),(873,62),(1000,127),(907,268),(977,286)]:
    cor=pick([0xe73d59,0xff683a,0xe33278,0xf49d1f])
    for i in range(3):
        bromelia(x+u(-16,16),y+u(-5,4),u(.64,1.13),cor,u(.84,1.12))
    for i in range(11):
        flowers(x+u(-23,23),y+u(3,13),u(.82,1.51),pick([cor,0xffe577,0xfffaf0]))
for _ in range(132):
    x,y=u(5,701),u(4,222)
    if mata(x,y)<0 or sombra_mata(x,y)<.4:continue
    cor=pick([0xfff8dc,0xffbf35,0xffed8a,0xff8c61])
    for i in range(rng.randint(4,9)):
        flowers(x+u(-7,7),y+u(-6,6),u(.67,1.26),cor)
for x,y,h,s in [(826,147,197,.81),(874,42,131,.73),(1031,74,136,.72)]:
    manguezal(x,y,h,s,u(-1,1))
for i in range(22):
    x=824+10*i; y=interp(falésia,x)-u(0,3)
    bromelia(x,y,u(.46,.94),None,.88)
    if i%2==0:
        for j in range(4):
            a=(x,y,1)
            for k in range(3):
                b=(a[0]+u(-8,4),a[1]+u(3,9),a[2]-u(1,4))
                beam(a,b,2.7-.7*k,0x674230,6,1.6-.6*k)
                a=b

# Travessia no nível do piso. As duas toras, com casca e amarras, ficam
# nos lados de trás e da frente, fora do estreito gatilho entre as margens.
# Sob as juntas há uma viga escura, sem frestas que revelem a margem.
box(770,219,-1.1,141,34,2.62,0x49332b,.041)
for x in [726,760,798,827]:
    for y in [201,237]:
        cylinder(x,y,-10,5,14,0x5e3a31,8)
        cylinder(x,y,3.7,4.6,.8,0x98693d,8)
for i in range(19):
    x=704+i*7.6; y=219+.024*(x-755)
    c=pick([0xb37748,0xc5854c,0xb27344,0x9f653a,0xb87440])
    box(x,y,-1.39,7.37,38,3.94,c,u(-.043,.043))
    for k in range(3):
        a=x+u(-2,2)
        tri((a,y-14,.66),(a+u(.2,.85),y-12,.66),(a+.37,y+u(6,18),.66),tint(c,.69))
    for lado in (-1,1):
        cylinder(x,y+lado*11,.64,.76,.36,0x27333a,6)
for lado in [-1,1]:
    def loc(x):
        return x,219+lado*18+.024*(x-755),.9
    beam(loc(702),loc(839),5.65,0x644734,10,6.3)
    for x in [710,727,782,809,829]:
        for k in range(3):
            beam(loc(x+1.6*k),loc(x+1.6*k+1.3),6.65,0xd4af69,11)
        beam(loc(x+5),loc(x+6.4),6.7,0x533434,11)
    for x in [701.,839.]:
        beam(loc(x),loc(x+1.8),4.7,0xc38a5d,10)
    for _ in range(16):
        x=u(709,831)
        _,y,z=loc(x)
        a=u(0,pi)
        tri((x,y+3.6*cos(a),z+6*sin(a)),(x+u(3,11),y+3.6*cos(a),z+6*sin(a)),
            (x+2,y+3.5*cos(a+.13),z+6*sin(a+.13)),0xaf7955)

# Pequenas estrelas e conchas na areia molhada.
for x,y,r in [(93,211,4.6),(148,239,3.7),(271,256,4.1),(385,281,5.4),
              (539,319,4.0),(659,306,5.2),(691,266,3.6)]:
    shadow(x,y,.21,r*1.24,.72*r,.31)
    v=u(0,1)
    for i in range(10):
        def p(j):
            a=v+j*pi/5
            f=1 if j%2 else .42
            return x+cos(a)*f*r,y+sin(a)*f*r*.62,.32
        tri((x-.11*r,y,r*.46),p(i-1),p(i),0xec7045 if i%2 else 0xffac68)
# As raízes saem das franjas de musgo da ribanceira e tocam o remanso.
for x in (802,837,871,878,914,956,1004):
    y=interp(falésia,x)-4
    for j in range(3):
        a=(x+j*2,y,.6)
        for i in range(4):
            b=(a[0]+u(-13.,6.), a[1]+u(3.4,9.8), a[2]+[4.,-1.,-4.,-6.][i])
            beam(a,b,2.9-.64*i,pick([0x5e412e,0x493d30,0x644331]),6,2.39-i*.69)
            a=b
        shadow(*a,10,3,.61)
    for j in range(6):
        pinada(x,y,1.,u(.45,2.85),u(3.2,6.9),u(5.2,13.),u(18.,32.),pick([0x60a739,0x77a840,0x3e8b44]),7)
for _ in range(40):
    x=u(16,680); y=interp(areia,x)-u(9,46)
    r=u(.95,2.15)
    for i in range(6):
        a=i*.32
        tri((x,y,.2),(x+r*cos(a),y-r*.77*sin(a),r*.48),
            (x+r*cos(a+.32),y-r*.77*sin(a+.32),r*.51),0xfbdcca if i%2 else 0xfffdf4)

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I', b'DWC2', W,H, len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tropical.mesh').write_bytes(cab+f+s)
print(f'TROP01 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')
