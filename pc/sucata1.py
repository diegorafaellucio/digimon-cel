"""GOMI01 • Passarela da Sucata. Gerar com python -B pc/sucata1.py."""
from math import cos, sin, pi, tau, hypot
from random import Random
from loja2 import scene, salvar, mix, porca, ferro, aco, estanho, ouro, bronze, mel, aceso
from fabrica11 import p, duto, lampada, roda, grade, interp, tacha, ventoinha
from scene import quad, tri, ball, box, beam, cylinder, ring, tint, shadow

rng=Random(164)
u,escolha=rng.uniform,rng.choice
azul,oleo,opala,ferroso=0x316977,0x142435,0x69efe3,0xa54f2d
vermelho,fogo=0xd73327,0xff8450


def cabo(a,b,flecha,raio,c):
    def ponto(t):
        x,y,z=interp(a,b,t)
        return p(x,y+4*t*(1-t)*flecha,z)
    for i in range(12):
        beam(ponto(i/12),ponto((i+1)/12),raio,c,6)


def retalho(x,y,z,r):
    # Restos de trilhos, chapas e flanges caídos no vão entre os pisos.
    c=escolha([0x5f4645,0x42535b,0x325560,0x76452f,0x895938,0x333745])
    a=u(-pi,pi)
    modo=rng.randrange(7)
    if modo<3:
        box(*p(x,y,z),r*1.8,r*u(.31,1.5),r*u(.12,.6),c,a)
    elif modo<5:
        x2,y2=x+cos(a)*2*r,y+sin(a)*1.3*r
        duto([(x,y,z),(x2,y2,z+3)],r*u(.12,.36),c,modo==3)
    elif modo==5:
        t,v,h=p(x,y,z)
        cylinder(t,v,h,r*.74,r*.6,c,10)
        cylinder(t,v,h+r*.61,r*.51,1,oleo,9)
        ring(t,v,h+r*.62,r*.68,1.5,aco,10)
    else:
        for i in range(4):
            box(*p(x+i*r*.26,y-i*r*.15,z),r*.2,r*.91,r*.25,c,a)


def maquina(x,y,z,w,h,c,vent=True):
    box(*p(x,y+4,z-7),w,22,h,ferro)
    box(*p(x,y,z),w*.95,18,h*.96,c)
    box(*p(x,y+11,z+1),w*.77,6,h*.69,oleo)
    yy=y+.8*z
    if vent:
        for j in range(8):
            box(x,yy+16,z+(j-3.5)*h*.078,w*.72,4,h*.049,tint(aco,1+j*.066))
    else:
        box(x,yy+15,z+2,w*.71,4,h*.58,azul)
        for i in range(4):
            box(x-w*.27,yy+18,z+(i-1)*h*.104,w*.056,3,h*.067,opala if i<2 else aco)
    for k in [-1,1]:
        for t in [-1,1]:
            porca(x+w*.43*k,yy+10,z+t*h*.31,1.85)


def luz(a,b,r,c):
    for de,ate,raio,cor,h in [(0,1,1.25,ferro,0),(.055,.945,1.07,c,1.6),(.088,.909,.72,0xfaffeb,2.6)]:
        def v(t):
            x,y,z=interp(a,b,t)
            return p(x,y,z+h*r)
        beam(v(de),v(ate),r*raio,cor,10)


