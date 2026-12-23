"""OMOC01, Praça do arco-íris. Gerar com python -B pc/brinquedo1.py."""
from math import sin,cos,pi,tau,hypot,sqrt,atan2
from random import Random
from loja2 import salvar,mix
from scene import ball,box,cylinder,beam,tri,quad,ring,tint,shadow

rng=Random(144)
u=rng.uniform
pick=rng.choice
rubi,sol,azul,grama,neve=0xe52a37,0xffd02b,0x203ead,0x30a852,0xf6f4e9
mel,ouro,creme=0xf59428,0xd98124,0xffefaf
turquesa,metal,prata,marinho=0x37c8db,0x7895b4,0xd1e2e7,0x182443
carvao,rosa,uva=0x26213c,0xf75378,0x965cd5
cores=(rubi,mel,sol,grama,turquesa,azul,uva)


def estrela(x,y,z,r,c,parede=False):
    def q(i,k):
        a=pi*i/5
        return x+k*sin(a),y-(0 if parede else .82*k*cos(a)),z+(k*cos(a) if parede else 0)
    for i in range(10):
        a,b=(.48,1) if i%2 else (1,.48)
        tri((x,y+(r*.21 if parede else 0),z+(0 if parede else .06)),q(i,a*r),q(i+1,b*r),tint(c,1.08 if i%2 else .97))


def fio(ps,r,c,n=9):
    for a,b in zip(ps,ps[1:]):beam(a,b,r,c,n)
    for p in ps[1:-1]:ball(*p,r,r*.6,r,c,n,5)


def brilho(x,y,z,r,s=1):
    ball(x,y,z,r,.4*r,r*s,0xfffee7,9,6)
    ball(x+1.8*r,y-.11*r,z+1.3*r,.43*r,.37*r,.46*r,neve,8,5)


def nuvem(x,y,w,h):
    for a,b,k in [(-.65,.16,.44),(-.36,-.13,.58),(.04,-.25,.75),(.54,-.03,.56),(.82,.01,.34),(0,.15,.73)]:
        for t,c,z in [(1.08,0xb4dbe9,.32),(1,0xf9faf2,.4)]:
            def pt(i):
                return (x+w*(a+k*t*cos(i*tau/40)),y+h*(b+k*t*sin(i*tau/40)),z)
            for i in range(40):tri((x+a*w,y+b*h,z),pt(i),pt(i+1),c)


def mosaico():
    # Gravuras sob um quadriculado de juntas contínuas. Mantém as duas
    # pontas do arco-íris sobre as nuvens, sem interferir no chão jogável.
    box(320,384,-3,730,900,5,0x3177bd)
    def p(a,b,z):
        return 312+32*a+8.6*b,382+22*b-5.35*a,z
    for j in range(-22,23):
        for i in range(-16,16):
            x,y,_=p(i,j,0)
            if not(-70<x<692 and -50<y<820):continue
            c=mix(0x407cc8,0x86d6eb,.55+.16*sin(i*.74)+.07*cos(j*2.83+i*1.5)+u(-.14,.14))
            quad(p(i,j,0),p(i+1,j,0),p(i+1,j+1,0),p(i,j+1,0),c)
            if u(0,1)<.26:
                tri(p(i+.09,j+.06,.1),p(i+.78,j+.06,.1),p(i+.09,j+.42,.1),tint(c,1.085))
                tri(p(i+.19,j+.11,.11),p(i+.45,j+.11,.11),p(i+.16,j+.19,.11),tint(c,1.16))
            for a in [0,1]:
                def lado(b,f):return p(i+(b if a else f*.026),j+(b if not a else f*.031),.71)
                quad(lado(0,0),lado(1,0),lado(1,.71),lado(0,.71),0x417eb0)
                quad(lado(0,.71),lado(1,.71),lado(1,1.53),lado(0,1.53),0xaee2ed)
    for k,(x,y,w,h) in enumerate([(473,389,155,148),(325,452,211,218)]):
        for j,c in enumerate(cores):
            def arco(i,t):
                a=(1.045+.95*i/88)*pi
                return x+(w+t*7.36)*cos(a),y+(h+t*5.19)*sin(a),.14+k*.07
            for i in range(88):quad(arco(i,j),arco(i+1,j),arco(i+1,j+1),arco(i,j+1),mix(c,neve,.25))
    nuvem(208,496,163,117)
    nuvem(303,447,117,78)
    nuvem(611,400,135,99)
    for i in range(164):
        x,y=u(11,637),u(135,759)
        if 66<x<619 and 231<y<538:continue
        estrela(x,y,.82,u(1.8,7),pick([0xc7f6f7,0xabe7fb,0x84d6ea,0xffed95]))


