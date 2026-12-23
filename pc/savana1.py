"""GIAS01, caminho da Feira na Grande Savana. Gerar com python -B pc/savana1.py.

As saídas 51, 110 e 111 ficam a oeste, ao sul e ao norte. As três posições
de encontro do disco são comuns aos turnos diurno e noturno. A copa sobre
a trilha oeste é recuada para dar visibilidade à chegada da feira.
"""
from math import sin, cos, hypot, pi, tau
from random import Random

from savana5 import acacia, pedra, relva
from loja2 import (salvar, tubo, porca, escuro, ferro, aco, estanho,
                   ouro, bronze, mel)
from scene import box, quad, tri, beam, ball, shadow, tint, cylinder, ring
from gramado import flowers

W,H=640,768
rng=Random(7001304)
u,pick=rng.uniform,rng.choice
arenito=[0xb06e40,0xbf743c,0xc48247,0xc57c46,0xc98851,0xac683c]
ocre=0xd69659
amarelo=0xffcb39


def trilha(x,y):
    # Clareiras de terra na savana com uma bifurcação junto ao segundo NPC.
    def trecho(a,b,r):
        ax,ay=a
        dx,dy=b[0]-ax,b[1]-ay
        f=max(0,min(1,((x-ax)*dx+(y-ay)*dy)/(dx*dx+dy*dy)))
        return max(0,1-hypot(x-ax-f*dx,y-ay-f*dy)/r)
    def curva(pontos,r):
        return max(trecho(a,b,r) for a,b in zip(pontos,pontos[1:]))
    principal=curva([(357,785),(320,666),(359,553),(268,417),
                     (251,292),(316,164),(433,62),(415,-4)],75)
    oeste=curva([(-30,137),(63,146),(169,139),(312,166)],44)
    desvio=curva([(-8,490),(74,473),(195,433),(270,417)],75)
    k=max(.67*principal,.84*oeste,.54*desvio,
          .49*trecho((63,293),(190,258),58),.45*trecho((468,65),(566,53),48))
    textura=.083*sin(.044*x+.015*y)+.094*sin(.052*y-.032*x)+.054*cos(.141*y-.083*x)
    return min(1,max(0,k+textura))


