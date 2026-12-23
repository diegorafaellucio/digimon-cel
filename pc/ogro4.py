"""OGRE04, depósito no fim do elevador, área 130. Gerar com python -B pc/ogro4.py."""
from math import cos,sin,tau
from ogro0 import (piso,parede,escora,caixa,tambor,garrafa,ferro,aco,zinco,noite,
                   cobre,tabua,madeira,laranja,latao,vinho,rubi,creme,gelo,amarelo,
                   musgo,menta,painel,curva,flange,luz,veneziana,porca,
                   parafuso,alerta,salvar)
from scene import beam,box,quad,shadow,cylinder,ring,tri,ball,tint


def conteiner(x,y,w,d,h,a,c):
    def p(u,v,z):
        return x+cos(a)*u-sin(a)*v/.6,y+sin(a)*u*.6+cos(a)*v,z
    def placa(u,v,z,l,b,f,cor):
        box(*p(u,v,z),l,b,f,cor,a)
    placa(0,0,h/2,w,d,h,c)
    placa(0,0,h-3,w+2,d+2,6,aco)
    placa(0,0,5,w+3,d+3,9,ferro)
    n=max(3,int(w//9))
    for i in range(n):
        t=w*((i+.5)/n-.5)
        placa(t,0,h+1.11,w/n*.5,d-9,2.31,tint(c,1.47))
        placa(t,d*.5+1,h*.5,w/n*.21,1.81,h-16,tint(c,.63))
    for j in (-1,1):
        for k in (-1,1):
            a1,b1,e=p((w*.5-3)*j,(d*.5-2)*k,.54)
            beam((a1,b1,1),(a1,b1,h+2),2.44,zinco,6)
            porca(a1,b1,h+2,1.91)
        for z in (16,h-16):
            a1,b1,e=p(j*w*.5,d*.5,z)
            parafuso(a1,b1,e,2.24)
    sombra=p(0,0,.13)
    shadow(*sombra,w*.82,d*.71,.41)


def aberto(x,y,s,z):
    caixa(x,y,z,s,1,.16)
    box(x,y,z+33*s,45*s,33*s,.93*s,madeira,.16)
    box(x,y,z+34*s,38*s,27*s,1*s,noite,.16)
    for a in (-1,1):
        quad((x-21*s,y+a*14*s,z+34*s),(x+21*s,y+a*14*s,z+34*s),
             (x+21*s,y+a*25*s,z+46*s),(x-21*s,y+a*25*s,z+46*s),tabua)
        quad((x+a*21*s,y+14*s,z+34*s),(x+a*21*s,y-14*s,z+34*s),
             (x+a*34*s,y-14*s,z+40*s),(x+a*34*s,y+14*s,z+40*s),madeira)
    for i in range(3):
        garrafa(x+11*(i-1)*s,y-2*s,z+34*s,s,ferro if i%2 else latao)


def tanque():
    # Os quatro objetos de roteiro chegam pelo jogo em (141,124), (329,100),
    # (469,260) e (397,456). A máquina e as pilhas preservam essas clareiras.
    for x,y in [(181,120),(376,90)]:
        escora(x,y-20,166,26)
        cylinder(x,y,0,22,66,musgo,16)
        cylinder(x,y,66,20,15,laranja,16)
        for h in (3,24,43,64):
            ring(x,y,h,21.91,1.85,0x304736,18)
        cylinder(x,y,81,19,2,aco,16)
        porca(x,y,83,3)
        shadow(x,y,.22,24,14,.52)
    # Mesa inclinada do terminal de controle e mangueira de retorno.
    box(485,113,27,79,51,55,painel,.48)
    box(485,113,55,83,54,6,aco,.48)
    box(468,106,59,36,23,4,ferro,.48)
    box(468,106,61.3,30,19,2,menta,.48)
    for j in range(4):
        box(466,106+j*3,62.5,18-j*2,1,.41,painel,.48)
    for i in range(3):
        for k in range(2):
            x,y=501+i*7-5*k,115+3*i+6*k
            cylinder(x,y,58,3.3,2.91,ferro,9)
            cylinder(x,y,60.91,2.54,1.43,[rubi,luz,menta][i],9)
    curva([(418,91,0),(418,91,43),(429,91,55),(458,91,44)],6.16,zinco)
    curva([(477,72,13),(477,72,81),(477,38,81)],4.11,aco)
    flange((418,91,23),(418,91,41),6.21,ferro)
    cylinder(606,174,0,55,196,ferro,21)
    cylinder(606,174,196,55,49,painel,21,31)
    cylinder(606,174,245,31,149,aco,18)
    for z in [14,47,114,171,196]:
        ring(606,174,z,55,3.9,aco)
    veneziana(576,208,68,31,43,8)
    alerta(575,212,103,37,9)
    for j in range(2):
        x=617+j*22
        curva([(x,211,46),(x,226,12),(x-7,345,2),(x-7,430,-48)],5.13,
              cobre if j else amarelo)
    shadow(604,182,.23,74,46,.68)


def ogro4():
    piso(640,768,lambda x,y:y>705 and x<400,
         [0x8b765a,0x806d60,0x6e655e,0x837366,0x5a6270,0x968264])
    parede((136,949),(-9,111),182,0x78564b)
    parede((47,980),(-22,111),445,painel)
    parede((15,120),(430,61),204)
    parede((428,60),(644,118),216,0x565d65)
    tanque()
    for k in range(3):
        caixa(54+24*k,121+.7*k,0,1,1,-.07)
    caixa(57,120,32,1,1,-.13)
    caixa(56,120,64,1,1,-.07)
    caixa(101,118,32,.82,1)
    tambor(174,249,0,1.03,ferro)
    caixa(182,306,0,1,0,-.28)
    for i in (0,1):
        conteiner(237+i*83,280-13*i,82,53,65,-.18,painel)
    conteiner(317,301,205,79,51,-.21,0x43516b)
    conteiner(391,266,77,49,51,-.17,0x354358)
    conteiner(609,534,174,102,168,-.18,0x324257)
    caixa(442,230,0,1.15,1,-.3)
    caixa(318,421,0,1.1,0,.16)
    caixa(373,393,0,1.38,1,-.18)
    caixa(460,418,0,1.05,1,.13)
    aberto(277,391,1.07,0)
    aberto(306,318,1.13,53)
    tambor(404,347,.07,.74,aco)
    curva([(421,357,-52),(460,338,-33),(497,307,12),(551,310,1),(557,343,-31)],10.5,aco)
    flange((486,319,2),(526,307,12),10.5,ferro)
    # Faixa listrada do elevador no canto sul.
    for i in range(9):
        x,y=474+14*i,705-4*i
        quad((x,y,.43),(x+7,y-2,.43),(x+17,y+7,.43),(x+10,y+9,.43),
             amarelo if i%2 else noite)
    salvar('ogro4',640,768)


if __name__=='__main__':
    ogro4()