def lego(x,y,z,n,m,h,c,passo=12,ang=-.31,pinos=True):
    def p(i,j,d):
        return x+(i*cos(ang)-j*sin(ang))*passo,y+.6*(i*sin(ang)+j*cos(ang))*passo,z+d
    box(*p(0,0,h/2),n*passo-.22,.6*m*passo-.2,h,c,ang)
    if h>1.6:
        box(*p(0,0,h-.58),n*passo+.06,.6*m*passo+.08,1.07,tint(c,1.12),ang)
    if pinos:
        for i in range(n):
            for j in range(m):
                a,b,d=p(i+.5-n*.5,j+.5-m*.5,h)
                cylinder(a,b,d-.1,.3*passo,.19*passo,c,12)
                cylinder(a,b,d+.18*passo,.3*passo,.042*passo,tint(c,1.13),12,.24*passo)


def acesso():
    # Entrada 113. As colunas são coladas nos batentes e o tapete segue o
    # sentido da rua. O pórtico é alto para o jogador passar a descoberto.
    x,y=265,104
    def p(i,j,z):return x+i+j*.48,y+j-i*.17,z
    for i,a in enumerate(range(-300,268,34)):
        if -76<a<80:continue
        for j in range(17):
            cor=neve if i%5==0 or (j+2*(i%5))%15==0 else (rubi if i%3 else 0xb91634)
            lego(*p(a,-19,j*13),3,4,12.65,cor,12,-.29,False)
    for a in (-95,94):
        for j in range(12):
            lego(*p(a,0,13*j),4,5,12.7,neve if j%2 else rubi,12,-.29,False)
    for k in range(2):
        lego(*p(0,-4,120+14*k),14,5,14,neve if k else rubi,12,-.29,False)
    for i in range(14):
        j=i/14
        quad(p(-76,-20,120*j),p(76,-20,120*j),p(76,-20,120*(j+.075)),p(-76,-20,120*(j+.075)),mix(0x49363e,0x1c1c36,j))
    for j in range(7):
        d=12*j
        quad(p(-91,d-10,1),p(91,d-10,1),p(91,d+2,1),p(-91,d+2,1),sol if j not in (0,6) else neve)
    for j in range(7):
        for a in (-73,-62,62,73):
            cylinder(*p(a,12*j-6,1),3.1,1.6,neve if j in (0,6) else sol,11)
    for a in (-88,88):
        for j in range(7):
            for k in (-1,0,1):cylinder(*p(a+k*10,12*j-6,1),3.51,1.8,neve,10)
    for w,c,z in [(52,0x922035,1.12),(50,rubi,1.2),(45,sol,1.3),(42,0xec3744,1.4)]:
        quad(p(-w,8,z),p(w,8,z),p(w,124,z),p(-w,124,z),c)
    for i in range(5):estrela(*p((i-2)*16,115,1.51),4.3,creme)
    for d in (-1,1):
        for j in (12,63):
            q=p(84*d,j,0)
            cylinder(*q,6.8,134,grama,15)
            for z,h,c,r in [(0,12,0x216b48,10),(10,5,sol,8),(36,9,0x217447,7),(83,9,0x217447,7),(121,8,sol,10)]:
                cylinder(*p(84*d,j,z),r,h,c,14)
    lego(*p(0,35,130),14,8,27,azul)
    for d in (-1,1):
        start=p(49*d,52,157)
        cylinder(*start,2,47,sol,10)
        ball(*p(49*d,52,204),4,2.3,4,mel,10,6)
        tri(p(49*d,52,165),p(49*d,52,201),p(49*d-34,51,180),sol)
        for j in range(11):
            def v(i,b):return p(i*d*8,b,157+(.98*(11-i)*6))
            quad(v(j,-4),v(j+1,-4),v(j+1,62),v(j,62),tint(grama,.92+.1*(j%2)))
        tri(p(0,62,220),p(0,62,157),p(d*87,62,157),grama)
    box(*p(0,60,144),62,6,20,0x103989,-.31)
    for j in (-1,0,1):estrela(*p(j*18,66,144),8.7,sol,True)


