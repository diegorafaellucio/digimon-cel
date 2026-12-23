"""ROOM14. Loja de tesouros de Drimogemon, interior da área 209.
Gerar com python -B pc/tesouros.py. Coordenadas do piso em pixels do MAP.
A cena contém a oficina. Os vendedores e o jogador são desenhados no jogo.
"""
from pathlib import Path
from random import Random
from math import cos, sin, hypot, pi, tau, atan2
import struct
import sys

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/'src'/'maps'))
import scene
from scene import tri, quad, beam, box, cylinder, ring, shadow, ball, tint

W,H=512,384
rng=Random(20914)
u,pick=rng.uniform,rng.choice
tinta=0x201e2e
ferro=0x354355
zinco=0x75858a
prata=0xbfc5ad
cobre=0xb56536
bronze=0x80503a
latao=0xd69944
ouro=0xf9bf39
marfim=0xffebbe
pinheiro=0xae6436
mogno=0x79402d
esmalte=0x1b6770
rubra=0xc9312f

def mix(a,b,f):
    f=max(0.,min(f,1.))
    return sum(round((a>>k&255)*(1-f)+(b>>k&255)*f)<<k for k in (0,8,16))


def meio(p,q,f=.5):
    return tuple(a+(b-a)*f for a,b in zip(p,q))


def lasca(x,y,z,w,c,a=0):
    def p(b,k):
        return x+w*(b*cos(a)-k*sin(a)),y+w*.6*(b*sin(a)+k*cos(a)),z
    quad(p(-1,0),p(-.37,-.26),p(1,0),p(.16,.22),c)


def pedra(x,y,z,r,h,c):
    fase=u(0,pi)
    n=rng.randint(5,8)
    base=[]; meio=[]; alto=[]
    for j in range(n):
        a=fase+tau*j/n
        dx=cos(a)*r*u(.83,1.14)
        dy=sin(a)*r*u(.52,.68)
        base.append((x+dx,y+dy,z-h*.18))
        meio.append((x+.87*dx,y+.84*dy,z+h*u(.32,.64)))
        alto.append((x+.59*dx-.14*r,y+.53*dy,z+h*u(.71,.91)))
    for i in range(n):
        quad(base[i-1],base[i],meio[i],meio[i-1],tint(c,u(.61,.93)))
        quad(meio[i-1],meio[i],alto[i],alto[i-1],tint(c,u(.91,1.12)))
        tri(alto[i-1],alto[i],(x-.11*r,y,z+h),tint(c,u(1.04,1.23)))
    if r>=2:shadow(x,y,z+.22,r*1.33,r*.72,.43)


def solo(x,y):
    d=hypot(x-256,1.32*(y-222))
    k=.56+.094*sin(.049*x+.094*y)+.083*cos(.11*x-.087*y)+.047*cos(.21*x+.19*y)
    k+=.098*sin(.111*d+.1*cos(x*.18))
    k-=max(0.,(d-137)/278)
    k+=.14*sin(.012*x-.023*y)
    k+=max(0,1-hypot(x-475,(y-75)*.88)/70)
    return mix(0x563239,mix(0x956049,0xe8ad6c,k),k+.63)


# Marcas de escavação em volta da porção alisada do piso.
ant=[]
for y in range(-12,H+21,5):
    fila=[(x+u(-2,2),y+u(-1.45,1.45),-.03) for x in range(-17,W+21,7)]
    for a,b,c,d in zip(ant,ant[1:],fila[1:],fila):
        if rng.random()<.5:a,b,c,d=b,c,d,a
        for face in ((a,b,c),(a,c,d)):
            tx,ty,_=(sum(w)/3 for w in zip(*face))
            tri(*face,tint(solo(tx,ty),u(.967,1.033)))
    ant=fila

for i in range(2497):
    x,y=u(0,512),u(0,384)
    c=solo(x,y)
    a=atan2(y-222,x-256)+pi*.5+u(-.66,.66)
    lasca(x,y,.1,u(.71,4.19),tint(c,pick([.83,.89,1.14,1.18])),a)
    if rng.random()<.069:
        r=u(.69,2.8)
        pedra(x,y,.1,r,.59*r,tint(c,u(.68,1.04)))
