"""TWNB02 • venda de Coelamon na praça.

Malha de sobreposição para as variantes com tapete, independente das
fachadas. Gerar com python -B pc/feira-externa.py. A faixa de contato
81 circunda o setor de exposição, deixando o centro para o vendedor.
"""
from math import sin,cos,tau,pi
from random import Random
from pathlib import Path
import sys

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/'src'/'maps'))
from loja2 import scene,salvar,mix
from scene import tri,quad,beam,box,ball,cylinder,ring,tint,shadow

rng=Random(181)
noite=0x1e2336
tinta=0x212f46
ferro=0x3a5267
aco=0x79a2ac
prata=0xc0d4cf
neve=0xfffbed
marfim=0xffefc9
mogno=0x713a2b
couro=0x994930
caixa=0xd89951
palha=0xedb966
luz=0xffe697
ouro=0xffb531
laranja=0xee712a
vinho=0x8d2542
laca=0xed4138
rosa=0xf25071
amora=0xd33a6b
azul=0x405aca
turquesa=0x4febe4
jade=0x117972
verde=0x45904f
lima=0x9ed746


def lona(u,v,z=0):
    # Listras no sentido da dobra, com franjas nos lados mais curtos.
    x=244+69*u+43*v
    y=88-14*u+38*v-6*u*v
    k=.32*sin(u*8*pi+v*3)+.18*sin(v*9+u*7)
    return x,y,2.16+k+z


def tapete():
    shadow(299,103,.46,55,21,.41)
    for j in range(6):
        for i,(x,w,c) in enumerate(((0,.39,rosa),(.39,.19,marfim),(.58,.34,azul),(.92,.08,neve))):
            for k in range(3):
                a=(j+x+w*k/3)/6
                b=(j+x+w*(k+1)/3)/6
                for l in range(9):
                    y=l/9
                    t=(l+1)/9
                    quad(lona(a,y),lona(a,t),lona(b,t),lona(b,y),tint(c,.97+.076*sin(l*1.05+a*22)))
    for l in (0,1):
        for j in range(54):
            u=(j+.52)/54
            p=lona(u,l,.07)
            b=lona(u+.006,l+(2*l-1)*rng.uniform(.045,.072),-.44)
            beam(p,b,.61,marfim if j%3 else palha,5,.34)
        for r,c in ((.018,marfim),(.036,amora)):
            y=r if l==0 else 1-r
            for j in range(23):beam(lona(j/23,y,.17),lona((j+1)/23,y,.17),.43,c,5)
    for j in range(25):
        u,v=rng.uniform(.05,.96),rng.uniform(.09,.93)
        beam(lona(u,v,.27),lona(u,v+.024,.27),.127,marfim,4)
    # Pesos de latão, um em cada ponta de tecido.
    for u,v in ((.02,.07),(.98,.07),(.02,.93),(.98,.93)):
        x,y,z=lona(u,v)
        cylinder(x,y,z,1.71,1.12,ouro,10)
        ball(x,y,z+1.13,1.04,.73,.56,luz,8,4)


def cartonagem(x,y,z,w,h,d,ang,c):
    def p(u,v,t):
        return x+cos(ang)*u*w-sin(ang)*v*d,y+.6*(sin(ang)*u*w+cos(ang)*v*d),z+t*h
    def b(u,v,t,l,a,r,cor):
        box(*p(u,v,t),w*l,d*a*.6,h*r,cor,ang)
    b(0,0,.5,1,1,1,c)
    for t in (.036,.956):b(0,0,t,1.014,1.016,.046,tint(c,.74))
    for u in (-.25,.25):b(u,0,1.023,.487,.993,.041,tint(c,1.17))
    b(0,0,1.053,.163,1.018,.025,luz)
    b(0,.513,.87,.161,.021,.33,palha)
    b(-.2,.517,.56,.39,.017,.36,marfim)
    for i in range(3):b(-.217,.532,.485+i*.069,.31-.031*i,.012,.021,couro)
    for i in range(2):
        u=.18+.14*i
        b(u,.514,.332,.032,.039,.17,mogno)
        tri(p(u-.052,.538,.4),p(u,.538,.49),p(u+.052,.538,.4),mogno)
    b(.25,.514,.21,.29,.03,.032,mogno)
    shadow(x,y,z+.41,w*.79,d*.46,.44)


