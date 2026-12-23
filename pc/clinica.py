"""Clínica de Centarumon. ROOM04, área 213. Gerar com python -B pc/clinica.py.

O apoio dos pés corresponde ao piso quadriculado do mapa. A porta a leste,
o biombo e o terminal da plataforma seguem as zonas de colisão da clínica.
"""
from math import sin, cos, pi, tau, hypot
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / 'src' / 'maps'))
import scene
from scene import beam, ball, cylinder, ring, box, shadow, tri, quad, tint
from arvores import _tuft

W, H = 512,512
rng=Random(21304)
u,pick=rng.uniform,rng.choice
ink=0x192e42
deep=0x254652
steel=0x637e88
blue=0x38758a
silver=0x9cb7bc
white=0xfff6dc
ivory=0xe0e3d2
cool=0xc0dbd7
gold=0xe09c45
teal=0x229187
mint=0x54ffcf
red=0xe54a43
screen=0x123343


def cap(x,y,z,w,d,h,r,c):
    """Bloco de bordas chanfradas, com uma tampa iluminada."""
    r=min(w*.49,d*.75,r)
    def perfil(k,t):
        q=w*.5-k
        b=d*.5-.6*k
        a=min(q,b/.6,r)*.73
        return [(x+i,y+j,z+t) for i,j in ((-q+a,-b),(q-a,-b),(q,-b+.6*a),
                (q,b-.6*a),(q-a,b),(-q+a,b),(-q,b-.6*a),(-q,-b+.6*a))]
    ant=perfil(0,0)
    for k,t,cor in ((0,h-min(h*.42,r*.67),c),(r*.43,h,tint(c,1.08))):
        nova=perfil(k,t)
        for j in range(8):
            quad(ant[j-1],ant[j],nova[j],nova[j-1],cor)
        ant=nova
    for j in range(1,7):
        tri(ant[0],ant[j],ant[j+1],tint(c,1.02))


def cabo(pts,r,c):
    for a,b in zip(pts,pts[1:]):
        beam(a,b,r,c,12)
        ball(*b,r,.60*r,r,c,10,5)


def cruz(x,y,z,r,c):
    box(x,y,z,2*r,.88,r*.62,c)
    box(x,y+.04,z,r*.62,.88,2*r,c)


def parafuso(x,y,z,r=1):
    ball(x,y,z,r,r*.64,r,steel,7,4)
    beam((x-r*.55,y+.59*r,z-r*.29),(x+r*.55,y+.59*r,z+r*.29),.17,ink,4)


def luz(x,y,z,c=mint,r=1.4):
    ball(x,y,z,r*1.36,r*.68,r*1.36,deep,9,5)
    ball(x,y+r*.22,z,r,r*.71,r,c,9,5)
    ball(x-.26*r,y+r*.66,z+.28*r,.35*r,.23*r,.35*r,white,6,3)


# Piso contínuo. Fiadas em perspectiva e cunhas iluminadas como no TFS.
box(256,263,-2,580,558,3,0x778e94)
def piso(i,y,z):
    return 255+(i-7)*(28.3+(y-157)*.044),y,z


y=153
while y<537:
    h=17.1+(y-153)*.051
    for i in range(-3,18):
        e=.0175
        a,b,c,d=piso(i+e,y+.49,0),piso(i+1-e,y+.49,0),piso(i+1-e,y+h-.49,0),piso(i+e,y+h-.49,0)
        x=a[0]
        k=1.-.09*(abs(x-239)/234)**2+.045*sin(.035*y+.008*x)
        cor=tint(pick([0xd1e1d9,0xdae8df,0xd1dfda,0xd8e2d6,0xd5e1dd]),k)
        quad(a,b,c,d,cor)
        quad(a,b,piso(i+1-e,y+.96,.12),piso(i+e,y+.96,.12),tint(cor,1.13))
        quad(a,d,piso(i+.039,y+h-.49,.13),piso(i+.039,y+.49,.13),tint(cor,1.08))
        tri(piso(i+.10,y+h*.21,.05),piso(i+.65,y+h*.21,.05),
            piso(i+.12,y+h*.68,.05),tint(cor,1.035))
    y+=h

# A parede ao fundo, as duas laterais e o vão de saída à direita.
box(256,146,112,395,18,228,ivory)
for i in range(2,14):
    box(16+i*32,155.15,104,31.78,1,207,tint(0xe4e7dc,u(.975,1.015)))