for _ in range(143):
    x,y=u(22,501),u(11,366)
    a=atan2(y-222,x-256)+pi*.5
    r=u(2,14)
    v=[(x+j*cos(a)*r,y+r*j*.6*sin(a),.18) for j in (0,.39,.92,1.62)]
    for p,q in zip(v,v[1:]):
        tri(p,q,(p[0]+u(-.99,.99),p[1]+u(-.96,.96),.17),tint(solo(x,y),.76))


# Rocha talhada do túnel, mais escura atrás das tubulações.
def muro(pontos):
    for a,b in zip(pontos,pontos[1:]):
        quad((*a,-5),(*b,-5),(*b,188),(*a,188),0x452b33)
        for j in range(6):
            t=j/6
            x,y=meio(a,b,t)
            c=pick([0x75483d,0x805441,0x80513c,0x975a41])
            pedra(x,y,-15,u(14,29),u(101,192),tint(c,.73))
            pedra(x+u(-4,4),y+8,0,u(9,22),u(12,48),c)
            for _ in range(3):
                r=u(1,6)
                pedra(x+u(-11,11),y+u(13,22),.05,r,r*.84,tint(c,u(.92,1.44)))


muro([(-36,168),(-1,125),(28,82),(63,57),(126,38),(233,31),(313,27),
      (404,29),(480,33),(523,83),(545,188)])
for i in range(27):
    y=u(310,446)
    x=518-(y-310)*.39+u(-8,15)
    h=min(112,(x-413)*1.48)
    pedra(x,y,0,u(18,27),h,pick([0x714534,0x75403b,0x633d3a]))
for x,y in [(17,146),(60,107),(132,77),(184,79),(216,80),(282,71),(493,103),
            (478,227),(473,315),(396,369)]:
    for i in range(5):
        r=u(2,7)
        pedra(x+u(-11,11),y+u(-6,6),.05,r,.71*r,pick([0x7f473b,0xa76d42,0x8b583d]))


def porca(x,y,z,r=1.6,c=latao):
    cylinder(x,y,z,r,.79*r,c,6)
    cylinder(x,y,z+.8*r,.51*r,.21*r,ferro,8)


def rebite(x,y,z,r=1.2,c=latao):
    ball(x,y,z,r,r*.62,r,c,7,4)


def tubo(pts,r,c):
    for a,b in zip(pts,pts[1:]):
        beam(a,b,r,c,16)
        ball(*b,r,.6*r,r,c,14,7)


def junta(a,b,r,c):
    beam(a,b,r*1.17,ferro,16)
    beam(meio(a,b,.13),meio(a,b,.87),r*1.24,c,16)
    beam(meio(a,b,.19),meio(a,b,.32),r*1.26,tint(c,1.28),16)


def aro_vertical(x,y,z,r,l,c,n=29):
    def p(i,k):
        a=i*tau/n
        return x+k*cos(a),y,z+k*sin(a)
    for i in range(n):
        quad(p(i,r),p(i,r+l),p(i+1,r+l),p(i+1,r),c)


def ventilador():
    x,y,z=52,99,78
    beam((x,55,z),(x,y,z),29,ferro,32)
    beam((x,y,z),(x,y+1,z),25,tinta,32)
    aro_vertical(x,y+1.3,z,24,3,cobre)
    for j in range(6):
        a=tau*j/6
        def p(t,w,h):
            return x+t*cos(a)-w*sin(a),y+1.3+h,z+t*sin(a)+w*cos(a)
        quad(p(2,0,0),p(16,-6,2),p(21,-2,3),p(18,5,1),zinco)
        quad(p(2,0,0),p(18,5,1),p(12,5,0),p(3,2,0),ferro)
        rebite(*p(26,0,1),1.6,latao)
    for i in range(-3,4):
        r=(22**2-(6*i)**2)**.5
        beam((x-r,y+5,z+6*i),(x+r,y+5,z+6*i),1.23,ferro,6)
    aro_vertical(x,y+6,z,21,2,zinco)
    rebite(x,y+7,z,5,cobre)


ventilador()

