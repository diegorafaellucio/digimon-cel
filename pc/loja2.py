"""Guichê de trocas de ROOM07, área 217. Gerar com python -B pc/loja2.py.
Coordenadas em pixels lógicos do disco, incluindo o patamar da escada 51.
"""
from math import sin, cos, hypot, pi, tau
from pathlib import Path
from random import Random
import struct
import sys

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/"src/maps"))
import scene
from scene import box, tri, quad, cylinder, ring, ball, beam, shadow, tint

W,H=512,256
rng=Random(21707)
u=rng.uniform
escuro,ferro,aco,estanho=0x141d30,0x273449,0x4b6372,0x91acae
ouro,bronze,mel,aceso=0xd1913d,0x85482c,0xffc260,0xfff1ae
tabua,carvalho,tinta,menta=0x9d582f,0x5e372b,0x285256,0x63cdaf


def salvar(nome,w,h):
    f,s=scene._faces,scene._shadows
    nf,ns=len(f)//40,len(s)//24
    assert 0<nf<=500000 and ns<=30000
    (PC/"recursos/mapas"/f"{nome}.mesh").write_bytes(struct.pack("<4s4I",b"DWC2",w,h,nf,ns)+f+s)
    print(f"{nome} {w}x{h}, {nf} faces, {ns} sombras")


def mix(a,b,k):
    k=min(1,max(0,k))
    return sum(round((a>>i&255)*(1-k)+(b>>i&255)*k)<<i for i in (0,8,16))


def tubo(pts,raio,c):
    for a,b in zip(pts,pts[1:]):beam(a,b,raio,c,14)
    for p in pts[1:-1]:ball(*p,raio,raio*.6,raio,c,14,7)


def porca(x,y,z,r=1,c=estanho):
    beam((x,y,z),(x,y+.59*r,z),r,c,6)
    beam((x-r*.45,y+.61*r,z-r*.5),(x+r*.45,y+.61*r,z+r*.5),.12*r,ferro,4)


def piso():
    # Lajotas enceradas, juntas oblíquas e reflexos quentes das luminárias.
    box(247,194,-2,580,183,2.8,escuro)
    def p(i,j,z):
        return (201+i*(30+j*1.7)-j*4.9,118+j*(13+j*.42)-i*(1.56+j*.15),z)
    for j in range(-1,10):
        for i in range(-7,12):
            x,y,_=p(i+.5,j+.5,0)
            l=max(0,1-hypot(x-185,(y-176)*1.5)/135)
            c=tint(mix(0x364553,0x9c9480,l),u(.81,1.17))
            quad(p(i+.01,j+.02,0),p(i+.99,j+.02,0),p(i+.99,j+.98,0),p(i+.01,j+.98,0),c)
            quad(p(i+.01,j+.02,.03),p(i+.99,j+.02,.03),p(i+.99,j+.063,.03),p(i+.01,j+.063,.03),tint(c,1.23))
            tri(p(i+.08,j+.11,.06),p(i+u(.38,.87),j+.11,.06),p(i+.08,j+u(.22,.48),.06),tint(c,1.084))
            for _ in range(8):
                a,b=u(.12,.78),u(.14,.94)
                tri(p(i+a,j+b,.09),p(i+a+u(.02,.18),j+b,.09),p(i+a+.01,j+b-.06,.09),tint(c,u(.82,1.17)))
    # Penumbra junto ao rodapé e à lateral da escadaria.
    for x in range(72,288,21):shadow(x,132,.24,28,11,.38)
    for j in range(9):
        shadow(60,144+13*j,.26,26,21,.48)
        shadow(347+10*j,167+j*4,.26,17,9,.43)
    shadow(144,171,.31,73,34,.23)
    # Tapete oval de atendimento, centrado na posição do segundo NPC.
    for n,(r,d,c) in enumerate([(45,19,escuro),(44,18,carvalho),(42,17,ouro),(40,16,tinta),
                                (35,14,0x579479),(33,13,tinta)]):
        for i in range(40):
            def borda(a):
                return 120+r*cos(a),224+d*sin(a)-.06*r*cos(a),.25+n*.09
            tri((120,224,.25+n*.09),borda(i*tau/40),borda((i+1)*tau/40),c)
    for i in range(11):
        x=92+5.8*i
        y=224-.06*(x-120)
        quad((x-2,y,.85),(x,y-3,.85),(x+2,y,.85),(x,y+3,.85),0x417167)
    # Corte frontal da sala fora das zonas jogáveis.
    for d,z,c in [(6,1.8,ferro),(3,2.9,escuro),(1,4.35,aco)]:
        beam((19,261,z),(534,220,z),d,c,4)