for z,h,d,c in ((4,8,2,deep),(8,1.6,3,steel),(14,9,1.9,teal),
                (19,1.3,2,gold),(148,4,3,silver),(153,3,4,teal),
                (178,6,5,steel),(182,2,5,white)):
    box(255,156,z,391,d,h,c)
for i in range(7):
    for z in [4,151]:
        parafuso(87+i*56,158,z,1.22)


def parede(x,y,b,t):
    def p(k,z,d=0):
        return x+(b-x)*k+d*(1 if x<b or x<256 else -1),y+(t-y)*k,z
    quad(p(0,-2),p(1,-2),p(1,224),p(0,224),cool)
    for z,r,c in ((3,3,deep),(8,1,silver),(14,6,teal),(19,1,gold),
                  (154,3,teal),(182,2,white)):
        beam(p(0,z),p(1,z),r,c,6)


# Ombreiras externas do recorte da sala.
box(21,122,116,81,53,235,0x435c6b)
box(481,119,116,67,60,235,0x435c6b)
parede(60,155,-24,465)
parede(447,155,480,187)
parede(503,254,540,459)
# Estrutura da porta. A faixa de piso livre vai de x=425 a x=493.
quad((470,150,-.21),(545,150,-.21),(545,272,-.21),(503,272,-.21),0x5d8085)
for x,y in ((479,188),(507,253)):
    cap(x,y,0,13,11,137,4,deep)
    cap(x-2,y+2,3,9,8,131,3,silver)
    box(x-6,y+4,64,2.3,3,105,0x74ffdd)
    for z in [19,103,128]:
        box(x-2,y+1,z,14,12,4,steel)
for i in range(3):
    x=469+i*8
    for d in (-1,1):
        beam((x-4,217+d*5,.22),(x+1,217,.22),.99,teal,6)
# Relógio redondo visto de viés na parede lateral.
def ponto(t,r,d):
    return 48-.56*r*sin(t)+.828*d,220+.496*r*sin(t)+.336*d,133+r*cos(t)


beam((35,215,133),ponto(0,0,0),5.2,deep,12)
for d,c,r in ((-4,deep,17),(0,steel,16),(2,white,14)):
    beam(ponto(0,0,d),ponto(0,0,d+2.01),r,c,28)
for i in range(12):
    ball(*ponto(i*tau/12,11.9,4.4),.82,.5,.82,ink,6,3)
for ang,r in ((-.7,7),(1.89,11)):
    beam(ponto(0,0,4.7),ponto(ang,r,4.7),.89,ink,6)
ball(*ponto(0,0,5.3),1.53,.93,1.53,red,8,5)


# Cartazes impressos, com quadros de dados e traçados esquemáticos.
def cartaz(x,z,w,h,cor,tipo):
    y=157
    box(x,y,z,w+2,1,h+2,tint(cor,.66))
    box(x,y+1,z,w,1,h,white)
    box(x,y+2,z+h*.5-5,w-2,.72,8,cor)
    cruz(x-w*.5+5,y+2.6,z+h*.5-5,2.5,white)
    box(x+3,y+2.6,z+h*.5-5,w-18,.62,1.71,white)
    for i in range(4):
        dx=(-1 if i%2 else 1)*(w*.5-1.5)
        dz=(-1 if i<2 else 1)*(h*.5-1.5)
        parafuso(x+dx,y+2,z+dz,.62)
    if tipo==1:
        for i in range(8):
            v=4+i*1.42+5*sin(i)
            box(x-14+i*4,y+2,z+4+v*.5,2.6,1,v,teal)
        box(x,y+2,z+3,34,.88,.9,steel)
    elif tipo==2:
        pts=[]
        for i,v in enumerate([0,2,-2,4,2,2,17,-7,0,4,2,3,2]):
            pts.append((x-22+i*3.62,y+2,z+10+v))
        for a,b in zip(pts,pts[1:]):
            beam(a,b,.86,red,6)
    for i in range(round((h-(37 if tipo else 14))/4.1)):
        altura=z-h*.5+4+i*4
        box(x-w/2+4,y+2,altura,2.37,.63,2,cor)
        l=u(.53,.98)*(w-11)
        box(x-w/2+7+l*.5,y+2,altura,l,.6,1.16,tint(steel,u(.67,1.1)))


for par in [(174,82,47,64,0xd49c38,0),(232,87,42,59,0x299b8c,1),
            (306,84,54,78,0xc94f49,2),(369,79,38,50,0x7169ae,0)]:
    cartaz(*par)
