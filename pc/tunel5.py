"""Curva do canal da mina, TUNN05. Gerar com python -B pc/tunel5.py.

O arco ao fundo acompanha as entradas no mapa 28. As células 51, 52 e 81
e as posições sucessivas de Drimogemon ficam no chão da área de escavação.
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

W,H = 896,512
rng=Random(280505)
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



# O limite do canal deixa uma faixa de cascalho entre a cerca e a borda.
margem=[(-12,492),(114,479),(164,475),(209,457),(277,446),
        (349,460),(416,479),(510,495),(581,496),(691,482),
        (759,458),(824,410),(873,366),(919,345)]
muro=[(-40,239),(101,255),(204,254),(318,241),(402,257),(477,258),
      (534,249),(576,239),(625,211),(661,188)]


def costa(x):
    return interp(margem,x)+1.5*sin(.068*x)+.79*cos(.23*x)


def matiz(x,y):
    d=y-interp(muro,x)
    if x>649:
        d=min(x-666-.16*(y-114),771+.62*(y-129)-x)+29+max(0,y-199)
    d=min(costa(x)-y,d)
    s=.58+.15*sin(x*.031+y*.014)+.09*cos(x*.073-y*.041)+.08*sin(x*.23+y*.19)
    s+=.25*max(0,1-hypot((x-248)/320,(y-308)/96))-.19*max(0,(48-d)/39)
    k=mix(0x805446,0xe6a663,s)
    k=mix(k,0xf7bd75,max(0,1-hypot((x-387)/251,(y-340)/99)))
    k=mix(k,0xa96439,max(0,1-hypot((x-679)/44,(y-249)/24)))
    if y<121 and x>644:
        k=mix(k,0xff9a33,(121-y)/46)
        k=mix(k,0xffedaa,(75-y)/28)
    return tint(k,u(.97,1.04))


def agua(x,y):
    d=y-costa(x)
    v=.67+.17*sin(.04*x+.09*y)+.06*cos(.11*x-.21*y)+.1*sin(.33*y+.03*x)
    c=mix(0x156473,0x49c8b4,v)
    return mix(0x183547,c,(d+13)/57)


def banco():
    tapete(agua,-17,lambda x,y: True,-32,932,246,540,9,4)
    linhas=[]
    for x in range(-18,920,6):
        y=costa(x)
        linhas.append([(x,y,0),(x,y+1.99,-.9),(x,y+3,u(-6,-3)),
                       (x,y+5,u(-15,-11)),(x,y+8,-20)])
    # O triângulo final de cada coluna usa o mesmo ponto da barranca.
    anterior=None
    for borda in linhas:
        x,y,_=borda[0]
        nova=[(x+u(-1.45,1.45),-21+(y+21)*(i+u(-.24,.24))/84,0)
              for i in range(84)]+borda
        if anterior:
            for j,(a,b,c,d) in enumerate(zip(anterior,anterior[1:],nova[1:],nova)):
                if j<84:
                    if rng.random()<.5:
                        a,b,c,d=b,c,d,a
                    for f in ((a,b,c),(a,c,d)):
                        px,py,_=(sum(v)/3 for v in zip(*f))
                        tri(*f,matiz(px,py))
                else:
                    cor=[0xe6ae63,0xb37a46,0x955239,0x573d37][j-84]
                    quad(a,b,c,d,tint(cor,u(.89,1.09)))
        anterior=nova
    for i in range(1057):
        x=u(-13,W+31);y=u(costa(x)+6,557)
        if y>504:
            continue
        lascas=mix(agua(x,y),0xe1fff7,u(.13,.59))
        r=u(.91,12)
        quad((x-r,y,-16.86),(x,y-.44,-16.86),
             (x+r,y+.12,-16.86),(x+2.3,y+.56,-16.86),lascas)
    for x in range(4,927,8):
        y=costa(x)
        if rng.random()<.52:
            pedra(x,y+5,-17,u(5,14),pick([0x73503b,0x7d5a44,0x563636]),u(.56,1.29))
        for j in range(3):
            k=u(-8,8)
            yp=y+u(6,13)+k*.14
            lasca(x+k,y-u(1,7),tint(0xb97d4b,u(.88,1.12)),u(2.71,6.23))
            tri((x+k-6,yp,-16.81),(x+k+2,yp-.66,-16.81),(x+k+8,yp+.11,-16.81),
                pick([0x48a393,0x87b7a4,0x86d5bd]))


def piso():
    for i in range(5140):
        x=u(0,W);y=u(209 if x<636 else 60,costa(x)-2)
        c=matiz(x,y)
        if i%29==0:
            cascalho(x,y,12,c)
        else:
            lasca(x,y,tint(c,pick([.77,.86,.9,1.07,1.19])),u(.8,5.61))
    # Área de escavação. A caixa da missão ocupa o centro, na célula 81.
    for j in range(53):
        a=2.4*j
        x=678+u(20,38)*cos(a)
        y=248+u(9.5,16)*sin(a)
        pedra(x,y,0,u(1.34,4.17),pick([0xb5723e,0xc88742,0xd1a067,0x97502c]),.56)
    for x,y in [(301,328),(269,348),(332,318),(224,304),(536,388),
                (561,374),(598,326),(635,304),(803,310),(722,196)]:
        for i in range(11):
            a=u(-21,21);b=u(-3,3)-a*.41
            lasca(x+a,y+b,tint(matiz(x,y),u(.6,.91)),u(2,6))


def basal():
    # Paramento rochoso e coluna saliente na bifurcação.
    for x in range(-14,672,41):
        if x>610:
            x-=39
        y=interp(muro,x)
        for j in range(3):
            paredao(x+u(-8,8),y-34-j*48,0,u(32,58),u(22,37),
                    u(159,267)+j*37,pick([0x874431,0x9c5838,0x9f623e,0xa66241]))
    for y in range(20,223,32):
        x=590+min(39,y*.15)
        for j in range(2):
            paredao(x-j*71,y,0,32,22,u(104,227),pick([0x99563b,0x93573d,0x7c4938]))
        x=785+y*.53
        for j in range(3):
            paredao(x+j*58,y,0,39,28,u(142,236),pick([0x9b5c37,0x77413c,0x88472e]))
    for i in range(151):
        x=u(-15,659);y=interp(muro,x)-u(-3,14)
        r=u(3,15)
        pedra(x,y,.1,r,pick([0x724333,0xac653c,0xae7c4b,0x97563b]),u(.47,1.81))
    for j in range(51):
        y=u(85,223);x=625+.15*y
        pedra(x,y,0,u(3,12),pick([0x905136,0x784b36,0xc17d4c]),u(.7,1.42))
    for x,y,r in [(83,259,23),(144,256,13),(358,253,19),(539,244,22),
                  (645,209,22),(659,183,12),(845,193,24),(879,239,21)]:
        veio(x,y,2,r,pick([0x51afa1,0x2e8992,0xe48832]))
    # Lábio dianteiro desenhado abaixo do corredor da saída oeste.
    for x in range(-16,282,27):
        y=interp([(0,369),(60,377),(102,395),(162,405),(198,421),(253,434),(286,455)],x)
        for j in range(3):
            paredao(x+u(-11,11),y+36+j*27,0,
                    u(23,41),u(17,29),u(17,29)+j*16,pick([0x85513f,0x7b4538,0xa96b47]))



def arco():
    # Tres arcos sucessivos, acompanhando a curva da galeria. O espaço
    # central é vazado até a terra iluminada ao fundo.
    for i in range(3):
        x=717-14*i;y=157-31*i
        rx=115-7*i;rz=142-28*i
        for lado in [-1,1]:
            paredao(x+lado*(rx-11),y,0,24,19,88,0x774332)
        n=17
        for k in range(n):
            a=k*pi/n;b=(k+1)*pi/n
            def p(t,d,f):
                return (x+(rx+d)*cos(t),y+f+u(-2,2),
                        9+(rz+d*.85)*sin(t)+u(-4,4))
            c=pick([0x783f30,0x934a32,0xac5e38,0x98543a])
            q=[p(a,0,0),p(b,0,0),p(b,36,0),p(a,36,0)]
            quad(*q,c)
            quad(q[0],q[1],p(b,0,-43),p(a,0,-43),tint(c,.76))
            if i==0:
                pedra(*q[2],u(21,32),tint(c,1.03),.91)
    # Luminosidade rebatida junto ao poço de luz.
    for i in range(64):
        x=u(666,740);y=u(39,84)
        lasca(x,y,pick([0xffeaa3,0xf4b955,0xffda66]),u(2,7))


def cerca():
    # Mureta baixa e dois cabos suspensos, recuados até o limite de colisão.
    pontos=[(366,441),(446,453),(484,461),(565,467),(587,466),
            (661,463),(685,454),(751,432),(770,426),(824,391),
            (840,382),(876,344),(890,326),(912,294)]
    for i,(x,y) in enumerate(pontos):
        shadow(x,y,.24,8,4,.38)
        cylinder(x,y,0,3.37,31,0x976039,8,2.66)
        cylinder(x,y,30,3.28,2.6,0xe1a55c,8)
        cylinder(x,y,31.94,2.21,.59,0xffdc8a,8)
        for z in (10,26):
            ring(x,y,z,3.29,.89,0xf2bc70,9)
            ring(x,y,z+1.7,3.1,.65,0x75422e,9)
        if i%2==0:
            continue
        px,py=pontos[i-1]
        for z in [10,26]:
            def corda(t):
                return px+t*(x-px),py+t*(y-py),z-14*t*(1-t)
            for k in range(18):
                beam(corda(k/18),corda((k+1)/18),1.08,0xe8c780 if k%2 else 0xe4b965,6)
    for x,y in [(393,452),(704,464),(841,394)]:
        cylinder(x,y,0,3,14,ferro,8)
        lampiao(x,y,14,6.41)


def torre():
    # Estrutura treliçada junto à placa de circuitos.
    def p(i,j,z):
        return 220+i-z*.179,244+j,z
    for dx in [-18,18]:
        for dy in [-10,10]:
            beam(p(dx,dy,0),p(dx,dy,349),4.11,0x777880,8,3.32)
            cylinder(*p(dx,dy,0),7.8,5,ferro,8)
            cylinder(*p(dx,dy,5),6,4,ouro,8)
    for k in range(8):
        z=44*k+8
        for d in (-1,1):
            a=p(-18,d*10,z);b=p(18,d*10,z)
            beam(a,b,2.84,aco,7)
            beam(p(-18*d,d*10,z),p(18*d,d*10,z+44),1.74,0xb9804d,6)
            beam(p(18*d,-10,z),p(18*d,10,z),3.45,aco,7)
            beam(p(18*d,-10*d,z),p(18*d,10*d,z+44),1.42,ferro,6)
            x,y,_=p(18*d,10,z)
            box(x,y,z,9,6,9,ferro)
            beam((x,y+3,z),(x,y+4,z),1.88,ouro,6)
        if k in (1,5):
            box(*p(0,0,z+3),47,29,4.5,ferro)
            for j in range(5):
                box(*p(j*9.33-18,14.92,z+3),4.41,1,4.5,amarelo)
    for x in [457,493]:
        tubo([(x,252,0),(x,252,107),(x+1,244,133),(x+3,230,142),(x+4,193,149)],
             6.94,0xa67c54,12)
        for z in (14,88,102):
            cylinder(x,252,z,7.76,4,ferro,10)
            ring(x,252,z+3,7.75,.62,ouro)
    for x,y in [(461,255),(499,260),(216,252)]:
        for j in range(12):
            pedra(x+u(-11,11),y+u(-6,6),0,u(2.37,8.94),pick([0x794637,0x9b5c3d,0xb57446]))



def placa():
    # Placa verde com trilhas de cobre, chips e indicadores azuis.
    x,y,z=317,253,184
    box(x,y-7,z,141,15,126,ferro,.034)
    box(x,y+2,z,137,5,121,0x10493c,.034)
    box(x,y+5,z,133,3,117,0x14654d,.034)

    def p(i,j,t=0):
        return x+i,y+7+i*.0204+t,z+j

    def b(i,j,w,h,d,c):
        box(*p(i,j,d*.5),w,d,h,c,.034)

    def trilha(rota,c):
        for a,q in zip(rota,rota[1:]):
            beam(p(*a),p(*q),.54,c,5)
        for a in (rota[0],rota[-1]):
            beam(p(*a),p(*a,1.33),1.13,tint(c,1.19),6)

    for i in [-1,1]:
        for j in [-1,1]:
            beam(p(i*61,j*53),p(i*61,j*53,2),2.91,ouro,8)
            beam(p(i*61,j*53,2),p(i*61,j*53,2.71),1.64,ferro,6)
    for j in range(10):
        v=4*j
        trilha([(-47,42-v),(-27,42-v),(-20,35-v),(31,35-v),(45,21-v),(58,21-v)],
               pick([0x69b88c,0xa5995b,0x479d66]))
    for i in range(9):
        v=i*5
        trilha([(55-v,-2),(55-v,-18),(37-v,-36),(37-v,-49)],0x94bc77)
    for i in range(6):
        v=-56+i*5
        trilha([(v,7),(v-1,-12),(v+11,-24),(v+11,-42)],0x60bf83)
    for dx,dz,w,h in [(-32,21,28,13),(9,11,29,34),(42,33,18,24),
                      (39,-14,17,12),(-24,-21,22,16),(23,-39,28,10)]:
        b(dx,dz,w,h,3.67,preto)
        b(dx,dz,w-3,h-3,4.4,0x283342)
        b(dx+1,dz,w*.51,h*.21,4.61,0x647876)
        for lado in [-1,1]:
            for j in range(6):
                q=dz+h*(j-2.5)/6
                b(dx+lado*(w*.5+.55),q,3.4,1.12,2,0xc5b797)
    for i in range(3):
        dv=1-i*13
        beam(p(-55,dv),p(-55,dv,6),5.14,0x1c3c4a,10)
        beam(p(-55,dv,6),p(-55,dv,9),3.66,0x28b6ff,10)
        ball(*p(-55,dv,9),2.16,1.41,2.44,0xb7ffff,7,4)
    for j in range(11):
        i=-46+j*6.5
        b(i,47,3.3,9,1.61,0xe9b454)
    for j in range(4):
        i=53-j*3.4
        b(i,-36,1.87,20,2.1,0x9cb7a5)
    for i in [-19,3]:
        tubo([p(i,56),(x+i,257,260),(x+i-7,249,271),(x+i-15,197,284)],2.49,ferro,7)


banco()
piso()
basal()
arco()
cerca()
torre()
placa()

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I', b'DWC2', W,H, len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tunel5.mesh').write_bytes(cab+f+s)
print(f'TUNN05 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')

# A caixa só existe entre aceitar a tarefa e recolhê-la. A variante
# compartilha o piso pixel a pixel e mantém a mesma câmera durante a troca.
x,y=706,247
shadow(x+2,y+1,0,21,13,.65)
box(x,y,2,26,15,2,0x342032)
for sinal in [-1,1]:
    for j in range(3):
        box(x,y+sinal*7,5+j*4,26,2,3.8,[0xac5f34,0xd07b39,0xc77032][j])
        box(x+sinal*12,y,5+j*4,2,14,3.8,0x945136)
    box(x,y+sinal*7,15.3,28,2.3,2,0xffba59)
    box(x+sinal*12.8,y,15.3,2.5,15.2,2,0xe19a5c)
    box(x+sinal*9,y,8.5,2.9,17,14,0x304056)
    box(x+sinal*9,y,15.9,3,17,.9,0x62868d)
    for z in [4,13]:
        ball(x+sinal*9,y+8.7,z,.83,.58,.83,0xfcd36e,6,3)
box(x,y+8.15,9.5,9.6,1,5.2,0x4a2d20)
box(x,y+8.91,9.5,6.7,1,2,0xf6cd77)
box(x,y,12,23,12,3,0x653426)
for k in range(62):
    dx=u(-10,10)
    dy=u(-5,5)
    h=max(0,6-.45*abs(dx)-.4*abs(dy))
    ball(x+dx,y+dy,13+h,u(1,3),u(.9,1.9),u(1,2.6),
         pick([0xa86139,0xb77c45,0x653831,0x78422e,0xd49a54]),6,3)
cab=struct.pack('<4s4I',b'DWC2',W,H,len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tunel5-caixa.mesh').write_bytes(cab+f+s)