def engradado(x,y,z,w,d,h,a,c):
    box(x,y,z+1,w,d,2,mogno,a)
    def p(i,j,k):
        return x+i*cos(a)-j*sin(a)/.6,y+i*sin(a)*.6+j*cos(a),z+k
    for lado in (-1,1):
        for t in (.27,.75):
            box(*p(0,d/2*lado,t*h),w,1,h*.43,c,a)
            box(*p(w/2*lado,0,t*h),1,d,h*.43,tint(c,.86),a)
        box(*p(0,d/2*lado,h),w+1,1.17,h*.17,tint(c,1.27),a)
        for q in (-1,1):
            box(*p(w/2*q,d/2*lado,h*.54),1.52,1.2,h*1.06,aco,a)
            for t in (.23,.74):ball(*p((w/2-1)*q,(d/2+.74)*lado,h*t),.46,.3,.46,prata,6,3)
    shadow(x,y,z+.38,w*.74,d*.78,.46)
    return p


def garrafa(x,y,z,c):
    cylinder(x,y,z,2.46,7.47,c,12)
    cylinder(x,y,z+7.33,2.46,2.51,c,12,.92)
    cylinder(x,y,z+9.77,1.14,3.84,c,9)
    cylinder(x,y,z+13.44,1.41,1.31,ouro,10)
    ring(x,y,z+13.53,1.33,.23,luz,10)
    cylinder(x,y,z+3.83,2.55,3.77,marfim,12)
    box(x,y+1.56,z+5.78,1.82,.27,1.91,laca)
    beam((x-1.54,y+.97,z+7.57),(x-.76,y+.37,z+10),.31,neve,5)


def lata(x,y,z,r,h,c):
    cylinder(x,y,z,r,h,c,14)
    for t in (.34,h-.32):
        cylinder(x,y,z+t,r*1.04,.59,prata,14)
        ring(x,y,z+t+.57,r*.91,.21,aco,14)
    cylinder(x,y,z+h+.31,r*.91,.19,aco,14)
    ring(x,y,z+h+.59,r*.39,.21,neve,10)
    cylinder(x,y,z+.27*h,r*1.016,.43*h,marfim,14)
    box(x,y+r*.62,z+.48*h,r*.89,.27,h*.13,c)


def carne(x,y,z,a):
    dx,dy=cos(a),.6*sin(a)
    def p(t,k=0):return x+t*dx,y+t*dy,z+t*.27+k
    beam(p(-7.69),p(7.73),1.24,marfim,9)
    for t in (-7.61,7.69):
        for k in (-.79,.79):ball(*p(t,k),1.63,.94,1.11,marfim)
    beam(p(-4.47),p(4.53),4.71,couro,13)
    for t in (-4.15,4.16):
        beam(p(t-.51),p(t+.51),4.46,laca,14)
        beam(p(t-.64),p(t+.64),3.27,rosa,14)
        beam(p(t-.73),p(t+.73),1.63,marfim,12)
    for t in (-2.12,.17,2.43):beam(p(t-.45),p(t+.45),4.73,laranja,14)