def galaxia(x,y,r,z,c):
    # Brilho especular pintado em gomos, no estilo metal esmaltado.
    ball(x,y,z,r,r*.63,r,c,29,17)
    brilho(x-.29*r,y+.54*r,z+.32*r,r*.14,1.27)


def lente(x,y,z,r,base=sol):
    for j,(a,c) in enumerate([(1.2,marinho),(1.14,metal),(1.07,azul),(.89,marinho),(.78,ouro),(.68,base)]):
        beam((x,y+j*1.2,z),(x,y+j*1.2+1.41,z),a*r,c,28)
    for i in range(8):
        a=tau*i/8
        ball(x+r*cos(a),y+4.6,z+r*sin(a),1.72,1.06,1.72,prata,9,4)
    ball(x,y+6,z,r*.64,r*.24,r*.63,base,24,12)
    brilho(x-r*.27,y+r*.23+6,z+.15*r,.14*r,1.75)


def robo():
    # Domo da passagem 112. Um segmento de esfera recortado forma a boca.
    x,y=567,173
    raio=141
    def p(a,b):
        return x+(raio*sin(a)-13*cos(a))*cos(b),y+87*cos(a)*cos(b)+.135*raio*sin(a),raio*sin(b)
    n=104
    def corte(a):
        return .57*sqrt(max(0,1-(abs(a)/.718)**7))
    for j in range(n):
        a,b=[(i/n-.5)*tau for i in (j,j+1)]
        def v(t,k):
            beta=corte(t)
            return p(t,beta+(pi*.5-beta)*k/28)
        for k in range(28):
            c=mix(0x576685,0xc8d8de,.7*k/28+.27*sin(a*2.6+1.86)+.29)
            if j in [21,32,71,83]:c=tint(c,.78)
            if k in (1,22):c=tint(c,.81)
            quad(v(a,k),v(b,k),v(b,k+1),v(a,k+1),c)
        if abs(a)<.718 or abs(b)<.718:
            beam(v(a,0),v(b,0),7,0xbd363d,10)
            if j%3==1:ball(*v(a,0),8,5.1,8,ouro,10,6)
    for i in range(-7,6):
        for j in range(-7,2):
            def q(a,b):
                return x-21+a*13-b*3,y+62+b*9+1.7*a,.96
            quad(q(i,j),q(i+1,j),q(i+1,j+1),q(i,j+1),0x283887 if (i+j)%2 else 0x5379ce)
    for i in range(14):
        quad((450,154,i*6),(654,154,i*6),(654,154,i*6+6),(450,154,i*6+6),mix(0x232249,0x10182c,i/14))
    for dx,dy in [(-80,-12),(64,16)]:
        lente(x+dx,242+dy,119,29)
    # Manômetro sobre os faróis, ponteiro no setor verde.
    for j in range(3):
        for i in range(21):
            def r(k,t):
                a=(k/21-.5)*1.32
                return x-2+sin(a)*t,227+2*j+sin(a)*6,111+t*cos(a)
            cor=(marinho,grama,neve)[j]
            quad(r(i,24+4*j),r(i+1,24+4*j),r(i+1,74-3*j),r(i,74-3*j),cor)
            if j==2 and i%4==0:beam(r(i,54),r(i,65),1.35,carvao if i<19 else rubi)
    beam((565,234,143),(553,232,168),1.9,marinho,9)
    ball(565,234,143,4,2.7,4,mel,12,8)
    fio([(464,137,56),(437,123,68),(408,118,47),(385,111,75),(418,115,99),(439,123,69),(467,129,91),(484,129,64)],4,marinho)
    shadow(556,222,1.26,132,61,.46)