# Luminárias tubulares altas com moldura esmaltada.
for x in (105,253,401):
    cap(x,160,162,102,9,10,3,steel)
    box(x,165.1,167,94,2,6,0xfffdcc)
    for i in (-1,1):box(x+46*i,165,167,2,3,7,silver)


def banco(x,y):
    shadow(x,y,.16,18,9,.47)
    for i in range(5):
        a=i*tau/5
        p=x+13*cos(a),y+7.8*sin(a)
        beam((x,y,6),(*p,2.9),1.82,silver,7,1.07)
        ball(*p,1.25,1.82,1.35,1.78,ink,6,4)
    cylinder(x,y,2,2.11,21,steel)
    cylinder(x,y,3,3.13,7,deep)
    cylinder(x,y,18,7,3,deep)
    cylinder(x,y,20,14,4,ink,18,16)
    ring(x,y,24,15.5,1,silver)
    ball(x,y,25,16,9.6,4.1,0x31435a,18,6)


banco(211,172)
banco(262,172)
# Sofá vermelho escuro com três assentos de vinil.
shadow(355,170,.04,66,13,.47)
for x in (311,397):
    for y in (161,175): cylinder(x,y,.2,2.3,10,deep)
cap(354,169,8,102,19,5,4,0x6a3532)
for i in range(3):
    x=321+i*33
    cap(x,163,13,32,11,32,5,0xa84d3e)
    cap(x,170,11,32,18,9,4,0xc36046)
    beam((x-13,179,17),(x+13,179,17),.72,0xfc9960)
    for d in (-1,1):
        ball(x+7*d,168.66,32,1.19,.63,1.24,0x723432,7,4)
for x in (305,404):cap(x,170,10,5,19,17,2,0x944438)
# Cesto.
shadow(428,166,.04,17,8,.54)
cap(428,166,0,22,13,25,3,blue)
cap(428,166,25,25,14,3,2,steel)
cap(428,166,28,22,12,8,3,ivory)
box(428,172,32,16,1,4,deep)
cruz(428,173,15,4,cool)
# Fícus e seu vaso esmaltado.
shadow(95,170,.12,22,12,.56)
cylinder(95,170,0,12,18,0x345d80,16,16)
ring(95,170,18,15.9,1.8,gold)
cylinder(95,170,17,14,1.7,0x513d30)
for x,y,z,r in [(85,169,58,16),(104,169,83,14),(88,172,96,14)]:
    p=(95,170,18);q=(97,171,46);s=(x,y,z)
    beam(p,q,1.97,0x885135,8,1.3)
    beam(q,s,1.44,0x885135,8,.86)
    for i in range(8):
        a=i*2.4
        _tuft(x+r*.55*cos(a),y+.36*r*sin(a),z+u(-6,6),r*.6,r*.43,r*.65,
              pick([0x679c42,0x90b640,0x328657,0x407d43]),.67)

# Biombos sanfonados: pregas verticais e estrutura cromada sobre rodízios.
def biombo(x,y,a,b):
    def p(t,z,d=0):
        return x+(a-x)*t,y+(b-y)*t+d,z*.63
    for k in (0,1):
        fe=p(k,3)
        beam(p(k,2),p(k,101),1.65,steel,9)
        beam(p(k,100),p(k,102),2.1,silver,10)
        beam(p(k,4,-7),p(k,4,7),1.43,steel)
        for dy in (-7,7):
            ball(*p(k,1.8,dy),2.2,1.39,2.14,ink,8,4)
            shadow(fe[0],fe[1]+dy,.11,5,2,.4)
    for z in (12,101):
        beam(p(0,z),p(1,z),1.6,silver,10)
    ant=None
    for i in range(53):
        t=.023+.954*i/52
        d=sin(i*pi*.5)*1.38
        r=1.16*cos(i*pi*.5)
        pts=[p(t,z+r*.43,d) for z in (15,17,24,83,89,92)]
        if ant:
            k=.98+.137*sin(i*pi*.5+1)
            for j,c in enumerate([0x9ad0ae,0x329774,0x54ad83,0x329774,0xa6d7bc]):
                quad(ant[j],pts[j],pts[j+1],ant[j+1],tint(c,k))
        # Pequena cruz de identificação costurada em cada prega.
            f=1 if 25<=i<=28 else 0
            if 22<=i<=31:
                a0,b0=(33,74) if f else (47,60)
                l=(i-1)/52*.954+.023
                e=sin((i-1)*pi*.5)*1.38+.32
                quad(p(l,a0,e),p(t,a0,d+.32),p(t,b0,d+.32),p(l,b0,e),tint(white,k))
        if i%4==0:
            beam(pts[-1],p(t,102),.76,deep,6)
            ball(*p(t,101),1.8,1.46,2.2,steel,7,3)
        ant=pts


