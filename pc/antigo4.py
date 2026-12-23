"""KODA04, ravina das engrenagens. Gerar com python -B pc/antigo4.py.

Vocabulário de pedra estratificada, capim e engrenagens dos mapas KODA04–08.
O limiar oblíquo do campo 51 cruza a trilha sudeste em direção à zona rápida.
"""
from math import sin,cos,pi,tau,hypot,ceil
from random import Random
from loja2 import salvar,mix,ferro,ouro,bronze,mel,escuro,aco,porca
from scene import ball,beam,tri,quad,shadow,cylinder,box,tint,ring
from canion2 import entre
from savana5 import pedra
from gramado import grass,flowers
from fabrica3 import curva
rng=Random(8304)
u,pick=rng.uniform,rng.choice
ardosia=0x465766
musgo=0x80914d
pedra_clara=0x938970
cobre=0xad6636
patina=0x437368
folha=0x739138
osso=0xd6b78b
medula=0x724438


def capim(x,y,s,z=0,c=folha):
    for j in range(13):
        a=tau*(j+u(-.33,.33))/13
        l=u(6,22)*s; h=u(9,26)*s; w=u(1.1,3.5)*s
        cor=tint(c,u(.58,1.28))
        def p(t,v=0):
            return x+l*t*cos(a)-v*sin(a),y+.6*(l*t*sin(a)+v*cos(a)),z+h*(t+.23*sin(t*pi))-.5*abs(v)
        for d in (-1,1):
            v=w*d
            quad(p(.08),p(.42),p(.42,v),p(.08,v*.42),tint(cor,.68+.18*d))
            tri(p(.42),p(.42,v),p(1),tint(cor,1.1+.16*d))


