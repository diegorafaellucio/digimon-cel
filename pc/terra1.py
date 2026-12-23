"""DGHA01, caminho de Overdell. Gerar com python -B pc/terra1.py.

Os três corredores ligam selva, cemitério e cânion. A faixa à direita
da escarpa acompanha as células 112, inclusive junto da borda da tela.
"""
from math import sin,cos,pi,tau,hypot,ceil
from random import Random
from loja2 import salvar,mix,escuro,ferro,aco,estanho,ouro,mel,aceso,bronze
from scene import quad,tri,ball,beam,cylinder,ring,box,shadow,tint
from savana5 import pedra
from canion2 import curva,entre
from gramado import grass,flowers
from arvores import bush

rng=Random(34101)
u,pick=rng.uniform,rng.choice
musgo=0x496841
mata=0x264c40
ferrugem=0x753e2a
osso=0xbca77e

def tapete(tom,z=0):
    ant=[]
    for y in range(-14,789,6):
        nova=[(x+u(-2.1,2.1),y+u(-1.4,1.4),z) for x in range(-16,665,9)]
        for a,b,c,d in zip(ant,ant[1:],nova[1:],nova):
            if u(0,1)>.5:a,b,c,d=b,c,d,a
            for f in ((a,b,c),(c,d,a)):
                x1,y1,_=(sum(v)/3 for v in zip(*f))
                tri(*f,tint(tom(x1,y1),u(.965,1.035)))
        ant=nova


def poste(x,y,s=1):
    for z,h,r,r1,c in [(0,6,7,6,ferro),(6,10,4,2.2,aco),(16,45,1.8,1.6,ferro),
                      (61,5,2,9,ferro),(66,2,10,10,ouro),(68,13,7,9,aceso),
                      (81,2,11,11,ouro),(83,8,12,2,ferro),(91,6,2,0,ouro)]:
        cylinder(x,y,z*s,r*s,h*s,c,8,r1*s)
    for i in range(4):
        a=i*pi/2+pi/4
        beam((x+7*s*cos(a),y+4*s*sin(a),68*s),
             (x+9*s*cos(a),y+5.6*s*sin(a),81*s),.73*s,ferro)
    shadow(x,y,.68,s*11,s*6,.46)


def retorcida(x,y,s):
    # Raízes grossas, bifurcações angulosas e pontas secas.
    tronco=0x48363a
    shadow(x,y,.6,33*s,15*s,.55)
    for j in range(7):
        a=tau*j/7
        beam((x,y,25*s),(x+s*u(19,35)*cos(a),y+s*u(12,17)*sin(a),-2),7*s,tronco,7,.65*s)
    def ramo(p,a,f,r,n):
        for t in (.6,.4):
            a+=u(-.42,.42)
            q=(p[0]+sin(a)*f*t,p[1]+u(-.22,.22)*f*t,p[2]+cos(a)*f*t)
            beam(p,q,r,tint(tronco,u(.77,1.18)),7,r*(.72 if n else .32))
            p=q
            r*=.78
        if n:
            for j in (-1,1):ramo(p,a*.66+j*u(.38,.89),f*u(.62,.85),r,n-1)
    ramo((x,y,0),u(-.3,.3),48*s,10*s,4)
    for d in (-1,1):ramo((x,y,24*s),d*.91,39*s,4.2*s,3)


def campa(x,y,s,cruz=True):
    shadow(x,y,.61,24*s,12*s,.56)
    box(x,y,2*s,27*s,15*s,5*s,0x343e44)
    box(x,y,6*s,23*s,12*s,5*s,0x657272)
    if cruz:
        box(x,y,21*s,7*s,9*s,28*s,0x879087)
        box(x,y,27*s,22*s,8*s,6*s,0x909585)
    else:
        box(x,y,16*s,19*s,10*s,18*s,0x788283)
        beam((x,y-5*s,25*s),(x,y+5*s,25*s),9.5*s,0x77888a,14)
        for j in range(3):box(x,y+5.1*s,(15+3*j)*s,(8+j)*s,.34,s,0x3a4c50)
    for i in range(9):grass(x+u(-15,15)*s,y+u(2,7)*s,u(.7,1.7)*s,.46,.17)


def gradil(pts,s=1):
    for a,b in zip(pts,pts[1:]):
        l=hypot(b[0]-a[0],(b[1]-a[1])/.6)
        for z,r,c in [(6,6,ferrugem),(11,2,0xa05d3b),(24,1.3,ferro)]:
            beam((*a,z*s),(*b,z*s),r*s,c)
        n=ceil(l/(8*s))
        for j in range(n):
            x,y=entre(a,b,j/n)
            h=u(28,33)*s
            cylinder(x,y,0,.92*s,h,ferro,6)
            cylinder(x,y,h,2.1*s,6*s,bronze,6,.12)
        for x,y in (a,b):
            box(x,y,15*s,10*s,14*s,30*s,0x594745)
            for h,w,c in [(3,13,ferro),(28,12,bronze),(32,13,aco)]:
                box(x,y,h*s,w*s,w*s*1.3,3*s,c)