# Compressor com placas parafusadas, duto principal e válvula de roda.
def compressor():
    x,y=243,45
    shadow(237,70,.16,69,29,.65)
    box(x,y,83,82,57,174,ferro)
    for i in range(3):
        xx=x+25*(i-1)
        box(xx,75,78,24,5,144,zinco)
        box(xx,78,61,20,3,96,esmalte)
        for z in (12,67,104,131):
            for dx in (-8,8):rebite(xx+dx,80,z,1.34)
    for z in (4,58,113):
        box(x,78,z,83,5,5,ferro)
        box(x,81,z+1,83,1,1,latao)
    for xx in [210,276]:
        box(xx,81,89,9,5,164,ferro)
        for z in [12,52,115]:
            box(xx,81,z,11,8,10,cobre)
            rebite(xx,86,z,2.06,prata)
    # Manômetro de pressão.
    beam((240,79,92),(240,88,92),13,ferro,24)
    beam((240,88,92),(240,90,92),10,marfim,24)
    aro_vertical(240,91,92,10,2,latao)
    for i in range(9):
        a=i*pi/8
        beam((240+6*cos(a),91,92+6*sin(a)),(240+9*cos(a),91,92+9*sin(a)),.48,rubra if i<3 else ferro,6)
    beam((240,91.2,92),(245,91.2,98),.67,rubra,7)
    rebite(240,92,92,1.63,ferro)
    tubo([(189,89,0),(189,89,88),(180,87,96),(143,79,96),(114,74,96),
          (106,67,96),(106,46,96)],16,cobre)
    for a,b in [(159,170),(115,128)]:
        junta((a,74+(a-114)*.19,96),(b,74+(b-114)*.19,96),16,bronze)
    for z in [3,59]:
        cylinder(189,89,z,19,9,ferro,16)
        cylinder(189,89,z+1.5,20,5,latao,16)
    tubo([(171,94,0),(171,94,49),(178,97,54),(209,97,54)],5.3,latao)
    tubo([(221,90,0),(221,90,33),(231,88,39),(231,82,39)],4,cobre)
    beam((189,86,39),(189,106,39),4.5,ferro,11)
    aro_vertical(189,107,39,10,2.3,rubra,20)
    for i in range(4):
        a=i*tau/4
        beam((189,107,39),(189+10.5*cos(a),107,39+10.5*sin(a)),1.43,rubra)
    rebite(189,108,39,2.63,latao)
    # Escada da parede.
    for xx in (290,313):
        cylinder(xx,63,0,2.46,158,zinco,9)
        for z in (6,69,124):
            cylinder(xx,63,z,3.51,5,cobre,8)
            beam((xx,62,z+2),(xx,37,z+2),1.7,ferro)
    for j in range(11):
        beam((290,63,11+13*j),(313,63,11+13*j),1.47,prata,8)


compressor()
# Canto direito da escavação. Estrutura com engrenagem e cobre envelhecido.
box(493,306,72,47,69,158,ferro,-.28)
for z in (5,73,146):
    box(493,306,z,52,72,7,cobre,-.28)
tubo([(441,346,0),(469,333,29),(487,326,56),(489,326,91)],10,cobre)
for j in range(12):
    a=tau*j/12
    def dente(t,r,y):
        return (481+cos(a+t)*r,y,101+sin(a+t)*r)
    for y in (348,352):
        quad(dente(-.12,18,y),dente(.12,18,y),dente(.09,22,y),dente(-.09,22,y),latao)
    for k in (-1,1):
        quad(dente(k*.12,18,348),dente(k*.09,22,348),
             dente(k*.09,22,352),dente(k*.12,18,352),bronze)
    if j%2==0:
        beam((481,350,101),dente(0,16,350),2,bronze,7)
aro_vertical(481,352,101,14,5,latao)
beam((481,327,101),(481,353,101),5,ferro,12)
rebite(481,354,101,3.3,prata)
for j in range(11):
    x=479+j*2.52
    y=277+j*4.78
    box(x,y,151.62,29,2,1.32,tinta,-.28)
    box(x,y+.73,152.49,28,1.16,.54,zinco,-.28)