def macico(x,y,rx,ry,h,c=None):
    # A rocha é cortada por duas camadas de sedimento que acompanham a
    # inclinação do topo. As arestas ao sol têm veios de pedra clara.
    c=c or pick(arenito)
    a=u(-.32,.32)
    n=rng.randint(8,12)
    pontos=[]
    for j in range(n):
        t=tau*(j+u(-.25,.25))/n
        r=u(.88,1.06)/(abs(cos(t))**4+abs(sin(t))**4)**.25
        px,py=r*cos(t),r*sin(t)
        pontos.append(((px*cos(a)-py*sin(a))*rx,(px*sin(a)+py*cos(a))*ry,u(-.1,.1)))
    dx,dy=rx*u(-.13,.13),ry*u(-.19,.19)
    camada=u(.32,.61)
    ant=[]
    for k,(z,f,l) in enumerate([(-.22,.96,.59),(.14,1,.72),(camada,.97,.86),
                                 (camada+.045,.91,.62),(camada+.065,.97,.94),
                                 (.79,.94,.95),(.93,.83,1.12),(.98,.68,1.26)]):
        atual=[(x+px*f+dx*z,y+py*f+dy*z,(z+a)*h) for px,py,a in pontos]
        if ant:
            for j in range(n):
                a,b,d,e=ant[j-1],ant[j],atual[j],atual[j-1]
                cor=tint(c,u(.9,1.1)*l)
                tri(a,b,d,cor)
                tri(a,d,e,tint(cor,u(.89,1.09)))
                if k==6 and rng.random()<.6:
                    v0=tuple(.8*m+.2*p for m,p in zip(e,a))
                    v1=tuple(.88*m+.12*p for m,p in zip(d,b))
                    v2=tuple(.27*m+.73*p for m,p in zip(d,b))
                    tri((v0[0],v0[1],v0[2]+.13),(v1[0],v1[1],v1[2]+.13),
                        (v2[0],v2[1],v2[2]+.13),tint(c,1.36))
        ant=atual
    # As linhas de fratura se apoiam no plano de cada face, sem ficarem
    # suspensas acima de uma camada inclinada.
    veio=Random(round(x*7771+y*311+rx))
    for j in range(n):
        a,b,d=ant[j],(x+dx,y+dy,h*1.07),ant[j-1]
        cor=tint(c,u(1.1,1.32))
        tri(a,b,d,cor)
        def ponto(t,k):
            px,py,pz=(a[s]*(1-t-k)+b[s]*t+d[s]*k for s in range(3))
            return px,py,pz+.24
        if veio.random()<.31:
            s=veio.uniform(.21,.67)
            f=veio.uniform(.19,.49)
            quad(ponto(0,s),ponto(0,s+.087),ponto(f,s*.43+.05),
                 ponto(f,s*.43),tint(c,.57))
            tri(ponto(f,s*.43+.05),ponto(f,s*.43),
                ponto(f+.16,s*.23),tint(c,.71))
            tri(ponto(f,s*.43+.09),ponto(0,s+.087),ponto(0,s+.14),tint(c,1.56))
        elif veio.random()<.44:
            for _ in range(veio.randint(2,4)):
                t=veio.uniform(.06,.51)
                k=veio.uniform(.09,.29)
                tri(ponto(t,k),ponto(t+.11,k),ponto(t+.09,k+.08),
                    tint(c,veio.choice((.65,.83,1.49,1.56))))
    shadow(x+rx*.08,y,.21,rx*1.32,ry*1.3,.44)


def brita(x,y,r):
    pedra(x,y,.03,r,r*.65,r*u(.61,1.14),pick(arenito))
    shadow(x+1.21,y,.22,r*1.34,r*.68,.4)
    for _ in range(4):
        dx=u(-1.4,1.4)*r
        dy=u(.38,1.03)*r
        v=u(.054,.19)*r
        pedra(x+dx,y+dy,.04,1.27*v,.7*v,.84*v,pick(arenito))


def barra(x,y,z,x2,y2,z2,r):
    # Vergalhão que sai da rocha, com seção de metal oxidada.
    beam((x,y,z),(x2,y2,z2),r,ferro,9)
    for k in (.31,.81):
        def p(f):
            return x+(x2-x)*f,y+(y2-y)*f,z+(z2-z)*f
        beam(p(k),p(k+.072),r*1.13,bronze,8)
    beam(p(.97),p(1.004),r*.82,aco,8)