def produtos():
    box(227.8,115.7,2.54,20.71,10.48,4.88,mogno,.29)
    cartonagem(228,115.6,4.91,23,16,19,.29,caixa)
    cartonagem(262.6,90.41,2.1,15.4,12,14,-.38,palha)
    cartonagem(280,85,2.47,17,8,12,-.15,caixa)
    p=engradado(244,91,1.43,20,10,7,-.29,palha)
    for i in range(3):
        for j in range(2):garrafa(*p(5.76*(i-1),3.89*j-1.92,1.38),jade if j else tinta)
    box(261,119,2.35,20,10.14,4.57,mogno,.42)
    p=engradado(261,119,4.61,22,11,10,.42,marfim)
    for t in (-1,0,1):carne(*p(t*5,.2,7-.65*abs(t)),1.13)
    p=engradado(249,107,2.01,18,9,8,.49,amora)
    carne(*p(0,-1.21,10),-.28)
    carne(*p(1,1.87,12),.45)
    for dx,dy,c in [(271,96,lima),(279.4,93.96,prata),(287.86,91.47,laranja),(310,84,ouro),(318,87,azul)]:
        lata(dx,dy,2.91,4.55,8.23,c)
    carne(301,86,7.48,-.27)
    p=engradado(327,93,2.54,18,10,5.34,-.23,jade)
    lata(*p(-3.78,0,2),4.34,10.31,laca)
    for i in (.28,3.76):
        for j in (-2,2):
            x,y,z=p(i,j,2)
            cylinder(x,y,z,2.01,6.51,tinta,9)
            cylinder(x,y,z+6.51,1.85,1.44,luz,9)
            cylinder(x,y,z+7.94,1.73,.76,verde,9)


def cavalete():
    # Cavalete preto sobre o antigo disco de cobre. O peixe de giz e
    # os grãos no rodapé identificam a banca sem anunciar preços.
    x0,y0=217.58,95.37
    for z,r,c in ((.24,16.17,mogno),(.92,15.76,ouro),(1.65,14.79,couro)):
        cylinder(x0,y0,z,r,.82,c,20)
    shadow(x0,y0,2.54,13.91,7.71,.48)
    def p(x,z,d=0):
        h=2.55+(z-2.55)*.695
        return x0+x-.72*d,y0-.213*x+6.31-.146*h+d,h
    for lado in (-1,1):
        x=lado*10.19
        beam(p(x,2.62),p(x,32),1.74,tinta,8)
        beam(p(x,2.62,-8.38),p(x,32),1.41,ferro,8)
        beam(p(x,7),p(x,7,-7.72),.73,ouro,7)
        ball(*p(x,30,1),1.16,.72,1.16,ouro)
    for r,c,t in ((.56,ferro,.03),(0,mogno,.18),(-.46,tinta,.31)):
        quad(p(-9-r,3-r,t),p(9+r,3-r,t),p(9+r,30+r,t),p(-9-r,30+r,t),c)
    for z in (3.46,29.54):beam(p(-10.22,z),p(10.22,z),.93,aco)
    for x in (-3.7,3.7):beam(p(x,30),p(x,35),.78,ferro)
    beam(p(-3.7,35),p(3.7,35),.84,tinta)
    def pincel(coords,c=marfim,r=.41):
        for a,b in zip(coords,coords[1:]):beam(p(*a,1),p(*b,1),r,c,6)
    pincel([(-7.3,19.62),(-5,22.7),(-1,23.3),(3.89,20.41),(7,23.12),(6.54,19.87),
            (7.32,16.45),(3.89,19.4),(-.86,16.4),(-4.66,16.95),(-7.3,19.62)],turquesa,.59)
    pincel([(-2,22.8),(-1.75,21),(-2.09,18.69),(-3.4,17.1)],turquesa)
    ball(*p(-4.65,20.41,1),.81,.51,.82,luz)
    for k in range(3):
        z=12-k*2.82
        pincel([(-7,z),(-4,z+.18),(-2,z-.24),(2,z+.37)],marfim)
        pincel([(4,z),(6.6,z)],ouro)
    for k in range(3):
        x=3.8*(k-1)
        pincel([(x-1.32,25.2),(x,26.95),(x+1.32,25.2)],rosa,.61)


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    rng.seed(181)
    tapete()
    cavalete()
    produtos()
    salvar('feira-externa',768,640)


if __name__=='__main__':montar()

