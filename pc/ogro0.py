"""OGRE00, refeitório da fortaleza de sucata. Gerar com python -B pc/ogro0.py.
Também fornece peças comuns das cinco salas. Posições em pixels do mapa.
"""
from math import cos,sin,tau,pi,hypot
from random import Random
from fabrica3 import (base,chapa,grade,curva,flange,veneziana,porca,parafuso,
                      medidor,alerta,viga,ferro,aco,zinco,menta,painel,
                      latao,cobre,laranja,noite,amarelo,creme,gelo,interp)
from scene import shadow,quad,tri,beam,box,cylinder,ball,ring,tint
from loja2 import salvar,mix
rng=Random(4500)
u,pick=rng.uniform,rng.choice
madeira=0x8d5030
tabua=0xc17c3e
rubi=0xad3426
luz=0xffe280
vinho=0x752c2a
musgo=0x4e7d64


def piso(w,h,buraco=lambda x,y:False,tons=None):
    # A malha das chapas tem luz e ferrugem local, sem reutilizar os pixels
    # do disco. As aberturas entre elas mostram as travessas inferiores.
    base(w,h)
    cores=tons or [0x9c876a,0xab936e,0xb99e79,0x94857a,0x9a8065,0x96836c,0x867d73]
    ant=[]
    for y in range(-64,h+124,57):
        linha=[(x+u(-13,13),y+u(-12,12)) for x in range(-95,w+168,78)]
        for a,b,d,e in zip(ant,ant[1:],linha[1:],linha):
            cx,cy=(a[0]+d[0])*.5,(a[1]+d[1])*.5
            if buraco(cx,cy):continue
            f=.98-.34*min(1.,((cx-w*.5)/(w*.64))**2+((cy-h*.54)/(h*.78))**2)
            if cy-h*.5<0:f+=.15
            c=tint(pick(cores),f)
            z=u(-.43,-.02)
            q=[interp(p,(cx,cy),.012) for p in [a,b,d,e]]
            chapa(q,c,z,False)
            def p(t,s,h):
                return (*interp(interp(a,b,t),interp(e,d,t),s),z+h)
            for j,k in [(0,0),(1,1)]:
                if rng.random()<.57:porca(*p(.05+j*.9,.055+k*.89,.03),1.05)
            quad(p(.013,.98,.08),p(.99,.98,.08),p(.99,.99,.08),p(.013,.99,.08),tint(c,.68))
            # Orlas oxidadas, pequenas marcas de uso e fragmentos de tinta.
            for j in range(4):
                x,y=(u(.04,.92),pick([.04,.88])) if j%2 else (pick([.04,.89]),u(.06,.88))
                cor=mix(c,pick([latao,ferro,creme]),u(.16,.44))
                for k in range(8):
                    x1=max(.026,min(.93,x+u(-.092,.12)))
                    y1=max(.029,min(.93,y+u(-.091,.126)))
                    a1,b1=u(.011,.067),u(.015,.058)
                    tri(p(x1,y1,.07),p(x1+a1,y1-.012,.07),
                        p(x1+a1*.51,y1+b1,.07),tint(cor,u(.9,1.13)))
            for j in range(11):
                x,y=u(.05,.84),u(.11,.93)
                tri(p(x,y,.07),p(x+.131,y-.044,.07),p(x+.04,y+.007,.07),tint(c,u(.83,1.24)))
        ant=linha


def parede(a,b,h=250,c=0x786961):
    # Placas rebitadas e cantoneiras de reforço, sobre rodapé escuro.
    n=max(1,round(hypot(a[0]-b[0],a[1]-b[1])/59))
    def p(t,z):
        return (*interp(a,b,t),z)
    for i in range(n):
        t,s=i/n,(i+1)/n
        cor=tint(c,u(.8,1.14))
        for baixo,alto,f in [(-7,9,.58),(9,94,1),(94,h,.88)]:
            quad(p(t,baixo),p(s,baixo),p(s,alto),p(t,alto),tint(cor,f))
        for z in (9,94):beam(p(t,z),p(s,z),1.15,ferro,6)
        beam(p(t,0),p(t,h),3,ferro,7)
        for z in range(19,h,43):
            ball(*p(t,z),3.22,2.22,3.33,aco,6,3)
        for j in range(52):
            v=u(.09,.87)
            z=u(11,h-4)
            a1,b1=t+v/n,t+(v+.085)/n
            def m(t,z):
                x,y,z=p(t,z)
                return x,y+.17,z+.11
            tri(m(a1,z),m(b1,z+1.2),m(a1+.03/n,z-u(1.4,21)),tint(cor,u(.66,1.23)))
        shadow(*p((t+s)*.5,.16),57,16,.48)