def paredes():
    # Faixa de arenito a nordeste e separação entre os três caminhos.
    for i in range(3):
        for x in range(-4,255,44):
            y=63-43*i+12*cos((x-120)*.034)-max(0,x-171)*.61
            macico(x,y,u(21,42),u(16,25),u(32,63))
    macico(244,5,27,25,39)
    macico(264,-7,13,26,35)
    for i in range(3):
        for y in range(-6,152,34):
            macico(597+58*i+u(-5,18),y,u(24,37),u(18,29),u(35,79))
    macico(546,8,26,26,41)
    # Dobras da encosta a leste, interrupção do afloramento em y=457.
    for j in range(2):
        for y in range(200,768,32):
            x=598+u(-9,15)+53*j+min(61,max(0,y-359)*.52)-min(79,max(0,y-578)*.94)
            macico(x,y,34,u(17,35),u(39,78))
    for x,y,rx,ry,h in [
        (571,183,39,29,44),(536,183,38,24,38),(496,194,30,21,37),
        (574,211,44,21,50),(546,240,38,43,69),(470,245,46,33,48),
        (439,228,25,20,30),(506,238,37,30,47),(535,277,42,22,41),
        (551,307,49,27,42),(539,335,32,29,35),(592,348,29,24,45),
        (599,401,24,26,34),(646,448,26,31,29),(639,526,24,31,38),
        (539,600,29,28,43),(514,607,39,27,44),(511,623,24,22,48),
        (590,608,41,26,40),(603,634,50,23,48),(557,663,23,23,38)
    ]:
        macico(x,y,rx,ry,h)
    # Frente da esquerda. A crista não cobre o corredor da feira a y=145.
    for x,y,rx,ry,h in [
        (19,235,35,25,23),(63,235,33,24,24),(99,231,28,19,35),
        (118,215,18,13,23),(158,216,17,16,18),(20,275,35,29,25),
        (41,326,27,20,33),(68,351,27,24,31),(85,378,25,21,21)
    ]:
        macico(x,y,rx,ry,h)
    for x,y,r in [(426,270,11),(486,354,9),(44,511,11),(209,508,4.4),(203,547,5.2),
                  (80,696,8),(251,51,4.52),(567,365,9),(91,300,2.24),(177,744,3.01)]:
        brita(x,y,r)
    for p in [(111,224,19,96,213,39,1.81),(107,222,8,95,245,2,2.11),
              (116,211,19,149,207,27,1.65),(170,209,12,182,216,16,1.84),
              (238,24,24,220,34,54,2.32),(496,316,12,489,339,1,3.8),
              (528,345,16,518,375,4,2.76),(582,407,18,569,436,6,3.6),
              (630,494,17,606,502,2,4.22),(566,697,9,539,702,14,2.73),
              (426,217,15,410,234,0,4.12),(62,321,29,42,326,3,4.77)]:
        barra(*p)

def flange(p,q,r):
    # Anel de junção ao longo da tubulação.
    v=[b-a for a,b in zip(p,q)]
    norma=hypot(v[0],v[1]/.6,v[2])
    def pos(d):
        return tuple(a+b*d/norma for a,b in zip(p,v))
    for a,b,t,c in [(-4.2,-2,1.21,ferro),(-2,1.21,1.29,ouro),(1.21,3.7,1.14,aco)]:
        beam(pos(a),pos(b),r*t,c,12)


def maquinas():
    # Duas pontas de um duto antigo, parcialmente engolidas pela rocha.
    tubo([(469,193,5),(475,175,19),(492,161,34),(514,166,40),
          (535,167,39),(545,183,29)],8.4,ferro)
    flange((504,164,37),(514,166,40),8.4)
    flange((474,177,18),(470,190,7),8.4)
    tubo([(556,179,41),(566,169,38),(578,173,32),(584,188,13)],8.24,ferro)
    flange((573,171,35),(578,173,32),8.24)
    tubo([(416,222,3),(414,221,12),(417,226,23),(437,232,28)],5.51,ferro)
    tubo([(38,307,2),(38,319,16),(44,323,21),(76,339,19)],5.1,ferro)
    tubo([(200,43,20),(196,39,47),(200,34,55),(214,36,57),
          (234,54,35),(245,55,11),(249,53,5)],5.9,ferro)
    flange((214,36,57),(234,54,35),5.9)
    # Junção retangular com os três cabos paralelos no sudeste.
    box(581,638,62,35,30,16,ferro,.51)
    box(581,638,70,33,29,4,bronze,.51)
    box(581,638,72,31,27,3,escuro,.51)
    for j in range(3):
        x=566+j*8.3
        y=641+j*2.8
        tubo([(x,y,49),(x,y,73),(x+7,y-5,80),(x+25,y-15,81),
              (x+31,y-17,74),(x+36,y-21,47)],3.6,ferro if j!=1 else aco)
        flange((x+18,y-11,81),(x+25,y-15,74),3.6)
    # Bocal vertical roscado sobre a pedra, como na ilustração do mapa.
    x,y=513,608
    for z,r,d,c in [(27,15,24,ferro),(51,14,3,ouro),(54,13,4,aco),
                    (58,8,11,ferro),(69,9,3,bronze),(72,7,.41,escuro)]:
        cylinder(x,y,z,r,d,c,14)
    ring(x,y,72,8,1.04,estanho)
    for j in range(6):
        a=j*tau/6
        cylinder(x+11*cos(a),y+6.6*sin(a),57.95,1.15,1.35,mel,6)
    tubo([(484,601,9),(478,588,17),(476,572,19),(492,561,29),(517,571,27)],5.13,ferro)
    flange((477,579,18),(476,572,19),5.13)


