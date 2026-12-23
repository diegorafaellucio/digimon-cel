"""Desembarque da Selva Tropical, TROP00. Gerar com python -B pc/tropical0.py.

No mapa 11, a passagem 110 começa no pé da escadaria. As células 53
acompanham o caminho até a ponte e as 81 ficam em frente à máquina.
A entrada leste (111) leva à praia do mapa 12.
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

W, H = 640, 384
rng = Random(110000)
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



# A faixa de areia se estreita entre os dois braços de mar.
norte=[(-20,137),(15,129),(99,117),(221,102),(315,86),
       (338,74),(355,59),(373,31),(391,-39)]
oeste=[(80,20),(129,15),(157,13),(193,26),(220,31),(239,37),
       (260,40),(274,52),(306,78),(341,118),(359,155),(373,189),(391,252)]
sul=[(252,391),(304,402),(472,405),(662,403)]
linha=[(x,y) for x,y in norte[:0:-1]]+[(x,y) for y,x in oeste[2:]]+sul[1:]
monte=[(-33,87),(167,108),(222,151),(246,173),(247,224),(273,243),
       (320,265),(368,278),(413,305),(469,318),(538,340),(658,369)]
mata=[(279,38),(301,88),(325,111),(348,137),(369,159),
      (404,188),(457,201),(528,206),(563,208),(593,221),(651,237)]


def duna(x,y):
    return min(1.24*(y-interp(norte,x)),x-interp(oeste,y),1.27*(interp(sul,x)-y))


def gramado(x,y):
    return interp(monte,x)-y+3.7*sin(.068*x+.12*y)+2*cos(.25*x-.07*y)


def luz(x,y):
    return .57+.18*cos(x*.031+y*.073)+.14*sin(x*.072-y*.045+cos(.04*y))+.09*cos(x*.18+y*.12)


def solo(x,y):
    d=duna(x,y)
    sol=luz(x,y)
    areia=mix(0xe6b775,0xffe2a3,sol)
    areia=mix(0xc98f65,areia,d/25)
    trilha=sin(x*.061+y*.104)+cos(x*.051-y*.097)
    k=gramado(x,y)
    cor=mix(areia,0xd7d457,(k+13)/20)
    verde=mix(0x5bb254,0xb9df55,sol)
    verde=mix(0x116854,verde,(y-interp(mata,x)+17)/41+.09*trilha)
    return tint(mix(cor,verde,(k+3)/13),u(.981,1.019))


def mar(x,y):
    d=-duna(x,y)
    k=4*sin(.023*x+.17*y)+3*sin(.052*x-.08*y)+2*cos(.12*x+.37*y)
    r=.22*sin(.075*y+.011*x)+.13*cos(x*.091+.1*y)
    c=mix(0x9ce3c1,0x21bfbd,(d+k)/38)
    c=mix(c,0x116795,(d+k-23)/105+r*.54)
    return tint(c,u(.96,1.04))


tapete(mar,-5,lambda x,y: duna(x,y)<37,-18,668,-18,408)
tapete(solo,0,lambda x,y: duna(x,y)>5,-18,668,-18,408,7,5)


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
borda=linha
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
    if crista and l>0.02:
        quad(crista[0],crista[1],g,f,0xd9fff1)
    crista=f,g
    ant=perfil

# Reflexos curtos na corrente e pontos de luz em losangos.
for _ in range(2670):
    x,y=u(0,W),u(0,H)
    if duna(x,y)>-6: continue
    r=u(.94,10.5)
    z=-4.81
    cor=pick([0xa1ffff,0x46dfe7,0x54cae0,0x48afb4,0x82e9db,0xffffff])
    quad((x-r,y,z),(x-.2*r,y-.53,z),(x+r,y+.16,z),(x+.3*r,y+.69,z),cor)
    if rng.random()<.074:
        for dx,dy in [(1.6,0),(0,2.8)]:
            quad((x-dx,y-dy,z+.12),(x-dy*.26,y+dx*.29,z+.12),(x+dx,y+dy,z+.12),(x+dy*.26,y-dx*.29,z+.12),0xf2ffff)



def concha(x,y,r):
    # Leque de uma vieira. O lado largo dispõe de oito nervuras.
    a=u(0,tau)
    c=pick([0xfd8562,0xf4ad6b,0xffdfae,0xf5947b,0xf1c6ba])
    shadow(x,y,.21,r*1.41,r*.88,.41)
    def p(t,k,z):
        b=a+t
        return x+k*r*cos(b),y+.59*k*r*sin(b),.23+r*z
    for j in range(8):
        b=-.98+j*.25
        tri(p(0,-.4,.02),p(b,.97,.13),p(b+.12,1,.26),c)
        tri(p(0,-.4,.02),p(b+.12,1,.26),p(b+.25,.97,.13),tint(c,1.21))


def estrela(x,y,r):
    a=u(0,1)
    shadow(x,y,.21,r*1.08,r*.65,.28)
    def p(t,k,z):
        return x+r*k*cos(t),y+.6*r*k*sin(t),z
    for j in range(5):
        b=a+tau*j/5
        for lado in (-1,1):
            tri(p(b,0,.22*r),p(b,1,.12),p(b+lado*pi/5,.32,.09),
                0xf27737 if lado==1 else 0xffab42)
        for k in [.29,.48,.68]:
            ball(*p(b,k,.22*r*(1-k)),.34,.21,.32,0xffd19d,4,2)


def praia():
    for i in range(3410):
        y=u(30,387);x=u(0,655)
        if duna(x,y)<9 or (y<175 and x<174+.98*(175-y)):
            continue
        d=gramado(x,y)
        c=solo(x,y)
        if d>3 and not (396<x<441 and 170<y<205):
            for j in range(rng.randint(1,4)):
                grass(x+u(-7,7),y+u(-4,4),u(.61,1.39),min(1.19,.75+.48*luz(x,y)))
        r=u(.68,5)
        quad((x-r,y,.11),(x,y-.24*r,.11),(x+r,y+.09,.11),(x+.17*r,y+.19*r,.11),
             tint(c,pick([.86,.92,1.07,1.13])))
        if d<1 and rng.random()<.17:
            for k in range(5):
                px=x+u(-8,8);py=y+u(-3,3)
                t=u(.4,1.66)
                tri((px-t,py,.13),(px+t,py-.28*t,.13),(px+.19*t,py+.48*t,.13),
                    pick([0xcd8550,0xfee9b0,0xbf9468]))
    for i in range(41):
        y=u(68,341);x=u(198,647)
        if duna(x,y)<13 or gramado(x,y)<9 or (391<x<446 and y<217):
            continue
        if y<181 and x<185+.98*(175-y):
            continue
        c=pick([0xffeda7,0xffffd9,0xfdc43f,0xf7df64])
        for j in range(rng.randint(6,13)):
            flowers(x+u(-12,12),y+u(-7,7),u(.64,1.13),c)
    for x,y in [(61,249),(132,333),(224,354),(443,366),(308,291)]:
        estrela(x,y,u(4.41,7))
        for j in range(3):
            concha(x+u(-16,19),y+u(2,10),u(1.75,3.25))
    for x,y in [(36,198),(83,303),(153,348),(239,370),(244,241),(537,352)]:
        for j in range(14):
            pedra(x+u(-10,10),y+u(-5,5),.21,u(.89,4.13),
                  pick([0xcf8751,0xf0b878,0xddaf77,0xcaa596]),u(.29,.58))



def ponte():
    # O tabuleiro inclina na imagem como no enquadramento do disco.
    # Em u=0 começa a escada. As células de saída cobrem o último degrau.
    cimento=0xd9cda7
    inox=0x69758a
    ferro=0x334355
    sombra=0x4f5b62
    amarelo=0xffcd38
    def p(a,b,z):
        return 104+a+b*.61,169+.084*min(a,0)-b*.59,z

    def laje(a,b,w,d,z,h,c):
        baixo=[p(a,b,z),p(a+w,b,z),p(a+w,b+d,z),p(a,b+d,z)]
        alto=[(x,y,t+h) for x,y,t in baixo]
        for i in range(4):
            quad(baixo[i-1],baixo[i],alto[i],alto[i-1],c)
        quad(*alto,c)

    def parafuso(a,b,z,r=1.14):
        cylinder(*p(a,b,z),r,.7,0x55606b,6)

    # Pilar que mergulha na água e reforços rebitados.
    laje(-194,3,191,90,-7,46,0x69777a)
    laje(-196,1,194,95,4,6,ferro)
    laje(-200,0,200,97,35,4,ferro)
    for a in (-99,-67,-35,-4):
        laje(a-3,-1,4,6,.2,35,0x737973)
        laje(a-4,-1,6,6,28,7,sombra)
        for z in [8,30,33]:
            beam(p(a-1,2,z),p(a-1,-1.9,z),.99,inox,6)
    for z in (17,21):
        beam(p(-117,-1.2,z),p(-13,-1.2,z),1.29,0x945833,8)
        beam(p(-13,-1.2,z),p(-13,-1.2,0),1.32,0x93532c,8)
    laje(-200,0,200,97,39,9,cimento)
    laje(-200,-.4,200,98,44,1.27,0xf9edce)
    laje(-200,0,200,97,48,.72,0x99988a)
    for k in range(4):
        for j in range(3):
            a=-48*(k+1)+.49;b=j*32.33+.42
            laje(a,b,47.1,31.58,48.55,.61,tint(0xebe1c1,u(.91,1.06)))
            for m in [3,44]:
                parafuso(a+m,b+2.79,49.19,.81)
    # Marca de segurança em três lados. As faixas se alternam na superfície.
    for b in [7,86]:
        laje(-196,b,176,6,49.19,.41,0x242932)
        for j in range(10):
            a=-29-15*j
            quad(p(a,b,49.68),p(a+7,b,49.68),p(a+12,b+6,49.68),p(a+5,b+6,49.68),amarelo)
    laje(-24,7,6,85,49.21,.42,0x242932)
    for j in range(8):
        b=9+10*j
        quad(p(-24,b,49.72),p(-18,b+3.9,49.72),p(-18,b+8.7,49.72),p(-24,b+5.2,49.72),amarelo)
    # A grade termina antes do patamar. O piso das saídas fica desimpedido.
    for b in [4,94]:
        for k in range(10):
            a=-187+k*14
            cylinder(*p(a,b,49.23),2.24,1.69,ferro,8)
            cylinder(*p(a,b,50.94),1.04,19,inox,8)
            cylinder(*p(a,b,66),1.31,3.87,amarelo,8)
        for z in (58,70):
            beam(p(-187,b,z),p(-61,b,z),1.114,ferro if z<65 else inox,7)
        ball(*p(-61,b,70),1.66,1.13,1.66,0xe0bf79,7,4)
    # Degraus claros e testa com duas ranhuras antiderrapantes.
    for a,w,h in [(0,16,34),(16,16,19),(32,17,7.44),(49,9,2.35)]:
        laje(a,0,w,97,-1,h+1,0xb1a58c)
        laje(a,0,w,97,h-1.55,1.55,0xf3e5bc)
        for k in (3.04,4.57):
            laje(a+w-k,3,.68,91,h,.26,0x987956)
        for b in [4,93]:
            parafuso(a+3.8,b,h,.85)
    for a in [-79,-11]:
        laje(a,2,5,3,49.32,1.55,ferro)
        laje(a+.5,2.5,4,2,50.9,.74,0x80e4cd)



def maquina():
    # Caixa esmaltada vermelha, expositor, seletor de moedas e gaveta.
    # A frente da base termina em (419,200), antes da primeira célula 81.
    a=.143
    def p(dx,dy,z):
        return 420+dx*cos(a)-dy*sin(a),189+.6*(dx*sin(a)+dy*cos(a)),z
    def b(dx,dy,z,w,d,h,c):
        box(*p(dx,dy,z),w,d*.60,h,c,a)
    def botao(x,y,z,r,c):
        beam(p(x,y,z),p(x,y+.81,z),r,c,10)
    vinho=0x8c3026
    vermelho=0xe74b2f
    inox=0xa7b7ad
    preto=0x233945
    creme=0xffe1a3
    shadow(420,189,.14,35,17,.57)
    for x in (-14,14):
        for y in (-12,12):
            b(x,y,2,6,6,4,preto)
    b(0,0,5,40,33,6,preto)
    b(0,0,37,38,32,60,vinho)
    b(0,15,37,36,4,59,vermelho)
    b(0,0,68,40,35,3,vermelho)
    b(0,-2,69.6,35,25,.62,0xfd6547)
    b(0,17,65,40,4,4,0xf3613e)
    for x in (-18,18):
        b(x,17,36,1.34,2.41,55,0xf27746)
        for z in (10,61):
            botao(x,18.3,z,.74,inox)
    b(0,18,52,32,2.56,22,creme)
    b(0,19,52,30,1.4,20,preto)
    b(0,19.8,53,28,.6,16,0x125563)
    for fila in range(2):
        z=45+fila*8.2
        b(0,20.6,z,28,3.44,1,inox)
        for j,c in enumerate([0xff7344,0xffd35a,0x61cb90,0x6cd8eb,0xe877a0]):
            x=-11+5.5*j
            cylinder(*p(x,21,z+.51),1.98,5.38,c,10)
            cylinder(*p(x,21,z+1.79),2.03,1.14,creme,10)
            cylinder(*p(x,21,z+5.8),1.86,.51,inox,10)
            cylinder(*p(x,21,z+6.3),1.38,.69,c,8)
            botao(x,22,z-.2,.72,0xaefcdc)
    b(0,21,61.14,29,2,1.54,0xffffce)
    for x in (-6,6):
        a1=p(x-4,23.56,47);a2=p(x-1,23.56,47)
        a3=p(x+5,23.56,60);a4=p(x+4,23.56,60)
        quad(a1,a2,a3,a4,0x98e5da)
    b(9.64,18,29.1,8.74,2,19.3,preto)
    b(9.64,19.4,34,6.4,1.61,6.5,inox)
    b(9.64,20.43,34,1.04,.73,4.21,preto)
    botao(9.64,19.4,26,2.58,0x247677)
    botao(9.64,20.3,26,1.71,0x8dffb6)
    b(-5.61,18.15,31.2,18,2.41,13,creme)
    b(-5.61,19.46,31.8,16,1.49,11,preto)
    b(-5.61,20.4,34.8,15,1,4,0x456273)
    b(-5.61,20.91,28,16,2.4,1.6,0xe8a155)
    for j in range(4):
        b(6,17.62,10+2.27*j,15,1.3,1.22,preto)
    # Selo de fruta, no painel inferior.
    botao(-8,17.5,16,5.4,0xeaac42)
    botao(-8,18.4,16,4.48,0xffcc3d)
    folha(*p(-8,19,19),-.3,1.88,2.74,4.73,0x75b953)
    tubo=[(20,0,10),(21,0,2.25),(28,-3,1.26),(34,-13,1),(38,-22,3)]
    for m,n in zip(tubo,tubo[1:]):
        beam(p(*m),p(*n),1.08,preto,7)



def cipo(x,y,h,lado):
    def pt(j):
        t=j/14
        return (x+lado*(3*sin(t*7)+4*t),y+3*sin(t*5),h*t+2)
    for j in range(14):
        beam(pt(j),pt(j+1),u(.62,.99),0x91823e,5)
        if j%2:
            folha(*pt(j),.3+pi*(j//2),u(1.69,3.17),u(-7,-3),u(5,10),pick([0x85b337,0x3ea653]))


def mata_alta():
    # Samambaias, cipós pendentes e aráceas no limite da areia.
    for x,y,r,dx,dy in [
        (367,101,.94,-3,4),(382,143,1.06,14,3),(435,138,1.28,4,9),
        (493,181,1.21,-6,5),(534,166,1.05,4,3),(574,198,1.51,32,-4),
        (648,207,1.16,-11,7),(469,63,1.14,26,6),(628,86,1.12,-17,3)]:
        palmeira(x,y,r,dx,dy)
    for x,y,r in [(341,104,.76),(374,147,.85),(463,194,.96),
                  (509,184,.78),(586,210,1.04),(645,213,.97)]:
        iuca(x,y,r)
    for i in range(223):
        x=u(316,681);y=interp(mata,x)-u(4,167)
        if x<350 and y<86:
            continue
        if 382<x<452 and 157<y:
            continue
        if rng.random()<.59:
            bush(x,y,u(1,1.77),u(.56,.94))
        bromelia(x,y,u(.82,1.53),None,u(.69,1.06))
        if rng.random()<.32:
            for k in range(6):
                pinada(x,y+8,8,.64+k*.88,4.7,7+1.65*k,u(21,37),
                       pick([0x23774c,0x529738,0x77b431]),8)
    for x in [342,368,385,452,467,485,523,548,574,615,645]:
        y=interp(mata,x)-10
        cipo(x,y,u(98,169),pick([-1,1]))
        cipo(x+6,y-9,u(108,185),-1)
    for x in [329,353,381,455,489,517,559,594,622,647]:
        y=interp(mata,x)-4
        for i in range(5):
            bromelia(x+u(-16,13),y+u(-8,1),u(.48,1.04),
                     pick([0xf13354,0xf95a36,0xff9d35,None]),u(.84,1.16))
        for j in range(21):
            flowers(x+u(-12,19),y+u(-1,8),u(.65,1.42),
                    pick([0xfffdf6,0xf6e463,0xfa9559]))
        hibisco(x,y,u(28,42),u(5.24,8.53),0xf12861)
        hibisco(x+7,y+3,u(20,27),u(3.5,5.1),0xfa6442)


praia()
ponte()
mata_alta()
maquina()

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I', b'DWC2', W,H, len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tropical0.mesh').write_bytes(cab+f+s)
print(f'TROP00 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')