biombo(166,286,267,284)
biombo(272,284,374,286)
biombo(379,286,477,284)


# Carrinho com frascos, bandeja inox e pinças.
def pote(x,y,z,r,c):
    cylinder(x,y,z,r,r*1.63,c,10)
    cylinder(x,y,z+r*1.63,r,.83,c,10,r*.68)
    cylinder(x,y,z+r*1.63+.83,r*.76,.56*r,white,9)
    cylinder(x,y,z+.4*r,1.04*r,r,ivory,10)
    box(x,y+.65*r,z+r,1.2*r,.3,.37*r,red)


def carrinho():
    shadow(422,339,.1,28,15,.45)
    for dx in (-17,17):
        for dy in (-9,9):
            ball(422+dx,339+dy,2.3,2.95,1.9,2.63,ink,8,4)
            cylinder(422+dx,339+dy,3,1.32,45,silver,9)
        beam((422+dx,330,47),(422+dx,348,47),1.4,steel)
    for z in (10,28,44):
        cap(422,339,z,39,21,3,2,steel)
        cap(422,339,z+3,36,18,.55,2,cool)
        box(422,349,z+3,39,1,3,silver)
    for i in range(4):
        pote(411+7*i,334,47.5,2.9,pick([blue,0x8a4829,0x9d6935]))
        pote(412+7*i,342,13.5,3.1,teal)
    for x in (415,421,427):
        beam((x,338,48.1),(x+4,346,48.1),.69,steel,7)
        beam((x+1,338,48.1),(x+4,346,48.1),.68,deep,7)


carrinho()
banco(437,384)
# Armário e gavetas de remédios na lateral direita.
shadow(480,338,.12,39,22,.44)
cap(481,331,0,56,59,97,3,deep)
for x in (467,494):
    cap(x,361,7,26,3,89,1.2,silver)
    for i in range(5):
        z=10+18*i
        box(x,363,z+9,24,2,16,ivory)
        box(x,364,z+11,13,1,8,cool)
        box(x,365,z+11,9,1,2,blue)
        beam((x-6,365,z+5),(x+6,365,z+5),.92,steel,8)
for x in (468,492):
    cap(x,327,97,21,22,16,1,0xb58c5b)
    box(x,327,113,4,21,.63,white)
    box(x,338,104,14,1,7,cool)
    box(x,339,104,9,.64,1.92,steel)


def ecg(x,y,z,w,h):
    box(x,y,z,w+6,4,h+6,steel)
    box(x,y+2.4,z,w+4,2,h+4,ink)
    box(x,y+3.6,z,w,.8,h,screen)
    for i in range(1,6):
        box(x+w*(i/6-.5),y+4.17,z,.33,.11,h,0x205265)
        box(x,y+4.17,z+h*(i/6-.5),w,.11,.33,0x205265)
    pts=[]
    vs=[0,0,.1,0,-.19,.68,-.52,.12,.08,0,.10,0,-.22,.82,-.38,.1,.05,0,0]
    for i,v in enumerate(vs):
        pts.append((x+(.91*w)*(i/(len(vs)-1)-.5),y+4.53,z+h*(.35*v+.05)))
    for a,b in zip(pts,pts[1:]):beam(a,b,.63,mint,6)
    for i in range(4):
        box(x-w*.34+i*w*.19,y+4.34,z-h*.39,.134*w,.4,1.18,red if i==2 else teal)


# Estação de trabalho junto ao prontuário.
shadow(480,442,.1,42,79,.48)
for x in (449,506):
    for y in (400,505):
        cylinder(x,y,0,3,58,steel)
cap(479,452,54,73,121,4,2,deep)
cap(479,452,58,74,122,3,2,0xc3bc9c)
cap(490,410,61,28,13,3,2,steel)
box(490,410,76,6,4,24,deep)
ecg(488,410,98,39,29)
cap(490,446,61,38,13,1,2,steel)
for i in range(10):
    for j in range(4):
        box(474.5+3.38*i,442+2.6*j,62.6,2.88,2.12,1,ivory)