def paredes():
    box(265,111,89,557,24,184,0x414859)
    # Espelho lateral da escadaria até o fundo da sala.
    quad((334,165,-2),(355,165,-2),(512,37,90),(494,26,92),ferro)
    for i in range(36):
        x=i*15
        for j in range(15):
            z=j*12
            k=max(0,1-hypot((x-182)*.91,z-97)/120)
            c=tint(mix(0x2d394a,0xab9672,k),u(.93,1.09))
            box(x,123.7,z,15,.87,12,c)
    for z,h,c in [(8,17,tinta),(16,2,aco),(18,1.7,ouro),(26,14,ferro),(33,2,estanho)]:
        box(171,126,z,249,5,h,c)
    for x in range(48,291,21):porca(x,129,25,1.18)
    # Parede lateral curta: tubulação antiga e quadro ao lado da escada.
    for x,y,X,Y in [(39,271,74,123),(267,123,334,166),(334,166,532,22)]:
        quad((x,y,-1),(X,Y,-1),(X,Y,217),(x,y,217),0x354657)
        for j in range(8):
            a=(x+(X-x)*j/8,y+(Y-y)*j/8,0)
            beam(a,(a[0],a[1],162),.91,0x415462)
        for z,r,c in [(3,4,ferro),(9,1,estanho),(83,2,aco),(87,.9,ouro),(143,6,escuro)]:
            beam((x,y,z),(X,Y,z),r,c,6)
    box(16,207,126,57,212,258,0x151d2a)
    box(44,207,116,8,211,241,ferro)
    box(48,207,112,1.7,211,239,aco)
    box(327,157,108,17,16,219,ferro)
    for x in [319,335]:
        box(x,165,110,1.5,3,224,aco)
    for z in range(9,199,19):porca(328,165, z,1.45)
    # Passagem aberta do balcão. Sem avançar sobre a posição (158,147).
    box(164,126,36,202,12,7,carvalho)
    for i in range(3):
        box(165,122.5+i*4,39,203,3.86,2.6,tint(tabua,u(.91,1.1)))
    box(165,133,38,204,2.7,5.7,tabua)
    box(165,134.51,39.7,205,1,1.2,0xe69e4b)
    for x in [86,128,200,238]:
        box(x,127,29,4,8,8,bronze)
        porca(x,131,30,1.08,ouro)


def guiche():
    # Painel perfurado e boca de entrega em arco.
    box(163,125,66,52,2,60,ferro)
    box(163,126.2,67,48.5,1.8,57,bronze)
    box(163,127.4,67,45.9,.94,54,0xc0773e)
    for i in range(4):
        for j in range(5-i%2):
            x=148.5+7.26*j+i%2*3.63
            z=89-5.95*i
            beam((x,128,z),(x,129,z),2.61,ouro,12)
            beam((x,129,z),(x,129.4,z),1.88,escuro,12)
    for x in [142,184]:
        for z in [45,67,90]:porca(x,128,z,.94)
    for i,(r,y,c) in enumerate([(19,128,carvalho),(17.5,128.8,ouro),(16,129.4,0x171727)]):
        box(163,y,48,r*2,1,14,c)
        for j in range(24):
            def p(a):return 163+r*cos(a),y+.5,54+.77*r*sin(a)
            tri((163,y+.5,54),p(j*pi/24),p((j+1)*pi/24),c)
    box(163,131,41,33,5,2,carvalho)
    for i in range(6):
        tube_x=150+4.89*i
        box(tube_x,131,42,2.81,3,.47,ouro)


def aviso(x,z,r,ang,c):
    def p(a,b,t):
        return (x+r*(a*cos(ang)+b*sin(ang)),125.3+t,z+r*(b*cos(ang)-a*sin(ang)))
    def placa(a,b,d,e,t,cor):
        quad(p(a,b,t),p(d,b,t),p(d,e,t),p(a,e,t),cor)
    placa(-19,-14,19,14,0,carvalho)
    placa(-18,-13,18,13,.14,c)
    placa(-15,6,15,10,.4,bronze)
    for i in range(4):
        for j in range(3):
            k=-14+j*6.4
            placa(k,3-i*3.9,k+u(3.2,5.4),3.91-i*3.9,.47,0x946345)
    for i in range(4):
        a=i*tau/4
        v=9+3.3*cos(a)
        w=-3+3.3*sin(a)
        ball(*p(v,w,.61),2.1*r,.37,2.1*r,0xae5130)
    for a in [-16,16]:porca(*p(a,11,.85),r*.92,ferro)