def chapa(a,b,c,d,z,cor,friso=False):
    def v(s,t,h=0):
        return p(*interp(interp(a,b,s),interp(d,c,s),t),z+h)
    corners=[v(0,0),v(1,0),v(1,1),v(0,1)]
    for i in range(4):
        x,y,_=corners[i-1]
        x2,y2,_=corners[i]
        quad(corners[i-1],corners[i],(x2,y2,z-6),(x,y,z-6),ferro)
        beam(corners[i-1],corners[i],.71,tint(cor,1.28),5)
    # O desgaste acompanha os eixos de cada chapa solta.
    n=8
    for i in range(n):
        for j in range(n):
            co=tint(cor,u(.974,1.034)+.07*cos(tau*(i+j*.28)/9))
            quad(v(i/n,j/n),v((i+1)/n,j/n),v((i+1)/n,(j+1)/n),v(i/n,(j+1)/n),co)
    for i in range(56):
        s,t=u(.05,.91),u(.05,.91)
        tri(v(s,t,.1),v(s+u(.01,.08),t,.1),v(s-.01,t+u(.002,.017),.1),
            mix(cor,escolha([0x713d29,0x65433b,0xf5e5c9]),u(.18,.48)))
    for s in (.05,.95):
        for t in (.08,.92):
            cylinder(*v(s,t),1.58,.57,ferro,6)
            cylinder(*v(s,t,.57),1.24,.62,estanho,6)
    if friso:
        for k in range(friso):
            t=(k+.5)/friso
            beam(v(.1,t),v(.9,t),1.95,aco,6)
            beam(v(.101,t-.005,.95),v(.897,t-.005,.95),1.34,tint(cor,1.15),6)