for i in (-1,1):
    for j in (-1,1):
        porca(493+i*17+j*13,306+j*28-3*i,151.23,1.61,bronze)
tubo([(78,439,7),(90,392,0),(111,367,-3),(129,346,-9)],13,bronze)
junta((113,365,-4),(122,354,-6),13,ferro)
junta((96,392,0),(101,381,-1),13,cobre)
for x in (111,99):
    rebite(x,363+.61*(119-x),7,1.34,ouro)


# Bancada diagonal. A borda dianteira acompanha a borda da grade da área 81.
def mesa(x,k,z=0):
    return x+27*k,91+(x-233)*.817-17*k,z


def tabua(a,b,p,q,z,h,c):
    pts=[(a,p),(b,p),(b,q),(a,q)]
    for i in range(4):
        x,y=pts[i]
        u,v=pts[i-1]
        quad(mesa(x,y,z),mesa(u,v,z),mesa(u,v,z+h),mesa(x,y,z+h),c)
    quad(*(mesa(x,y,z+h) for x,y in pts),tint(c,1.11))


tabua(234,383,0,1,0,26,ferro)
for x in (236,265,294,323,352):
    tabua(x,x+27,-.06,.08,4,19,esmalte)
    tabua(x+1,x+26,-.08,-.06,5,2,cobre)
    for dx in (3,23):
        for z in (8,20):rebite(*mesa(x+dx,-.089,z),1.38)
tabua(232,385,-.084,1.04,23,3,latao)
tabua(231,386,-.12,1.08,26,3.6,ferro)
for i in range(5):
    k=i*.216
    tabua(232,384,k-.085,k+.118,29.6,.67,tint(0x53747b,u(.88,1.14)))
for x in (233,307,383):
    tabua(x,x+2,-.10,1.07,30.31,.63,cobre)
    for y in (0,.99):porca(*mesa(x+1,y,30.99),1.36)
tabua(385,456,0,1,19,5,ferro)
tabua(386,455,.05,.96,24,1,zinco)
for y in (.12,.89):
    beam(mesa(386,y,25),mesa(453,y,25),1.2,prata,6)
for i in range(11):
    x=390+i*5.66
    for j in range(6):
        a=.19+j*.112
        quad(mesa(x,a,25.3),mesa(x+1,a-.029,25.3),mesa(x+2,a,25.3),mesa(x+1,a+.029,25.3),ferro)


def sino(x,y,z):
    cylinder(x,y,z,6,1.33,tinta)
    ball(x,y,z+1,5,3,4.5,latao,12,5)
    cylinder(x,y,z+4.8,1.1,2,bronze)
    cylinder(x,y,z+6.8,2.7,1,latao)
    rebite(x-1.6,y+1.75,z+4,1,marfim)


sino(*mesa(244,.42,30.53))
# Mapa enrolado sobre o balcão. Trajeto em tinta e cruz de destino.
tabua(313,346,.045,.88,30.6,.57,marfim)
for x in (312,346):
    beam(mesa(x,-.014,32),mesa(x,.923,32),1.65,0xe7b667,9)
for a in [316,319,322,325,328,331,334,337,340]:
    w=.52+.15*cos(a*.41)
    beam(mesa(a,w,31.43),mesa(a+1.46,.52+.15*cos((a+1.46)*.41),31.43),.44,mogno,5)
for k in (-1,1):
    beam(mesa(339,.29+k*.106,31.67),mesa(344,.29-k*.106,31.67),.62,rubra,6)
for i in range(4):
    a,b,c=mesa(369-i*3,.48+.15*(i%2),30.7)
    for j in range(2+i%3):cylinder(a,b,c+j*.83,2.68,.73,ouro,11)