def terra(w,h,trilhas):
    # Centro e largura de cada trecho interpolados ao longo da trilha.
    trechos=[]
    for pts in trilhas:
        for (x,y,r),(x1,y1,r1) in zip(pts,pts[1:]):
            a=x1-x; b=y1-y
            trechos.append((x,y,r,a,b,r1-r,1/(a*a+b*b)))
    def margem(x,y):
        d=2048.
        for x0,y0,r,a,b,dr,m in trechos:
            k=min(1.,max(0.,((x-x0)*a+(y-y0)*b)*m))
            d=min(d,hypot(x-x0-k*a,y-y0-k*b)-r-k*dr)
        return d+8*sin(.071*x+.12*y)+5*cos(.153*x-.11*y)
    ant=[]
    for y in range(-18,h+18,6):
        f=[(x+u(-2.6,2.6),y+u(-1.8,1.8),0) for x in range(-20,w+21,9)]
        for a,b,c,d in zip(ant,ant[1:],f[1:],f):
            if rng.random()>.5:a,b,c,d=b,c,d,a
            for q in ((a,b,c),(a,c,d)):
                xx,yy,_=(sum(v)/3 for v in zip(*q))
                k=.53+.18*cos(.063*xx-.026*yy)+.13*sin(.026*xx+.058*yy)+.09*sin(.18*yy+.12*xx)
                v=margem(xx,yy)
                cor=mix(mix(0xc69964,0xf2dc9a,k),mix(0x678842,0xb9c567,k),(v+74)/105)
                tri(*q,tint(cor,u(.949,1.05)))
        ant=f
    for _ in range(w*h//174):
        x,y=u(1,w),u(1,h)
        d=margem(x,y)
        if d>u(-56,17):
            grass(x,y,u(.54,1.22),u(.77,1.09))
            if rng.random()<.027:flowers(x,y,.8,pick([0xe8b244,0xffedb0,0xe78861]))
        else:
            r=u(.37,2.11)
            tri((x,y,.06),(x+1.8*r,y-.66*r,.08),(x+1.38*r,y+.62*r,.07),pick((0xbfa56c,0xf4dfae,0xf4d399,0xc2b46f)))
    for _ in range(w*h//5700):
        x,y=u(2,w-3),u(6,h)
        c=pick([0x7d8860,0x987855,0xb18a5b,0xc8b383])
        for j in range(5):
            a=x+u(-9,9); b=y+u(-6,6); r=u(.5,4.53)/(1+.55*j)
            pedra(a,b,0,r,r*.67,r*.76,tint(c,u(.7,1.08)))
            shadow(a,b,.23,r*1.6,r*.96,.44)
    for _ in range(w*h//4300):
        x,y=u(1,w-1),u(6,h-1)
        for j in range(6):
            a=x+u(3,7);b=y+u(-4,4)
            tri((x,y,.16),(x+u(-.69,.49),y+.67,.16),(a,b,.14),0xad925e)
            x,y=a,b


def escarpa(linha,dx,dy,c=ardosia,fecha=False):
    # Faixas de xisto com perfis diferentes por coluna e borda de musgo.
    pts=[]
    for a,b in zip(linha,linha[1:]):
        n=ceil(hypot(a[0]-b[0],a[1]-b[1])/16)
        for i in range(n):pts.append(entre(a,b,i/n))
    pts.append(linha[-1])
    colunas=[(x,y,h*u(.93,1.07),u(-6,6),u(-4,4),u(.72,1.24)) for x,y,h in pts]
    ant=[]
    for k,brilho in [(-.13,.55),(.04,.67),(.21,.88),(.25,.68),(.31,.82),(.56,.95),
                     (.59,.61),(.64,1),(.87,.87),(.91,.79),(.96,.89),(1,1.09)]:
        f=[]
        for x,y,h,a,b,v in colunas:
            z=h*k+u(-.027,.027)*h
            f.append((x+a+u(-3,3)+max(0,k)*dx*.20,y+b+u(-2,2)+k*k*dy*.075,z))
        if ant:
            for i in range(1,len(f)):
                a,b,d,e=ant[i-1],ant[i],f[i],f[i-1]
                cor=tint(mix(c,musgo,(k-.76)*3.9),colunas[i][5]*brilho)
                tri(a,b,d,cor)
                tri(d,e,a,tint(cor,u(.86,1.15)))
        ant=f
    topos=f
    for i in range(1,17):
        f=[(x+dx*i/16,y+dy*i/16,z+u(-1,1)) for x,y,z in topos]
        if fecha:
            a,b=ant[-1],f[-1]
            quad(a,b,(*b[:2],-1),(*a[:2],-1),tint(c,.86))
        for a,b,d,e in zip(ant,ant[1:],f[1:],f):
            cor=tint(musgo,u(.85,1.14))
            tri(a,b,d,cor);tri(d,e,a,tint(cor,.96))
            if i<=2:
                for _ in range(3):
                    x,y,z=entre(entre(a,b,u(0,1)),entre(e,d,u(0,1)),u(0,1))
                    grass(x,y,u(1,1.71),.86,z)
                if rng.random()<.32:capim(*a[:2],u(.51,1.19),a[2])
        ant=f
    for x,y,h,a,b,v in colunas:
        shadow(x,y,.38,33,15,.53)
        if rng.random()>.35:
            w=u(4,13)
            pedra(x,y,0,w,.76*w,u(.42,1.2)*w,tint(c,1.23))
        if rng.random()<.39:capim(x,y,u(.53,.83))


def roda(x,y,z,r,n=12,cor=cobre):
    # Roda dentada vertical com cubo, raios, dentes e rebites salientes.
    def p(a,s,prof=0):
        return x+r*s*cos(a),y+prof*r,z+r*s*sin(a)
    beam((x,y-r*.76,z),(x,y,z),r*.61,ferro,12)
    for j in range(n):
        a=tau*j/n
        for k in (0,.5):
            b=a+k*tau/n; d=b+pi/n
            cor1=tint(cor,u(.85,1.06))
            for l,h,v in [(.63,.67,0),(.67,.85,.045),(.85,.88,.029)]:
                quad(p(b,l,v),p(d,l,v),p(d,h,v),p(b,h,v),cor1)
            quad(p(b,.88,.029),p(d,.88,.029),p(d,.88,-.19),p(b,.88,-.19),bronze)
        b=a+.53*pi/n;d=a-.53*pi/n
        for v in [-.15,.047]:
            quad(p(b,.83,v),p(d,.83,v),p(d,1,v),p(b,1,v),cor1)
        for v in (b,d):quad(p(v,.83,.047),p(v,1,.047),p(v,1,-.15),p(v,.83,-.15),bronze)
        quad(p(b,1,.047),p(d,1,.047),p(d,1,-.15),p(b,1,-.15),tint(cor1,1.19))
        if j%2==0:
            beam((x,y,z),p(a,.75),r*.09,cor,6)
            porca(*p(a,.76,.048),r*.053,mel)
    for v,l,c in [(.059,.28,bronze),(.11,.21,ouro),(.14,.14,ferro)]:
        beam((x,y-r*.14,z),(x,y+v*r,z),r*l,c,8)


def cano(pts,r,c=patina):
    curva(pts,r,c,12)
    for a,b in [(pts[0],pts[1]),(pts[-1],pts[-2])]:
        beam(a,entre(a,b,.25),r*1.39,bronze,12)
        beam(entre(a,b,.11),entre(a,b,.21),r*1.42,ouro,12)


def ravina():
    terra(768,640,[[(762,495,69),(545,361,82),(438,259,138),(202,1,63)],
                   [(8,568,86),(387,312,97),(642,114,59)]])
    escarpa([(-27,473,211),(127,393,218),(233,325,191),(308,283,156),
             (211,166,157),(100,98,110),(54,1,93)],-541,-8)
    escarpa([(282,-18,149),(362,62,172),(445,119,179),(516,118,155),
             (584,58,131),(663,22,136)],-9,-204)
    escarpa([(803,76,184),(791,166,177),(739,270,129),(691,322,98),
             (763,375,111),(823,402,148)],348,9)
    for x,y,z,r in [(165,383,87,41),(222,347,61,23),(471,125,124,47),
                     (742,281,102,34),(705,314,79,22)]:
        roda(x,y,z,r,14)
    for j in range(3):
        x=88+21*j
        cano([(x,403-12*j,0),(x+8,406-12*j,52),(x+4,402-12*j,86),
              (x,360-12*j,111),(x,308-12*j,112)],7)
    for x,y,r in [(254,304,11),(37,448,9),(449,125,13),(719,298,7)]:
        cano([(x,y,0),(x+6,y-3,97),(x+(-29 if x<640 else 21),y-32,119),(x+(-59 if x<640 else 58),y-66,123)],r)
    for z in (19,48):
        cano([(555,76,z),(590,64,z),(650,64,z),(727,111,z),(784,140,z)],6)
    for x,y in [(590,68),(652,66),(733,107)]:
        cylinder(x,y,0,6,59,ferro,8)
        ring(x,y,55,6,1.69,ouro)
    for x,y,s in [(86,614,1.73),(52,568,.94),(119,596,1),(246,428,.69),
                  (491,159,.44),(601,348,.89),(329,297,.43),(450,521,1.3)]:
        capim(x,y,s)
    for _ in range(570):
        x=u(-21,789)
        y=u(max(489,658-.30*x,487+.68*(x-557)),815)
        if y<679:capim(x,y,u(.61,1.57),0,pick([musgo,0x426f40,0x749739]))
    salvar("antigo4",768,640)


if __name__=="__main__":
    ravina()