def escora(x,y,h=229,w=27):
    for s in (-1,1):
        box(x+w*s*.5,y,h/2,5.5,6,h,aco)
        box(x+w*s*.5+1,y+2,h/2,2.2,4,h,zinco)
    for i,z in enumerate(range(4,h-24,31)):
        box(x,y,z,w,5.1,4.03,aco)
        lado=-1 if i%2 else 1
        beam((x+w*.5*lado,y,z),(x-w*.5*lado,y,z+30),2.81,painel,5)
        parafuso(x+w*.5*lado,y+2,z,1.71)
    box(x,y,3,w+10,13,7,ferro)
    shadow(x,y,.17,w,12,.61)


def vao(x,y,w,h):
    # Porta aberta com moldura em U, sem painel sobre o piso de passagem.
    box(x,y-16,h*.5,w+10,8,h+5,noite)
    box(x,y-7,-.64,w+5,21,2.12,ferro)
    for s in (-1,1):
        box(x+s*(w*.5+4),y-7,h*.5,8,22,h+6,ferro)
        box(x+s*(w*.5+4),y+3,h*.5,5,4,h+4,aco)
        for k in (13,h-14):parafuso(x+s*(w*.5+4),y+5,k)
    box(x,y,h+5,w+17,10,10,aco)
    box(x,y+4,h+5,w-6,5,2.5,menta)


def caixa(x,y,z,s=1.,tipo=0,a=.0):
    # tipo 0 é caixote de madeira, 1 caixa de envio e 2 engradado.
    c=tabua if tipo==0 else (creme if tipo==1 else cobre)
    def p(dx,dy,dz):
        return x+s*(dx*cos(a)-dy*sin(a)),y+.6*s*(dx*sin(a)+dy*cos(a)),z+s*dz
    def bloco(dx,dy,dz,w,d,h,cor):
        box(*p(dx,dy,dz),w*s,d*.6*s,h*s,cor,a)
    shadow(x,y,z+.09,29*s,14*s,.52)
    if tipo==1:
        bloco(0,0,16,47,38,32,0xd3c7b6)
        bloco(0,0,32,47,38,.55,creme)
        bloco(0,0,32.4,9,39,.44,cobre)
        bloco(0,0,32.71,1,39,.36,madeira)
        bloco(0,19.3,28,9,1.1,9,tabua)
        bloco(-8,19.3,15,19,1,13,creme)
        bloco(-8,19.9,19,13,.42,2.04,rubi)
        for j in range(2):bloco(-10,19.9,15-j*3,10-j*4,.51,1,ferro)
        return
    bloco(0,0,14,42,35,27,0x542f23 if tipo==0 else vinho)
    bloco(0,0,27,39,32,1,noite)
    for j in range(6):
        bloco(0,17.6,3+j*4.32,41,2,3.61,tint(c,u(.73,.94)))
        if tipo==0:bloco(0,-13.6+j*5.51,28,39,4.6,2,tint(c,u(.71,.92)))
    for lado in (-1,1):
        bloco(0,17*lado,29,44,4,4,c)
        bloco(0,18*lado,2,44,3.61,4,c)
        bloco(20*lado,0,29,4,33,4,c)
        for s2 in (-1,1):
            bloco(20*lado,17*s2,15,4.7,5,29,c)
            porca(*p(20*lado,17*s2,31),1*s)
    if tipo==2:
        for i in (-1,0,1):
            for j in (-1,1):
                garrafa(*p(i*11,j*7,28),.73*s,ferro)
    else:
        beam(p(-16,19,6),p(16,19,24),1.83*s,madeira,5)


def tambor(x,y,z,s=1,c=madeira):
    shadow(x,y,z+.15,s*22,s*10,.52)
    cylinder(x,y,z,14*s,18*s,c,12,16*s)
    cylinder(x,y,z+18*s,16*s,18*s,c,12,14*s)
    for h in [3,17,33]:ring(x,y,z+h*s,(14.36 if h!=17 else 16)*s,1.19*s,ferro,14)
    cylinder(x,y,z+36*s,13*s,1.11*s,tint(c,1.26),12)
    for i in [-1,1]:beam((x-11*s,y+3*i*s,z+37.3*s),(x+11*s,y+3*i*s,z+37.3*s),.62*s,tint(c,.67),5)


