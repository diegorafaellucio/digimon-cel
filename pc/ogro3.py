"""OGRE03, sala de Ogremon, área 48. Gerar com python -B pc/ogro3.py."""
from math import sin,cos,tau,pi,atan2,hypot
from ogro0 import (piso,parede,vao,caixa,garrafa,prato,tv,aco,ferro,
                   menta,zinco,painel,tabua,madeira,laranja,latao,cobre,
                   vinho,rubi,luz,amarelo,creme,gelo,noite,musgo,curva,
                   veneziana,porca,parafuso,salvar)
from scene import box,beam,cylinder,ring,tri,quad,shadow,ball,tint


def kotatsu():
    # O evento 52 contorna o tatame pelo sul e pelo leste. O cobertor é
    # suspenso entre o tampo e a barra, com pregas e estampa de pétalas.
    box(247,119,.49,226,96,1.68,madeira)
    box(247,119,1.68,217,88,.96,ferro)
    for x,y,w,h in [(171,119,60,83),(250,98,92,40),(250,141,92,39),(324,119,48,83)]:
        box(x,y,2.42,w,h,.53,0xb6a856)
        for i in range(int(w/1.7)):
            box(x-w/2+i*1.7,y,2.76,.44,h,.11,0x978b48)
    shadow(255,114,3,63,32,.6)
    x,y=252,113
    prev=[]
    for t in (0,.14,.51,.91,1):
        nova=[]
        for i in range(52):
            a=tau*i/52
            u,v=cos(a),sin(a)
            r=(1.02+.05*sin(a*9)*t)/(u**6+v**6)**(1/6)
            z=4+(1-t)*18+sin(11*a)*t*(1-t)*9.2
            nova.append((x+r*u*(29+15*t),y+r*v*(13+7*t),z))
        if prev:
            for i in range(52):
                c=creme if t==1 else tint(0xd95130,.94+.1*sin(i*11*tau/52))
                quad(prev[i-1],prev[i],nova[i],nova[i-1],c)
                if t==.91 and i%8==0:
                    a,b=prev[i],nova[i]
                    cx,cy,cz=[(p+q)*.5 for p,q in zip(a,b)]
                    for k in range(5):
                        an=tau*k/5
                        ball(cx+cos(an)*2.23,cy+.5,cz+sin(an)*2.2,1.47,1.04,1.63,creme,6,3)
                    ball(cx,cy+1,cz,1.21,1,1.21,luz,6,3)
        prev=nova
    box(x,y,22.61,64,29,3.3,madeira)
    box(x,y,24.79,61,27,1.41,tabua)
    prato(x-8,y,25.63,.83)
    garrafa(271,111,25.55,.88,musgo)
    for j in range(4):
        ball(239+(j%2)*4,112+2*(j//2),31.4,2.37,1.57,2.3,laranja)
    for i,(a,b) in enumerate([(239,143),(315,144),(257,85)]):
        box(a,b,3.92,28,13,2.27,0xd8aa74,.12*i)
        ball(a,b,5.18,14.74,7.1,3,creme,10,4)
    # Encosto em forma de trono atrás da mesa.
    box(x,79,22,26,5,37,tabua)
    box(x,82,21,23,3,33,madeira)
    for lado in (-1,1):
        beam((x,84,27),(x+lado*8,84,34),1.8,noite)
        beam((x+lado*5,84,18),(x+lado*9,84,10),1.7,noite)
    for z,w in ((27,18),(18,14)):box(x,84,z,w,1.23,2.93,noite)


def telefone():
    # Aparelho de disco ao lado do tatame com o fio até a parede.
    box(355,205,7.21,29,22,13,ferro,-.35)
    box(355,205,14,27,19,3,noite,-.35)
    cylinder(355,206,15.7,9.45,1.21,latao,15)
    ring(355,206,17.1,5.54,.78,creme,16)
    for i in range(10):
        a=tau*i/10
        cylinder(355+7.45*cos(a),206+4.47*sin(a),17.2,1.39,.76,noite,7)
    curva([(341,201,16),(337,198,24),(367,194,24),(370,197,16)],3.24,noite)
    for x,y in [(340,200),(370,196)]:
        ball(x,y,20,5.12,3.17,5.33,ferro,9,4)
    curva([(341,201,15),(321,199,1),(331,177,.4),(379,187,.5),
           (406,189,.54),(434,237,.57),(464,241,.57),(517,229,.5)],.94,noite,8)
    shadow(354,205,.35,20,13,.48)


def exercicio():
    # Barras paralelas azuis assentadas nos dois suportes do piso.
    for x,y in [(85,340),(255,445)]:
        box(x,y,2.81,61,10,5.19,ferro,-.936)
        for s in (-1,1):
            px=x+s*16
            py=y-s*13
            cylinder(px,py,2.45,2.4,86,aco)
            cylinder(px,py,4,4.7,8,ferro)
            cylinder(px,py,84,3.47,5.17,latao)
            ball(px,py,89,3.17,2.81,3.37,zinco,9,3)
        beam((x-16,y+13,79),(x+16,y-13,79),1.62,aco,7)
        shadow(x,y,.31,34,23,.54)
    for s in (-1,1):
        a=(85+16*s,340-s*13,87)
        b=(255+16*s,445-s*13,87)
        beam(a,b,1.36,0x3349b7,8)


def sacos():
    for j in range(13):
        k=j%4
        x,y=500+25*k,468-27*(j//4)+k*4
        z=13+3*sin(j)
        ball(x,y,z,16.3,14.1,19.33,0x29263f,8,5)
        cylinder(x,y,z+16,2.61,4,latao,7)
        cylinder(x,y,z+20,2.61,4,ferro,7,6.78)
        shadow(x,y,.21,21,14,.48)
    caixa(474,380,0,1,2)
    caixa(523,360,0,1,2)
    caixa(518,393,0,1,2)
    caixa(472,368,29,.62,1,.12)
    for k in range(2):
        for j in range(3):
            caixa(170+j*19,472+k*6,12*k,.41,1,.21)
    caixa(126,416,0,1.44,1,-.52)
    caixa(133,408,46,.49,1,.31)


def ogro3():
    piso(640,512)
    parede((119,68),(384,65),190)
    parede((444,65),(502,78),190)
    parede((4,408),(113,45),438,painel)
    parede((502,35),(613,529),560,0x815d47)
    vao(409,68,49,64)
    # Biombo ilustrado com a silhueta da insígnia da fortaleza.
    box(470,176,58,61,3.62,112,ferro,.91)
    box(470,179,58,56,1,101,creme,.91)
    def motivo(x,z):
        return 470+x*cos(.91)-1.67,181+x*.6*sin(.91),z
    for i in (-1,1):
        tri(motivo(0,48),motivo(i*21,94),motivo(i*14,43),ferro)
        tri(motivo(i,38),motivo(i*11,38),motivo(i*4,30),ferro)
        tri(motivo(i*4,53),motivo(i*12,55),motivo(i*9,50),rubi)
        beam(motivo(i*19,23),motivo(-i*18,81),1.61,madeira)
    box(156,91,14,49,25,26,madeira,-.33)
    tv(165,88,26,.94)
    for j in range(3):
        caixa(142,98,27+j*7,.21,1)
    box(96,165,85,25,72,56,creme,.2)
    curva([(96,160,109),(87,160,168),(65,160,190)],4,aco)
    veneziana(99,201,78,19,33,7)
    cylinder(100,195,0,15.2,31,aco,13)
    ring(100,195,31,15.8,1.11,zinco,16)
    cylinder(100,195,31,13,1,noite,16)
    for i in range(6):
        ball(96+6*cos(i),194+4*sin(i),33,4,3,4,creme,6,4)
    cylinder(86,210,.53,13,2.41,zinco,16)
    kotatsu()
    telefone()
    exercicio()
    sacos()
    salvar('ogro3',640,512)


if __name__=='__main__':
    ogro3()