# Carrinho de prospecção, pás, picareta e corda de fibra.
def ferramenta(x,y,h,dx,picareta):
    a=(x,y,0)
    b=(x+dx,y,h)
    beam(a,b,1.57,pinheiro,8)
    beam(meio(a,b,.75),b,1.93,mogno,8)
    p,q,z=b
    if picareta:
        for k in (-1,1):
            t=(p+10*k,y,h+1.4*k)
            beam((p,q,z),t,2.88,ferro,7,2.1)
            beam(t,(p+21*k,y,h+2.4*k-6.7),2.2,zinco,7,.13)
        rebite(p,q+.47,z,2.88,latao)
    else:
        for k in (-1,1):
            quad((p,q+.4,z-4),(p+5*k,q,z),(p+6*k,q,z+12),(p,q+2,z+15),prata if k<0 else zinco)
        beam((p,q+.82,z-4),(p,q+2,z+9),1.4,ferro,6,.64)


shadow(337,76,.2,34,19,.55)
for x in (322,351):
    beam((x,72,8),(x,90,8),7.61,tinta,12)
    beam((x,90,8),(x,91,8),5.35,zinco,10)
    rebite(x,91,8,2.64,cobre)
box(340,74,12,48,25,5,ferro)
for i in range(5):
    ferramenta(324+i*7,71,53+6*(i%3),(i-2)*5,i%2==0)
for m in (-1,1):
    box(340,74+m*11,24,44,3,22,zinco)
    box(340,74+m*11,36,45,3,2,ferro)
    box(340+m*21,74,24,2,22,24,ferro)
    for z in (19,31):rebite(340+19*m,87,z,1.63,latao)
box(340,86,22,30,1.3,8,tinta)
for i in range(5):
    x=325+i*5
    quad((x,87,18),(x+3,87,18),(x+7,87,26),(x+4,87,26),ouro)


