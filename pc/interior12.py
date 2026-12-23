"""ROOM12, área 207 • Expresso de Birdramon."""
from interior_comum import *


def atlas(x,y,w,h,s):
    p=fachada(x,y,w,h,152,s)
    quadro(p,.023,[cafe,mel,branco])
    placa(p,.078,.13,.845,.795,1.02,0x85c6c4)
    # A ilha aquarelada, com cume central e rotas a partir da vila.
    centros=[(.5,.49,.23,.28,0x7aa745),(.37,.31,.13,.13,0xb2bf8c),
        (.28,.48,.14,.16,0x5b923c),(.28,.66,.09,.15,0x87a844),
        (.53,.68,.19,.16,0xdaac5b),(.74,.47,.11,.19,0x62954b),
        (.62,.32,.1,.11,0xe1e6d0),(.44,.42,.12,.14,0xac7544)]
    for k,(a,b,c,d,cor) in enumerate(centros):
        for j in range(13):
            r=u(.55,1.13)
            roda(p,a+cos(j*tau/13)*r*c*.81,b+sin(j*tau/13)*r*d*.79,c*.38,d*.34,1.21+k*.28,
                 tint(cor,u(.78,1.10)),8)
        roda(p,a,b,c*.78,d*.8,1.23+k*.28,cor)
    for a,b in [(x,y)for x,y,*_ in centros]:
        percurso(p,[(.49,.61),(a,b)],.41,branco,3.82)
        roda(p,a,b,.029,.028,4,cafe)
        roda(p,a,b,.017,.016,4.3,laca)
    for i in range(3):placa(p,.11,.078,.1+i*.16,.021,1,pinho)
    for a in (.04,.96):
        for b in (.04,.96):roda(p,a,b,.015,.014,2,ouro)


def cabine():
    for a,b,n in [((-9,214),(160,117),10),((160,117),(362,155),13)]:
        p=parede(a,b,296,terra)
        for i in range(n):
            j=i/n
            c=tint(pick([pinho,terra,0x91512a,0xad6634]),.92)
            placa(p,j,0,.966/n,246,.12,c)
            placa(p,j,0,.068/n,246,.14,tint(c,1.46))
            for _ in range(35):
                q=j+u(.1,.88)/n
                z=u(0,229)
                tri(p(q,z,.27),p(q+.04/n,z+3,.27),p(q,z+u(4,25),.27),tint(c,u(.65,1.44)))
        for z,r,c in [(3,3.2,terra),(42,2.3,aco),(45,.62,ouro),(221,3,ferro)]:
            beam(p(0,z,2),p(1,z,2),r,c)
        for j in range(8):
            ball(*p(j/8,42,4),1.24,.84,1.24,prata)
    atlas(16,83,82,76,-24)
    atlas(267,37,66,69,5)
    beam((157,120,0),(157,120,186),3,ferro)
    # Cesto com cordas, arreios e engrenagem de latão.
    for k in range(6):ring(185,131,3+2.1*k,12,.97,mel,18)
    for i in range(3):
        x=178+i*8
        beam((x,129,12),(x+7,128,29),2.5,ouro,8,top=.4)
    for i in range(4):
        x=262+i*12
        cylinder(x,156,0,8,24,ferro,9)
        for z in [5,14,23]:ring(x,156,z,8.1,.8,aco)
    # Poleiro espesso com abraçadeiras e fichas de viagem.
    def q(t,h=0,d=0):return 111+205*t,159+35*t+d,34+h
    beam(q(0),q(1),9.03,prata,22)
    for z,c in [(6.1,branco),(-5,aco)]:beam(q(0,z,4.1),q(1,z,4.1),.92,c)
    for x in [0,.06,.91,1]:
        beam(q(x-.01),q(x+.014),11.3,ferro,16)
        beam(q(x+.011),q(x+.018),11.45,ouro,16)
    for x in (.15,.58,.72):
        a,b,z=q(x)
        box(a,b+6,27,14,1.1,20,creme if x<.7 else 0xb4ce73,.29)
        for i in range(4):box(a,b+6.8,29-i*2,9-i,.61,.68,terra,.29)
        ball(a,b+7,33,.99,.6,.99,laca)
    # Corte à direita da gaiola, além do gatilho do balcão.
    for i in range(4):
        x,y=300+i*17.3,234-i*29
        cylinder(x,y,0,3.25,316,ferro,12)
        beam((x-1,y+1.77,1),(x-1,y+1.77,311),.57,aco)
        for z in [1,64,181]:
            cylinder(x,y,z,4.7,5,aco)
            ring(x,y,z+4.7,4.58,.51,ouro)
    for z in [4,183,251]:beam((299,235,z),(365,129,z),2,aco)
    shadow(264,252,.29,25,10)
    cylinder(264,256,0,17,14,aco,20,top=21)
    cylinder(264,256,14,21,.7,noite,20)
    ring(264,256,15,21,2,prata,24)
    cylinder(264,256,14.9,17,.24,azul,20)


def assoalho():
    pontos=[(-1,214),(159,111),(372,153),(274,281)]
    # Três fachos cruzam pelas frestas da cobertura.
    def cor(x,y):
        v=min(hypot((x-a)/r,(y-b)/s) for a,b,r,s in [(200,185,48,22),(120,250,52,28),(319,159,38,20)])
        return min(1,max(0,(1.26-v)*3.4))
    p=bilinear(pontos)
    placa(p,0,0,1,1,-.9,cafe)
    for j in range(14):
        # Tábuas vão da parede esquerda para as barras de ferro.
        def q(x,y,z):return p((j+y)/14,x,z)
        c=pick([0xac6935,0xa25d34,0xbc7843,0xaf6330])
        for i in range(90):
            x=i/90
            a,b,_=q(x,.5,0)
            cor1=mix(c,0xffd58a,cor(a,b))
            placa(q,x,0,1/90,.95,0,cor1)
            placa(q,x,.03,1/90,.043,.04,tint(cor1,1.33))
        for _ in range(68):
            x,y=u(0,.92),u(.12,.92)
            a,b,_=q(x,y,0)
            cor1=mix(c,0xffd58a,cor(a,b))
            tri(q(x,y,.06),q(x+u(.03,.072),y,.06),q(x+.01,y+.025,.06),tint(cor1,u(.67,1.31)))
        for x in [.055,.75,.96]:
            a,b,z=q(x,.5,.08)
            cylinder(a,b,z,1.66,.3,ferro,9)
            cylinder(a-.18,b-.25,.4,1.31,.24,prata,8)
    # Vão da saída sul e chapa da soleira.
    pts=[(73,226),(149,247),(124,273),(33,248)]
    madeira(bilinear(pts),mel,65)
    beam((67,238,.24),(128,257,.24),1.4,ouro)
    for x in (68,86,104):cylinder(x,238+(x-67)*.31,1.28,1.18,.24,ferro)
    shadow(177,155,.7,82,10,.28)


def montar():
    inicio(207,384,256)
    assoalho()
    cabine()
    salvar("interior12",384,256)


if __name__=="__main__":
    montar()