def pendente(x,y,z,r):
    beam((x,y,z+16),(x,y,z+95),1.01,escuro)
    cylinder(x,y,z+6,r*.24,11,ferro,14)
    cylinder(x,y,z+14,r*.26,1.8,ouro,14)
    ball(x,y,z-9,r*.43,r*.29,r*.62,aceso,18,9)
    ball(x-1,y+2,z-11,r*.36,r*.24,r*.47,0xffffdc,14,8)
    ring(x,y,z-6,r*.43,.62,mel)
    ring(x,y,z-4,r*.73,.45,mel)
    beam((x-r*.09,y+r*.29,z-7),(x-r*.13,y+r*.31,z-14),1.19,aceso,8)
    cylinder(x,y,z,r,9,tinta,20,r*.27)
    ring(x,y,z,r,1.05,ouro)
    ring(x,y,z+1.7,r*.89,.52,0x79a381)
    beam((x-r*.16,y+r*.2,z-6),(x-r*.05,y+r*.2,z-11),1.3,0xfff7de,8)


def condutos():
    tubo([(45,148,162),(93,144,162),(224,144,150),(317,144,150)],7.5,aco)
    tubo([(273,135,215),(273,135,94),(283,141,85),(309,149,81),(309,149,33)],4.3,bronze)
    for x in [93,126,204,253,287]:
        z=162-max(0,min(12,(x-93)*.0916))
        beam((x,144,z),(x+5,144,z),9,ferro,14)
        beam((x+1,144,z),(x+2,144,z),9.27,ouro,14)
    for i in range(4):
        x=285+7*i
        y=144+3.65*i
        tubo([(x,y,36),(x,y,92),(x+1,y,100),(x+4,y,101),(x+5,y,91),(x+5,y,35)],3.2,0x84623c)
        for z in [43,87]:cylinder(x,y,z,3.73,2,ferro,10)
    for i in range(5):
        box(291,151,11+i*3.48,18,1.49,1.71,escuro,.4)
    pendente(181,159,150,13)
    pendente(217,166,143,17)
    tube=[(147,172,234),(158,166,184),(173,166,169),(191,166,172),(202,166,187),(209,166,229)]
    tubo(tube,1.12,escuro)


def escada():
    # Os centros 51 formam uma diagonal no primeiro patamar. As alturas
    # dos degraus aumentam a partir do rebordo imediatamente acima dela.
    def p(t,i,z):
        return 352+77*t+21*i,163+31*t-4*i,z
    for i in range(9):
        z=i*18
        c=tint(0x525e68,u(.91,1.06))
        quad(p(0,i,z),p(1,i,z),p(1,i,z+18),p(0,i,z+18),ferro)
        quad(p(0,i,z+18),p(1,i,z+18),p(1,i+1,z+18),p(0,i+1,z+18),c)
        quad(p(1,i,-1),p(1,i+1,-1),p(1,i+1,z+18),p(1,i,z+18),0x1a2638)
        quad(p(0,i,-1),p(0,i+1,-1),p(0,i+1,z+18),p(0,i,z+18),ferro)
        for t in (.15,.5,.85):
            x,y,h=p(t,i,z+10)
            porca(x,y+.61,h,1.26,aco)
        beam(p(0,i,z+17),p(1,i,z+17),1.3,estanho,5)
        for t in (.05,.85):
            quad(p(t,i,z+18.1),p(t+.09,i,z+18.1),p(t+.09,i+.22,z+18.1),p(t,i+.22,z+18.1),ouro)
        for k in range(3):
            beam(p(.17,i+.26+.23*k,z+18.33),p(.82,i+.26+.23*k,z+18.33),.43,ferro,4)
    # Soleira da transição. A inclinação segue o gatilho, não a parede.
    for i in range(2):
        a=(327+i*3,175-i*2,.23)
        b=(381+i*3,216-i*2,.23)
        beam(a,b,.51,ouro,5)
    for i in range(5):
        x=350+i*8.9
        y=183+i*5.63
        tri((x-4,y,.13),(x+1,y+3,.13),(x+3,y-1,.13),mel)


if __name__=="__main__":
    piso()
    paredes()
    guiche()
    aviso(112,105,1.18,-.40,0xe4c17b)
    aviso(214,84,.79,.1,0xe6c888)
    aviso(238,101,.42,-.14,0xf3d697)
    condutos()
    escada()
    salvar("loja2",W,H)