def caixote(x,y):
    shadow(x,y,.28,43,18,.41)
    box(x,y,1,54,25,2,mogno)
    for d in (-1,1):
        for i in range(4):
            box(x,y+d*12,4+i*7.6,54,2.5,7.3,pick([pinheiro,0xb97741,0xbd7041]))
        box(x+d*26,y,14,3,24,28,mogno)
        box(x+d*25,y+13,16,4,2,31,cobre)
        for z in (4,26):rebite(x+d*25,y+14,z)
    # Rolo e o triângulo de cuidado da caixa original.
    for i in range(8):
        ring(x-9,y,16+i*2.3,9,1.57,tint(0xe2ad46,u(.96,1.14)),14)
    for d in (-1,1):
        beam((x+14,y,47),(x+14+d*10,y,26),1.84,rubra,6)
    beam((x+14,y,42),(x+14,y,35),1.52,marfim,6)
    # Estêncil sobre a madeira, condensado para caber na escala do MAP.
    letras=['11101001100110011110','01101001111110011001',
            '10011101101110111001','01111000101110010111',
            '11111000111010001111','11101001111010101001']
    for j,d in enumerate(letras):
        for i,f in enumerate(d[:20]):
            if f=='1':
                box(x-19+j*6.7+i%4*1.27,y+14,19-1.76*(i//4),1.32,.42,1.86,tinta)


caixote(388,63)


def bobina(x,y,a):
    # Carretel de cabo apoiado na lateral, com duas abas e eixo oco.
    def p(k):return x+k*cos(a),y+.6*k*sin(a),8.8
    shadow(x,y,.16,19,10,.43)
    beam(p(-11),p(11),6.9,ferro,12)
    for i in range(11):
        beam(p(1.8*i-9.8),p(1.8*i-8.29),7.35,cobre if i%2 else latao,12)
    for k in [-1,1]:
        beam(p(10*k),p(12*k),9.7,zinco,13)
        beam(p(12*k),p(12.6*k),5.6,prata,12)
        beam(p(12.6*k),p(12.92*k),2.9,tinta,10)


for x,y,a in [(69,111,-.49),(148,139,.31),(125,191,.24),(479,116,.19)]:
    bobina(x,y,a)


def tampa(x,y,r):
    shadow(x,y,.16,r*1.37,r*.83,.43)
    cylinder(x,y,0,r,1.13,ferro,23)
    cylinder(x,y,1.14,r*.94,.36,zinco,23)
    ring(x,y,1.61,.87*r,.56,prata)
    for j in range(-3,4):
        dx=(13-j*j)**.5*r*.17
        beam((x-dx,y+.109*r*j,1.61),(x+dx,y+.109*r*j,1.61),.61,ferro,6)
    for i in range(6):
        a=tau*i/6
        porca(x+r*.78*cos(a),y+.468*r*sin(a),1.6,.91)


tampa(278,274,14)
tampa(55,284,8)


def cofre(x,y,z):
    # Peças de prospecção no balcão. Tampa com arco em madeira torneada,
    # ferragens e dobradiças, moedas e quartzo azul entre as amostras.
    box(x,y,z+5,27,15,10,mogno)
    for i in range(3):
        box(x,y+7.6,z+1.7+i*3.27,26,1.14,2.9,tint(pinheiro,1-.08*i))
    for i in (-1,1):
        box(x+10*i,y,z+5.6,2.41,16.8,11.19,latao)
        for dz in (3,8):
            rebite(x+10*i,y+8.5,z+dz,.78,ferro)
    box(x,y+8.3,z+6.4,5,.94,6.56,ouro)
    rebite(x,y+9,z+6.45,1.03,tinta)
    box(x,y-8,z+17,27,3.4,15,bronze)
    for j in range(6):
        box(x,y-6.2,z+11.4+j*2.39,27,.95,2.19,tint(pinheiro,.75+.055*j))
    for i in (-1,1):
        box(x+10*i,y-8,z+17,2.78,5.2,15.63,latao)
    box(x,y-7.8,z+24.5,28,4,1.6,latao)
    for j in range(21):
        dx,dy=u(-10,10),u(-5,5)
        h=u(9.1,14.18)
        cylinder(x+dx,y+dy,z+10,2.29,h-9,tint(ouro,u(.84,1.12)),9)
        cylinder(x+dx,y+dy,z+h+1,1.73,.23,0xffe383,9)
    for i in (-1,1):
        p=x+5*i
        for j in range(6):
            def q(k):return p+3*cos(tau*k/6),y+2*sin(tau*k/6),z+15
            tri(q(j-1),q(j),(p+i*.84,y-.33,z+19.76),
                pick([0x219aa6,0x77e6d7,0xc2fff0]) if i<0 else pick([0xf4776d,0xc83048,0xff4e43]))


# Eixo da arca paralelo à bancada. Rotação sobre a horizontal física,
# com a mesma compressão de profundidade usada pelos geradores do cenário.
x0,y0,z0=mesa(280,.49,30.36)
inicio=len(scene._faces)
cofre(x0,y0,z0)
ang=atan2(.817,.6)
for f in range(inicio,len(scene._faces),40):
    for p in (f,f+12,f+24):
        x,y=struct.unpack_from('<2f',scene._faces,p)
        dx,dy=x-x0,(y-y0)/.6
        struct.pack_into('<2f',scene._faces,p,x0+dx*cos(ang)-dy*sin(ang),
                         y0+.6*(dx*sin(ang)+dy*cos(ang)))

# Montes e rosa dos ventos na miniatura do mapa.
for x,k in [(316,.63),(320,.60),(324,.69),(331,.17),(335,.19)]:
    tri(mesa(x,k,31.33),mesa(x+3,k+.017,31.33),mesa(x+1.5,k+.11,31.33),bronze)
x,y,z=mesa(338,.69,31.66)
ring(x,y,z,3.13,.36,0x814724,15)
lasca(x,y,z+.41,4.23,0xb43128,1.17)
lasca(x,y,z+.47,3.95,ferro,-.4)

# Ondulações de terra seca e pequenos veios no leito da passagem.
for _ in range(128):
    x,y=u(0,W),u(86,H)
    d=hypot(x-221,(y-210)*1.29)
    if d<63 or d>220:continue
    a=atan2((y-210)*1.29,x-221)+pi*.5
    k=u(-.19,.19)
    for i in range(rng.randint(2,6)):
        c=tint(solo(x,y),pick([.77,.81,1.08,1.19]))
        r=u(1.1,3.56)
        lasca(x,y,.15,r,c,a)
        x+=cos(a)*r*2.19
        y+=sin(a)*r*1.43
        a+=k

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I',b'DWC2',W,H,len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tesouros.mesh').write_bytes(cab+f+s)
print(f'ROOM14 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')