# Ficha com presilha, rubrica e caneta.
cap(462,467,61,25,24,1,1,deep)
box(462,467,62.2,23,22,.69,white)
box(462,457,63,9,2,1,silver)
for i in range(6):
    l=u(8,17)
    box(453+l/2,460+i*2,62.72,l,.66,.2,steel)
box(466,474,62.9,8,.99,.12,blue,.31)
beam((478,460,63),(482,474,63),1.15,blue,7)
beam((482,474,63),(483,476,63),1.15,gold,7,.06)
for x in (449,508):
    for y in (398,507):parafuso(x,y,61.3)
# Pilha de livros.
for i,c in enumerate((blue,red,deep)):
    cap(493,486,61+6*i,27,18,6,1,c)
    box(494,495,64+6*i,22,.68,4,ivory)
    box(490,496,64+6*i,5,.28,1,gold)
cylinder(457,410,61,5,9,teal,14)
cylinder(457,410,70,4.33,.3,0x5a3229,14)
beam((462,410,65),(464,410,65),3,ivory,8)


# A plataforma é rasa para não bloquear a passagem. A consola possui um
# volume próprio dentro da ilha de colisão de x=276..352, y=409..447.
def plataforma():
    x,y=214,429
    shadow(x,y,.1,95,61,.64)
    for z,r,c in ((.26,88,deep),(.47,85,silver),(.68,81,ivory),(.89,76,ink),
                  (1.1,71,deep),(1.31,69,teal),(1.52,67,0xadd6c4)):
        cylinder(x,y,z,r,.20,c,96)
    for k in range(9):
        ring(x,y,1.81,7+k*7.1,.53,0x81afa1,60)
    for i in range(12):
        a=tau*i/12
        def p(r,t):
            return x+r*cos(a+t),y+.6*r*sin(a+t),1.23
        for j in range(6):
            k=j*.058-.175
            quad(p(72,k),p(74,k),p(74,k+.058),p(72,k+.058),mint if i%3 else gold)
        cylinder(*p(82,0),1.45,.32,steel,8)
    cap(318,428,0,42,26,7,3,deep)
    cap(318,427,7,36,22,34,4,silver)
    cap(318,426,41,39,25,5,3,deep)
    cap(318,426,46,38,24,3,2,ivory)
    ecg(318,427,55,28,11)
    for i in range(6):
        box(318,438.3,13+i*3,23,.76,1.16,steel)
    for i,c in enumerate((red,gold,teal,blue)):
        cylinder(306+i*8,434,49,3,1,steel,12)
        cylinder(306+i*8,434,50,2.15,1,c,10)
        luz(306+i*8,439,43,c,1.1)
    for y in (422,432):
        beam((288,y,3),(308,y,3),3,steel,10)


plataforma()

# Módulo de tratamento ligado ao disco por quatro condutos metálicos.
shadow(70,418,.04,70,115,.54)
cap(19,474,0,85,129,91,4,deep)
cap(25,473,7,77,131,86,5,steel)
cap(16,468,92,93,116,11,5,ink)
for i in range(3):
    x=12+i*19
    cap(x,479,103,16,56,3,1,steel)
    for j in range(11):
        box(x,459+j*4.3,106.4,12.3,2.2,.73,ink)
    cabo([(x,428,102),(x,428,119),(x-14,428,130),(-36,428,130)],7,steel)
    cylinder(x,428,103,9,5,silver)
for y in (393,414,446,466):
    cabo([(52,y,26),(91,y,26),(108,y,15),(119,429+(y-429)*.48,9),(143,429+(y-429)*.48,2.6)],6,silver)
    beam((71,y,26),(79,y,26),7.19,deep,12)
    beam((82,y,26),(84,y,26),6.7,steel,12)
cap(125,429,0,22,42,26,2,deep)
cap(125,429,26,23,44,5,3,silver)
for i in (0,1):
    y=406+i*48
    beam((63,y,68),(99,y,68),10,0xc19341,16,4)
    ball(98,y,68,7,4,7,0xf2b43e,12,7)
    beam((70,y,68),(75,y,68),9.82,gold,16)
    cylinder(88,y+22,26,5,31,steel)
    cylinder(88,y+22,57,6,5,ink)
    ball(88,y+22,65,6.72,4.21,7,mint if not i else red,9,5)
cap(39,491,40,52,51,49,4,cool)
ecg(38,516,69,34,27)
for x in [23,36,49]:
    luz(x,517,41,gold,2)

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I',b'DWC2',W,H,len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'clinica.mesh').write_bytes(cab+f+s)
print(f'ROOM04 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')

