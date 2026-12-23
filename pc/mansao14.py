"""YAKA14 · Cozinha da mansão. Rodar com python -B pc/mansao14.py."""
from mansao13 import *


def ladrilhos():
    p=plano((37,425),(351,284),(711,377),(379,635),21,19)
    placa(p,0,0,21,19,0x695652,-1)
    v={}
    for i in range(22):
        for j in range(20):
            v[i,j]=p(i+u(-.18,.18)*(0<i<21),j+u(-.25,.25)*(0<j<19),0)
    for i in range(21):
        for j in range(19):
            a=[v[i,j],v[i+1,j],v[i+1,j+1],v[i,j+1]]
            co=meio(a[0],a[2])
            l=1.23-.002*hypot(co[0]-376,co[1]-411)
            c=tint(pick((0xc3a87b,0xbda180,0xc2b39d,0xb9a484,0xc6b182)),l*u(.94,1.12))
            pts=[]
            for k in range(4):
                pts.extend([meio(a[k],a[(k+b)%4],u(.06,.25)) for b in (-1,1)])
            for k,b in enumerate(pts):
                q,r=pts[k-1],b
                h,g=meio(q,co,.15),meio(r,co,.14)
                tri(co,h,g,tint(c,u(.96,1.04)))
                quad(h,g,meio(r,co,.03),meio(q,co,.03),tint(c,.79 if k<5 else 1.19))
            for k in range(4):
                x,y,_=meio(co,pick(pts),u(.01,.7))
                tri((x,y,.14),(x+u(1,4),y+.4,.14),(x+1,y+1,.14),tint(c,u(.58,1.2)))


def garrafa(x,y,r,h,c,z=0):
    shadow(x,y,z+.16,1.5*r,r,.4)
    for a,b,k,t in [(0,.03,.81,1),(.03,.52,1,1),(.55,.21,1,.31),(.76,.19,.31,.31),(.95,.05,.4,.4)]:
        cylinder(x,y,z+a*h,k*r,b*h,c,14,t*r)
    cylinder(x,y,z+h,.28*r,.05*h,ocre,9)
    cylinder(x,y,z+h*.24,r*1.01,.24*h,renda,14)


def panela(p,x,h,z,r):
    a=p(x,h,z)
    beam(a,p(x,h,z+6),r,grafite,14,r*.92)
    beam(p(x,h,z+6),p(x,h,z+8),r*.83,zinco,14,r*.71)
    beam(p(x,h,z+8),p(x,h,z+9),r*.67,ferro,14)
    beam(p(x,h+r,z+4),p(x,h+r+24,z+4),2.1,nogueira,8)
    ponto(p(x,h+r+23,z+4),3,cobre)


def forno(p):
    placa(p,114,0,115,133,preto,5)
    for x in (110,217):
        for i in range(10):
            metal(p,x-u(0,6),i*12,26,11.5,6,tint(0x9d8469,u(.78,1.17)),2.1)
    for i in range(6):
        for j in range(3):
            metal(p,103+i*24,119+j*12,23.5,11.7,6,0x897160,1.3)
    for i in range(22):
        def pt(k,d=0):
            return p(58+9.96*k,146+43*sin(k*pi/22)+d,23)
        quad(pt(i),pt(i+1),pt(i+1,14),pt(i,14),tint(carvalho,u(.91,1.09)))
        beam(pt(i,1),pt(i+1,1),2,ocre)
        beam(pt(i,13),pt(i+1,13),2,nogueira)
    for k in range(6):
        x=106+k*22
        h=126+15*sin(k*1.5)
        beam(p(x,h+31,19),p(x,143+43*sin((x-58)*pi/220),19),1.15,tinta)
        panela(p,x,h,16+k%2*11,u(12,18))


def despensa(p):
    # Prateleiras recuadas no vão do gatilho 83.
    casco(p,302,1,64,103,2,6,0xe4f9df)
    placa(p,304,3,58,96,0xb4eaea,8.5)
    for j in range(3):
        casco(p,304,5+j*29,57,4,8,11,gelo)
    for i in range(4):
        garrafa(*p(312+i*13,0,12)[:2],5,17+i*2,[turquesa,0x6e8551,zinco,cobre][i],9)
    for j in [0,1]:
        x,y,z=p(333,40+j*29,13)
        ball(x,y,z+7,17,6,6,0xac4e24 if j else ocre,12,6)
        beam((x-5,y,z+10),(x+21,y,z+12),2,marfim)


def armario(p):
    casco(p,180,0,162,179,3,13,carvalho)
    for j in range(3):
        for i in range(6):
            x,y=181+i*26.7,3+j*27
            metal(p,x,y,26,26,17,tint(carvalho,u(.89,1.25)),2.1)
            ponto(p(x+12,y+12,21),2.32,bronze)
    placa(p,202,87,113,91,0x472534,17)
    for k in range(4):
        casco(p,179,83+k*31,163,4,15,11,ocre)
    for i in range(5):
        for j in range(3):
            if not j and i==0:continue
            x,y=i*21+215,101+j*31
            beam(p(x,y,20),p(x,y,23),10,marfim,20)
            beam(p(x,y,23),p(x,y,25),7,0xfff6e3,20)
            beam(p(x,y,25),p(x,y,25.4),5.5,0xdcd5b6,20)
    for i in (180,316):
        painel(p,i,89,24,85,carvalho,19)


def lustre():
    for i in range(8):
        t=tau*i/8
        x,y=383+32*cos(t),342+18*sin(t)
        if i%2==0:beam((383,346,317),(x,y,180),.91,ferro)
        cylinder(x,y,181,2.1,12,marfim,9)
        ball(x,y,196,2.6,1.7,4.6,ouro,8,4)
        ponto((x,y,196),2,gelo)
    ring(383,342,180,32,2.6,ferro)
    ring(383,342,184,32,1.05,bronze)
    beam((199,352,317),(657,378,337),12,nogueira,6)
    beam((185,359,309),(199,352,317),12,carvalho,6)
    beam((183,363,272),(218,359,309),5,nogueira,6)


def cozinha():
    vazio(768,640)
    ladrilhos()
    p,w=parede((45,418),(360,291),419,0xd1b787,0,False,(),314)
    forno(p)
    despensa(p)
    p,w=parede((360,291),(693,381),314,0xbfa571,0,False,[(69,74,113,False)],360)
    armario(p)
    barril(398,302,20,47)
    castical(398,302,47,.55)
    # Carga junto às estantes de frente. A porta 81 fica à esquerda das bilhas.
    p,w=face((43,424),(113,456))
    casco(p,1,3,w,202,-65,65,nogueira)
    for i in range(5):painel(p,5,5+38*i,w-10,36,carvalho)
    barril(138,419,26,66)
    barril(178,408,17,38)
    for i in range(6):
        garrafa(111+i*10,417+i*2,4,18,pick((0x195256,0xa0613c,0x758450)),70)
    barril(339,560,28,48)
    beam((371,566,22),(410,583,26),21,carvalho,17)
    for f in (.04,.24,.76,.97):
        a=meio((371,566,22),(410,583,26),f)
        beam(a,meio(a,(a[0]+3,a[1]+1,a[2]),1),22,ferro,17)
    for x,y,r,h,c in [(281,541,19,66,0x695552),(311,553,9,30,0x31605d),
                      (369,587,14,48,0x697654),(395,598,11,31,renda)]:
        garrafa(x,y,r,h,c)
    lustre()
    salvar('mansao14',768,640)


if __name__=='__main__':
    cozinha()
