"""FRZL06 (93), bifurcação sinalizada entre o bosque e a praia de icebergs."""
from gelo3 import *


def oceano(w,ymax):
    # Água de cobalto e fendas esverdeadas entre as placas de gelo marinho.
    for j in range(-10,ymax+12,4):
        for i in range(-30,w+27,25):
            def q(x,y):return p(x+6*cos(.14*x+.45*y),y+1.37*sin(.18*x+.12*y),-29+.67*sin(.31*y))
            c=mix(0x1f3b66,0x287aa4,.21+.21*sin(j*.06+i*.043)+.54*j/ymax)
            quad(q(i,j),q(i+25,j),q(i+25,j+4),q(i,j+4),tint(c,u(.83,1.11)))
    for _ in range(w*ymax//362):
        x,y=u(-4,w+7),u(-7,ymax+5)
        r=u(3,19)
        tri(p(x-r,y,-27),p(x+r,y+1,-27),p(x+.22*r,y+u(1,2),-26.9),
            pick([0x376387,0x4b7ca0,0x658ab6,0x67aed6,0xa1e1ea]))
    for _ in range(w*ymax//1347):
        x,y=u(2,w),u(-4,ymax+6)
        r=u(4,26)
        aa=[]
        bb=[]
        for i in range(7):
            t=(i+u(-.23,.23))*tau/7
            a,b=x+r*cos(t)*u(.7,1.18),y+.32*r*sin(t)*u(.72,1)
            aa.append(p(a,b+u(1.7,3.6),-26))
            bb.append(p(a,b,-21))
        faixa(aa,bb,0x4d98b9)
        c=pick([0x70aec3,0x9cd6de,0x79b1d0,0xb5deed])
        for i in range(7):
            tri(bb[i-1],bb[i],p(x,y,-20),tint(c,u(.88,1.13)))


def litoral(contorno):
    for a,b in zip(contorno,contorno[1:]):
        n=ceil(hypot(a[0]-b[0],a[1]-b[1])/9)
        ant=[]
        for i in range(n+1):
            x,y=ponto(a,b,i/n)
            d=u(-3,3) if 0<i<n else 0
            perfil=[p(x+d*.4,y-18,-28),p(x+d,y-11,-18),p(x,y-5,-6),p(x,y,-.18)]
            if ant:
                for j,c in enumerate([0x3089a7,0x6bd5e7,0xd6ffff]):
                    quad(ant[j],perfil[j],perfil[j+1],ant[j+1],tint(c,u(.81,1.18)))
            ant=perfil
            if i%4==0:
                tufo(*p(x,y-3,-7),u(6,14),4,3,neve,8)
            if i%7==0:
                cristal(*p(x,y-8,-12),u(7,14),2)


def seta():
    # Região de leitura 81 (x=513..583, y=126..143). Seta oeste com
    # pinheiro na névoa, seta leste com iceberg e linha das ondas.
    x,y=558,117
    sombra=0x192d48
    cylinder(x,y,0,4.23,97,sombra,11)
    cylinder(x,y,.4,8.2,5,ferro,11,6)
    for z in [5,10,32,57,78,87]:ring(x,y,z,4.6,.88,latao,12)
    for lado,h in [(-1,49),(1,74)]:
        def v(dx,dz,k=0):return (x+lado*dx,y+5+k,h+dz)
        for k,c in [(0,ouro),(.85,sombra)]:
            m=2*k
            quad(v(-4,-13+m,k),v(41,-13+m,k),v(41,13-m,k),v(-4,13-m,k),c)
            tri(v(41,-13+m,k),v(55-m,0,k),v(41,13-m,k),c)
        for d in [-8,8]:
            porca(*v(0,d,1.21),1.48,latao)
        if lado==-1:
            for j in range(3):
                tri(v(14+j*1.52,-5+j*4,2),v(31-j*1.52,-5+j*4,2),v(22.5,3+j*3,2),0x6ee2a3)
            for i in range(2):beam(v(9,1-i*8,2),v(17+i*16,1-i*8,2),.92,gelo,6)
        else:
            for a,h1 in [(17,6),(25,9),(32,4)]:
                tri(v(a-7,-4,2),v(a,h1,2),v(a+5,-4,2),celeste)
                tri(v(a-3,h1*.35,3),v(a,h1,3),v(a+2,h1*.35,3),branco)
            beam(v(9,-7,2),v(36,-7,2),.93,0x83daff,6)
        for i in range(5):
            tufo(*v(4+i*8,13),6,2.1,u(1.31,3),neve,8)
    cylinder(x,y,89,9.15,3,sombra,12)
    cylinder(x,y,92,6.2,13,0xffd25c,8)
    for i in range(4):
        a=i*tau/4+.76
        cylinder(x+6.1*cos(a),y+4*sin(a),92,.91,13,marinho,6)
    cylinder(x,y,105,11,7,cobre,12,2)
    tufo(x,y,109,9,5,5)
    shadow(x,y,.5,18,8,.34)


def costa():
    oceano(768,275)
    praia=[(497,-41),(449,13),(427,49),(437,77),(474,86),(505,92),
           (549,108),(585,115),(641,132),(694,165),(759,185),(812,192)]
    placas([(-32,-43)]+praia+[(812,549),(-29,551)],lambda x,y:mix(leito(x,y),0x98c4d4,.76-y/710),14,.7)
    litoral(praia)
    for x,y,s,k in [(422,39,.7,.89),(464,85,.65,.64),(657,135,.82,.54)]:
        agrupamento(x,y,s,-8,k)
    banco([(-38,-44),(348,-37),(253,5),(213,47),(194,86),(202,153),
           (182,206),(133,235),(71,255),(-38,279)],27)
    for x,y,s in [(106,137,1.18),(154,178,1.07),(203,15,.49),(167,71,.47),
                  (83,182,.87),(41,177,.92),(21,220,.79)]:
        arvore(*p(x,y,27)[:2],s,.08,27)
        tufo(*p(x,y,27),25*s,11*s,6*s)
    banco([(265,542),(305,481),(363,420),(449,373),(512,321),(589,299),
           (671,278),(713,259),(803,249),(811,553)],26)
    for x,y,s in [(481,532,.66),(587,522,.87),(653,501,.96),
                  (702,453,.69),(722,388,.78),(775,516,1.14)]:
        arvore(*p(x,y,26)[:2],s,.04,26)
        tufo(*p(x,y,26),27*s,16*s,6*s)
    for x,y,r in [(359,457,18),(557,318,19),(610,307,23),(703,288,31),
                  (58,250,18),(75,248,11),(123,239,14),(173,213,15),(209,53,9)]:
        tufo(x,y,1,r,7,3)
    seta()
    rastro([(-17,421),(137,366),(220,315),(304,239),(337,166),(334,33)])
    rastro([(373,208),(490,197),(632,215),(729,236)],.78)


if __name__=="__main__":
    iniciar(6)
    costa()
    salvar('gelo6',768,512)