def palmas(x,y,z,s):
    for j in range(12):
        a=tau*(j+u(-.22,.22))/12
        l=s*u(33,71); h=s*u(9,28); w=u(7,14)*s
        c=pick([0x51823f,0x417946,0x72a949,0x326b40,0x9bbd3e])
        def v(t,d):
            return (x+l*t*cos(a)-sin(a)*d,y+.6*(l*t*sin(a)+cos(a)*d),
                    z+h*sin(pi*t*.92)-t*t*.23*l-abs(d)*.47)
        for i in range(9):
            t=i/9;r=t+1/9
            for lado in (-1,1):
                k=w*lado*u(.8,1.08)*sin(pi*(t+r)*.5)**.66
                quad(v(t,0),v(r,0),v(r+.06,k*.78),v(t+.08,k),tint(c,1+.11*lado))
            beam(v(t,0),v(r,0),.54*s,tint(c,1.33),4)


def caminho():
    norte=[(0,150),(207,157),(300,138),(402,72),(555,82),(640,68)]
    oeste=[(83,151),(233,181),(276,86),(355,91),(421,64),(520,127),(602,157),(667,244),(767,143)]
    leste=[(65,692),(125,609),(214,526),(313,442),(405,489),(454,417),(540,517),(611,360),(674,299),(771,224)]
    def corredor(x,y):
        return min(x-curva(oeste,y),curva(leste,y)-x,y-curva(norte,x))+sin(x*.095-y*.077)*7+7*cos(.11*y)
    def cor(x,y):
        k=corredor(x,y)
        b=.51+.18*sin(.031*x+.074*y)+.14*sin(.017*y+.011*x)+.05*sin(y*.28)
        areia=mix(0xe7a967,0xffe9ac,b)
        grama=mix(0x76a741,0xbedb58,b)
        grama=mix(mata,grama,(y-curva(norte,x)+27)/53)
        return mix(grama,areia,(k+24)/28)
    tapete(cor)
    for j in range(3450):
        x,y=u(-3,646),u(1,765)
        g=corredor(x,y)
        if g<0 and not (y>711 and 130<x<294 or x>607 and y<253 or hypot(x-210,y-652)<15):
            grass(x,y,u(.62,2.06),u(.92,1.16) if y>185 else u(.39,.72))
            if j%24==0:flowers(x,y,1.2,pick((0xffd87c,0xffe1ce,0x9fcceb)))
        elif j%2==0:
            r=u(.24,2.1)
            tri((x,y,.07),(x+r*1.7,y-r*.37,.06),(x+.9*r,y+.72*r,.09),pick((0xe6b376,0xc89860,0xffedbe)))
            if j%13==0:pedra(x,y,0,2*r,r,r,0xab8058)
    for p in [(188,58,.9),(270,72,1.1),(136,88,.8),(549,37,1)]:campa(*p,False)
    for p in [(66,111,.86),(306,35,.96),(492,28,.66),(603,29,.71)]:retorcida(*p)
    gradil([(-9,122),(64,131),(141,136),(217,126),(275,113),(320,99),(359,78)])
    gradil([(437,67),(507,66),(571,63),(646,48)])
    for x,y in [(151,126),(591,53),(359,78),(437,67)]:poste(x,y,.78)
    for x,y,r,d,h in [(8,215,92,69,150),(51,231,70,50,105),(136,241,49,29,42),
                       (-13,323,72,63,108),(31,315,47,26,58),(-8,422,73,102,173),
                       (5,521,70,105,137),(25,639,80,88,119),(25,733,80,71,126),
                       (572,360,60,79,82),(606,386,57,68,105),(526,358,32,64,76),
                       (661,453,57,93,129),(650,574,58,87,148),(612,715,85,62,75),
                       (586,777,122,96,142),(470,753,86,76,84)]:
        shadow(x,y,.28,1.29*r,1.15*d,.57)
        c=pick([0x93512d,0xa76431,0xad6f34,0xb57735])
        for i in range(3):
            pedra(x,y,i*.302*h,r*(1-i*.07),d*(1-i*.07),.405*h,tint(c,.68+i*.27))
        for j in range(5):
            a=u(0,tau)
            xx,yy=x+.9*r*cos(a),y+.86*d*sin(a)
            if corredor(xx,yy)<-7:
                k=u(4,14)
                pedra(xx,yy,.09,k,.65*k,k*1.1,tint(c,u(.7,1.25)))
                if j%2:bush(xx,yy,.52,.79)
        if y>325:palmas(x,y,h*1.025,.72)
    for x,y,s in [(96,681,.48),(386,744,1.27),(485,694,1.1),(365,804,1.08),(425,781,1.6),(68,472,.74),
                  (64,582,.95),(613,535,.58),(581,581,.99),(405,692,1.09),(71,261,.61)]:
        bush(x,y,s*1.51,.68)
        palmas(x,y,19*s,s)
    salvar("terra1",640,768)


if __name__=="__main__":
    caminho()