def ponte():
    # Perfis lidos nas extremidades da grade. A rampa vence a vala ao sul.
    secoes=[(115,306,452),(158,276,453),(248,246,429),(263,276,495),
            (344,263,481),(356,250,431),(424,239,429),(433,182,431),
            (504,182,427),(508,233,427),(545,223,425),(552,107,429),
            (607,94,415),(717,58,240),(827,21,197),(917,-19,182),(1043,-54,153)]
    for i,((y,l,r),(b,x,v)) in enumerate(zip(secoes,secoes[1:])):
        a0,a1,a2,a3=(l,y),(r,y),(v,b),(x,b)
        chapa(a0,a1,a2,a3,-3+i*.05,0x637885 if i<12 else 0x819093)
        for a,q in ((a0,a3),(a1,a2)):
            beam(p(*a,-9),p(*q,-9),7,ferro,7)
            beam(p(*a,-1),p(*q,-1),2.55,estanho,7)
        if i<12:
            for k in range(1,(b-y)//12):
                t=(k*12)/(b-y)
                beam(p(*interp(a0,a3,t),-.8),p(*interp(a1,a2,t),-.8),1.46,aco,5)
    for i,pts in enumerate([
        ((378,151),(437,146),(434,175),(369,179)),
        ((294,182),(349,156),(424,197),(376,221)),
        ((280,193),(355,201),(343,251),(251,243)),
        ((290,284),(345,253),(386,287),(335,311)),
        ((408,265),(482,269),(443,338),(377,325)),
        ((339,355),(431,377),(416,452),(294,435)),
        ((184,438),(307,428),(418,450),(404,516)),
        ((144,483),(303,465),(284,565),(142,542)),
        ((207,585),(326,491),(434,542),(322,655)),
    ]):
        chapa(*pts,.23+i*.21,[0xc3a680,0x94a9a9,0xe3ba81,0x989f92][i%4])
    for a,b,c,d,k in [
            ((104,545),(246,566),(218,693),(71,678),9),
            ((71,678),(218,693),(195,835),(19,804),9),
            ((19,804),(195,835),(146,1066),(-65,1036),11)]:
        chapa(a,b,c,d,.18,0xa1b1ae,k)
        for l,r in [(a,d),(b,c)]:
            for h,rad,co in [(0,5.7,ferro),(1.4,3.8,aco),(2,.71,estanho)]:
                beam(p(*l,h),p(*r,h),rad,co,7)
            for t in [.09,.34,.59,.84]:
                s=interp(l,r,t)
                cylinder(*p(*s,4.5),2.72,1.4,bronze,6)


def balizas():
    # Cerca amarela vista de cima e faróis giratórios vermelhos.
    pontos=[(190,1045),(348,1022),(447,958),(561,921)]
    for (x,y),(a,b) in zip(pontos,pontos[1:]):
        for z in [-13,-5,43]:
            beam((x,y,z),(a,b,z),1.88,ouro,7)
        grade((x,y,-9),(a,b,-9),(a,b,43),(x,y,43),14,5,aco)
        for k in range(16):
            def v(s,z):return (*interp((x,y+4),(a,b+4),s/16),z)
            quad(v(k,5),v(k+1,5),v(k+.33,30),v(k-.67,30),oleo if k%2 else mel)
    for x,y in pontos:
        cylinder(x,y,-25,4.1,77,ouro)
        for z,c in [(47,ferro),(50,vermelho),(54,fogo),(57,vermelho)]:
            cylinder(x,y,z,7,3.4,c,16)
        ball(x,y,61,6,4,4,fogo)
        ball(x-2,y+2,62,2,1,2,aceso)


def montar():
    box(275,454,-115,595,1210,5,oleo)
    for i in range(890):
        x,y=u(-17,538),u(-21,1042)
        retalho(x,y,u(-89,-49),u(9,39))
    # Classificador à esquerda, pistões, suportes e velho motor.
    for x,y,z,w,h,co in [(55,96,36,147,182,azul),(178,135,47,74,153,bronze),
                        (93,317,39,184,154,0x966143),(39,466,19,109,134,azul),
                        (484,490,29,101,117,0x725042),(488,98,22,78,94,ferro),
                        (278,792,-13,83,102,0x8c5932)]:
        maquina(x,y,z,w,h,co,co!=azul)
    for x,y,z,r in [(206,113,64,44),(173,248,62,30),(18,398,54,45),
                    (195,490,6,30),(472,536,44,39),(355,739,-11,71),
                    (310,846,4,36),(467,812,23,42),(45,574,21,43),(498,242,31,26)]:
        roda(x,y,z,r,escolha([bronze,ferroso,azul,aco]))
    for x,y,r in [(93,470,11),(255,698,22)]:
        lampada(x,y,27,r,mel)
    for i in range(3):
        duto([(21+i*22,-20,68),(26+i*21,138,62),(138+i*21,225,58),(158+i*22,321,47)],8+i*3,escolha([aco,bronze,azul]))
        duto([(434+i*24,846,-17),(402+i*21,711,-21),(265+i*24,641,-30)],10,aco if i==1 else bronze)
    for x,y in [(182,331),(164,347),(110,524),(581,418),(470,62)]:
        cabo((x-132,y-80,39),(x+34,y-103,66),126,2.6,oleo)
    ponte()
    # Viga diagonal embaixo da travessia, evitando ocultar os atores.
    for x,y in [(3,185),(431,370)]:
        a,b=(x,y,31),(x+114,y+53,25)
        for d in [0,43]:
            beam(p(x,y+d,28),p(x+114,y+53+d,29),4.72,bronze,5)
        for i in range(6):
            h=i%2*43
            beam(p(x+19*i,y+8.8*i+h,27),p(x+19*i+19,y+8.8*i+52-h,27),2.9,aco,5)
    # Boca do túnel, faixas de segurança e pares de faróis.
    box(*p(380,55,-7),149,5,211,0x0b1623)
    for x in (303,449):
        box(x,122,49,16,18,129,ferro)
        for i in range(8):
            box(x,123,9+i*14,19,19,4.1,bronze)
        luz((x,58,126),(x,106,126),2.8,opala)
    box(376,126,122,175,28,32,azul)
    for y in [25,33]:
        beam(p(288,y,144),p(464,y,144),2.1,ouro)
    for x,y in [(277,181),(439,167),(117,552),(408,640),(209,766),(169,927)]:
        lampada(x,y,-1,6.6,mel)
    for x,y,r in [(196,490,33),(255,699,32),(438,169,20),(304,123,25),(450,123,25)]:
        shadow(x,y,4,r,r*.58,.58)
    for a,b in [((424,349,2),(416,438,2)),((212,696,5),(201,777,5)),
                ((126,549,5),(216,561,5)),((306,127,2),(442,127,2))]:
        tacha(a,b,6,mel)
    balizas()
    salvar("sucata1",512,1024)


if __name__=="__main__":
    montar()