def garrafa(x,y,z,s=1,c=musgo):
    for r,h,f,cor in [(3.81,10,0,c),(2.22,5.7,10,c),(2.48,1,15.2,cobre),(3.93,4.17,3,creme)]:
        cylinder(x,y,z+s*f,r*s,h*s,cor,8)
    beam((x-1.5*s,y+2*s,z+s*7.5),(x-1.5*s,y+2*s,z+s*10),.4*s,gelo,5)


def tv(x,y,z,s=1):
    box(x,y,z+16*s,46*s,20*s,32*s,madeira)
    box(x,y+10*s,z+16*s,43*s,2.4*s,29*s,ferro)
    box(x-4*s,y+11*s,z+16*s,30*s,1.41*s,23*s,noite)
    ball(x-4*s,y+12.2*s,z+16*s,13.8*s,2.8*s,10.13*s,0x6a9baf,12,6)
    box(x-6*s,y+14.7*s,z+19*s,14*s,.71*s,1.2*s,menta)
    for h in (10,18):
        beam((x+15*s,y+10*s,z+h*s),(x+15*s,y+13*s,z+h*s),2.67*s,zinco,9)
    for j in (-1,1):beam((x,y,z+31*s),(x+j*11*s,y,z+46*s),.86*s,ferro,6)


def prato(x,y,z,s=1):
    cylinder(x,y,z,7*s,5*s,gelo,14,11*s)
    cylinder(x,y,z+5*s,9*s,.4*s,0xc98037,14)
    ring(x,y,z+5*s,10*s,.8*s,creme,16)
    for j in (-1,1):ball(x+j*4*s,y,z+5.43*s,2.22*s,1.39*s,1.7*s,creme,7,4)


def ogro0():
    piso(384,384)
    parede((-5,357),(66,36),205,0x59637b)
    parede((63,43),(200,49),209)
    parede((287,45),(387,164),230,0x635850)
    parede((391,309),(384,105),392,0x605a57)
    vao(249,67,68,98)
    escora(204,64,180,18)
    escora(317,90,177,22)
    # Azulejos azuis na janela e proteção metálica do lado de fora.
    for j in range(3):
        x,y=16+j*12,234-j*52
        box(x,y,133,16,48,231,0x1756b4,.18)
        for z in (33,131,221):
            box(x,y,z,21,49,3.71,zinco,.18)
    curva([(354,182,0),(354,182,54),(367,182,54),(367,208,54),(367,229,43)],9,aco)
    flange((367,205,54),(367,229,54),9,ferro)
    veneziana(350,134,83,29,57,13)
    # Mesa na posição da televisão e dos três banquinhos vermelhos.
    for dx in (-18,18):
        for dy in (-14,14):box(152+dx,140+dy,18,3.63,3.8,36,ferro)
    box(152,140,36,46,40,5,aco)
    box(152,140,38.8,46,40,1.33,creme)
    tv(153,80,13,.95)
    box(153,80,6.5,49,21,13,ferro)
    for x,y in [(126,125),(189,148),(187,109),(307,137)]:
        cylinder(x,y,0,8,2,ferro)
        cylinder(x,y,2,1.84,17,aco)
        cylinder(x,y,19,7,3,rubi if x<250 else tabua)
        shadow(x,y,.19,12,5,.51)
    prato(141,150,39.46,.74)
    prato(160,153,39.46,.65)
    garrafa(143,130,39.47,.88)
    tambor(94,122,0,.97)
    for x,y in [(40,270),(69,265),(116,235),(255,221)]:
        tambor(x,y,.04,.85,ferro)
    caixa(53,195,0,1.09,0,.3)
    caixa(104,268,0,1.13,0,-.38)
    caixa(297,263,0,1.23,1,-.27)
    caixa(340,260,0,.92,2,-.13)
    caixa(300,221,0,.88,0,.31)
    caixa(347,210,0,.82,0,.08)
    salvar('ogro0',384,384)


if __name__=='__main__':
    ogro0()