def dragao():
    # Fachada em forma de dinossauro de corda. Arcada superior elevada e
    # dois pilares nas bordas. O miolo da mandíbula é o chão do caminho.
    c=0xcb1746
    shadow(90,399,1.32,122,76,.52)
    for i in range(10):
        quad((46,343,11*i),(160,343,11*i),(160,343,11*i+11),(46,343,11*i+11),mix(0x44203f,carvao,i/10))
    for i in range(8):
        for j in range(9):
            def p(a,b):return 75+a*12+b*2.1,358-a*3+b*11,1.35
            quad(p(i,j),p(i+1,j),p(i+1,j+1),p(i,j+1),0x5041a5 if (i+j)%2 else 0x2b3678)
    ball(51,351,55,52,47,78,c,32,18)
    ball(60,403,28,50,32,35,c,23,14)
    ball(171,379,37,12,20,54,0x8e2246,17,10)
    for j in range(3):
        beam((48+20*j,426,22),(57+23*j,447,6),11,marinho,14,.41)
    lente(48,436,37,13,mel)
    ball(51,393,133,84,51,72,c,37,22)
    ball(95,405,129,82,40,49,rubi,40,22)
    ball(94,416,89,81,35,14,0xa72745,32,16)
    for j in range(11):
        a=(j/10-.5)*pi*.99
        x,y=97+75*sin(a),416+36*cos(a)-3*sin(a)
        cylinder(x,y,68+4*(j%2),.1,25,creme,4,11)
    for j in range(4):
        ball(4+j*25,381,194-(j-1.1)**2*14,13,13,19,0xd93c44,16,10)
        beam((4+j*25,381,198-(j-1.1)**2*14),(8+j*25,366,221-(j-1.1)**2*14),11,mel,10,.64)
    for j in (-1,1):
        x=95+j*42
        ball(x,434,151,13,7,10,0x932139,17,9)
        ball(x+3,437,153,9,4.3,7.4,marinho,15,8)
    for x,y,k in [(13,414,.8),(121,402,.72)]:
        ball(x,y,169,32*k,13*k,37*k,carvao,23,14)
        ball(x,y+2,169,29*k,14*k,33*k,neve,23,14)
        ball(x+9*k,y+10*k,172,15*k,9*k,23*k,marinho,18,12)
        brilho(x+6,y+19*k,178,4)
    for d in [0,1,2]:
        x=27+d*13
        fio([(x-9,416,193),(x-6,412,201),(x+3,404,211)],2.74,azul)
    for j in range(4):
        ball(69+j*13,445,123-j,2.31,1.9,2.62,mel,11,6)


def arvore(x,y,z,s):
    # Lâminas de madeira pintada e nervuras em alto relevo.
    c=pick([0x389840,0x54bd39,0x68a82a,0x148b52])
    cylinder(x,y,z,7*s,41*s,0x944120,12)
    for dx,dz,w in [(-15,40,29),(18,55,31),(-17,73,25),(13,84,24),(0,100,26)]:
        ball(x+dx*s,y,z+dz*s,w*s,7*s,w*s,tint(c,.9+dz*.0017),18,9)
        ball(x+dx*s,y-4*s,z+(dz+4)*s,w*1.05*s,4*s,w*s,tint(c,1.25),18,9)
    for j,d in enumerate((0,1,-1,1,-1)):
        f=(j*13+27)
        beam((x,y+s*7,z+f*s),(x+25*d*s,y+7.3*s,z+(f+24)*s),2.4*s,tint(c,.7),8,1.1*s)
    beam((x,y+7*s,z+23*s),(x,y+7*s,z+106*s),3.3*s,tint(c,.64),9,1.1*s)
    shadow(x,y,1.26,34*s,13*s,.32)


def trem():
    for i in range(19):
        x=32-53*sin(.18*i)
        y=441+18*i
        box(x,y,2,74,8,2,0x9e5330,.06)
        for d in [-1,1]:
            beam((x+d*18,y,3),(32-53*sin(.18*(i+1))+d*18,y+18,3),1.4,metal)
    for i,(x,y,c) in enumerate([(12,523,rubi),(-7,594,sol),(-3,667,grama),(9,734,mel)]):
        box(x,y,19,41,61,15,azul)
        box(x,y+9,34,40,45,27,c)
        for d in [-1,1]:
            for k in [-1,1]:
                beam((x+21*d,y+19*k,12),(x+d*27,y+19*k,12),12,carvao,16)
                beam((x+d*27,y+19*k,12),(x+d*30,y+19*k,12),7,grama,16)
        if i:
            for j in range(8):
                ball(x+u(-13,13),y+u(-8,23),47,10,7,10,pick(cores),12,7)
        else:
            box(x,y+15,61,34,17,28,mel)
            box(x,y+15,78,42,23,5,rubi)
            box(x,y+23.87,63,21,1,14,marinho)
            cylinder(x,y-17,23,8,38,marinho,12)
            cylinder(x,y-17,61,8,12,carvao,12,13)
            cylinder(x,y-17,74,6,.31,marinho,12)