def fita():
    # A fita listrada no canto sudoeste balança entre dois postes curtos.
    for x,y in ((-9,699),(147,736)):
        box(x,y,1.15,42,28,2.6,0xb49b5b,-.12)
        box(x,y,5,24,15,9,ferro,.1)
        cylinder(x,y,9.5,9,9,aco,8)
        cylinder(x,y,18,4,19,ferro,10)
        cylinder(x,y,27,4.3,6,amarelo,10)
        ball(x,y,37,4.24,2.96,3.22,ferro,10,4)
        for lado in (-1,1):
            porca(x+lado*8,y+8,5,1.61)
        shadow(x+2,y,.22,26,17,.52)
    def p(t,k):
        return -9+156*t+k*3.7,699+t*37+5*sin(t*pi),31-15*sin(t*pi)+7.36*k
    for i in range(23):
        a=i/23
        b=(i+1)/23
        quad(p(a,0),p(b,0),p(b,1),p(a,1),escuro if i%2 else amarelo)
    # O traçado escuro abaixo da copa acompanha o limite da área acessível.
    tubo([(28,615,1),(31,630,8),(52,641,6),(57,654,4),(64,671,1)],4,ferro)
    flange((46,638,7),(52,641,6),4)


def capins():
    # Fileiras de espigas iluminadas junto ao paredão e moitas entre as pedras.
    for x,y,rx,ry in [(74,91,52,8),(134,111,31,8),(264,50,9,21),
                       (114,244,48,9),(80,364,26,14),(124,467,29,13),
                       (68,544,31,26),(483,280,14,10),(448,363,35,15),
                       (542,405,26,10),(580,514,13,16),(512,657,24,11),
                       (411,588,19,12),(296,481,25,12),(312,78,12,7),
                       (182,707,20,11),(272,678,20,11),(63,685,12,12)]:
        cor=pick([0xff9734,0xffca41,0xfefaaf])
        for _ in range(44):
            a,d=u(0,tau),rng.random()**.65
            px=x+rx*d*cos(a)
            py=y+ry*d*sin(a)
            h=u(6.3,16.4)*(1.2-d*.43)
            if rng.random()<.19:
                flowers(px,py,u(.91,1.28),cor)
                continue
            for j in range(5):
                dx=u(-2.1,2.1)
                v=u(.57,1.1)*h
                t=px+dx*2+2.6
                tri((px+dx-1,py,.04),(px+dx+.8,py,.04),(t,py+.16,v),
                    pick((0x9eae35,0x82a03b,0x658b3d,0xd2c949,0xb5c743)))
                if j==2:
                    tri((t-.74,py+.33,v-1),(t+1.33,py+.4,v+3),(t+.6,py+.37,v-1),
                        pick((0xffda6b,0xfabb44,0xedda75)))


if __name__=="__main__":
    relva(W,H,trilha,lambda x,y: True)
    paredes()
    maquinas()
    fita()
    for x,y,k,dx,h in [(111,100,1.04,0,71),(10,279,.99,-6,75),
                       (576,280,1.32,5,75),(111,484,1.06,-3,70),
                       (79,736,.92,-42,77),(587,811,1.29,25,64)]:
        acacia(x,y,k,dx,h)
    capins()
    salvar("savana1",W,H)