def doces():
    # Dispensador de bolinhas junto à pequena nave.
    x,y=671,487
    shadow(x,y,1.43,67,32,.5)
    for j,r,h,c,t in [(0,54,13,carvao,55),(12,54,32,rubi,43),(44,44,36,rubi,40),
                      (79,47,9,marinho,50),(87,54,6,metal,55),(197,48,13,rubi,41),(210,41,9,rubi,14)]:
        cylinder(x,y,j,r,h,c,26,t)
    galaxia(x,y,63,146,0x55abc8)
    for i in range(156):
        a=u(0,tau)
        th=u(-1.04,1.04)
        r=u(59,62)*cos(th)
        ball(x+cos(a)*r,y+.62*r*sin(a),146+60*sin(th),u(6,11),5,8,pick(cores),11,7)
    ball(x-37,y+33,163,6,2.4,21,0xc3fafc,14,9)
    brilho(x-43,y+20,184,3)
    lente(x-23,y+22,46,14,sol)
    ball(x,y,225,10,7,9,mel,13,8)
    for d in (-1,1):
        beam((607+d*21,392,0),(607+d*21,392,22),7,marinho,9)
    shadow(612,396,1.15,61,33,.38)
    ball(617,398,34,53,29,26,prata,28,12)
    ball(618,399,40,53,28,23,rubi,26,12)
    ball(610,403,61,27,17,21,marinho,26,14)
    brilho(598,416,67,4)
    for i in (-1,1):
        beam((609+i*23,384,35),(613+i*38,394,64),11,azul,12,1)
        ball(609+i*28,418,36,7,4,6,sol,14,8)


def sino():
    # A ponte do portão sul é um mosaico rente ao piso. A torre do sino
    # permanece no canteiro ao lado da saída, sem parede no meio da rua.
    x,y=417,825
    for i in range(5):
        lego(x,y,1+i*9,4,4,9,[rubi,sol,rubi,neve,neve][i],11)
    lego(x,y,46,6,6,13,azul,11)
    for a in (-20,20):
        cylinder(x+a,y-2,59,4.6,28,rubi,10)
    cylinder(x,y,60,12,4,mel,16)
    cylinder(x,y,64,10,21,sol,16,4)
    ball(x,y+5,62,3,2,4,ouro)
    for d in [-1,1]:
        tri((x-36,y+20*d,89),(x+36,y+20*d,89),(x,y+20*d,124),grama)
        quad((x,y-20,124),(x,y+20,124),(x+36*d,y+20,89),(x+36*d,y-20,89),grama)
    # Armarinho do sino no primeiro plano, ao lado da faixa. Este modelo
    # baixo não cruza a cabeça dos personagens que voltam da Terra Gelada.
    for i in range(9):
        for j in range(3):
            a,b=471+18.9*i+6*j,734-3.6*i+12*j
            lego(a,b,1,1,1,1.57,neve if j!=1 else azul,19.5,-.31,False)
            if j==1 and i>2:estrela(a,b,2.75,6.01,sol)
    for i in range(3):
        for k in range(6):
            lego(467+6*i+9.45*k,735+12*i-1.8*k,2.6,1,2,.71,(azul,neve,rubi)[i],9.9,-.31,False)
            cylinder(467+6*i+9.45*k,735+12*i-1.8*k,3.31,2.85,1.08,(azul,neve,rubi)[i],13)
    for j in range(4):
        lego(657,696+j*13,1,4,2,23,[azul,neve,rubi,sol][j],10,-.31)


def praca():
    mosaico()
    acesso()
    robo()
    dragao()
    trem()
    doces()
    sino()
    for x,y,s in [(33,147,1.19),(-13,228,1.38),(19,179,.76),(507,112,1.1),
                  (589,76,1.32),(73,835,1.04),(144,850,.94),(226,833,.9),
                  (285,827,.73),(317,836,.93),(371,804,.72),(662,688,.87)]:
        arvore(x,y,1,s)
    salvar('brinquedo1',640,768)


if __name__=='__main__':
    praca()
