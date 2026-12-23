"""Mangue de Betamon, Selva Tropical TROP04 (área 15), 768 × 640.
Gerar com python -B pc/tropical4.py. O solo fica em z=0. A superfície da
água e as raízes expostas descem até z=-36. Nenhuma textura projetada.
"""
from math import sin, cos, tau, hypot, pi
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / 'src' / 'maps'))
import scene
from scene import beam, ball, cylinder, shadow, tri, quad, tint
from gramado import grass, flowers
from arvores import _tuft as copa

W, H = 768, 640
rng = Random(150409)
u, pick = rng.uniform, rng.choice
agua = -36


def mix(a, b, k):
    k = min(1., max(0., k))
    return sum(round((a >> i & 255) * (1-k) + (b >> i & 255)*k) << i for i in (0,8,16))


def entre(a,b,t):
    return tuple(i+(j-i)*t for i,j in zip(a,b))


def facho(x,y):
    return .5 + .21*cos(x*.027+y*.054)+.16*sin(x*.066-y*.044+cos(y*.046))+.09*cos(x*.146+y*.128)


def losango(x,y,z,r,h,c):
    quad((x-r,y,z),(x-.22*r,y-h,z),(x+r,y+.26*h,z),(x+.14*r,y+h,z),c)


def arco(x,y,z,r,cor,g=.75):
    ini=u(0,tau)
    n=25
    for k in range(n):
        if k in (6,7,8,9,12,16,17,22):continue
        def p(i,h):
            a=ini+tau*i/n
            return x+(r+h)*cos(a),y+.44*(r+h)*sin(a),z
        quad(p(k,0),p(k+1,0),p(k+1,g),p(k,g),cor)


# Água funda azul-petróleo, reflexos de copa e riscos de luz.
ant=None
for y in range(-50,660,6):
    nova=[(x+u(-3.5,3.5),y+u(-1.4,1.4),agua) for x in range(-17,800,13)]
    if ant:
        for a,b,c,d in zip(ant,ant[1:],nova[1:],nova):
            for face in ((a,b,c),(c,d,a)):
                x0,y0,z0=(sum(v)/3 for v in zip(*face))
                k=.45*facho(x0,y0)+.22*sin(.024*x0+.042*y0)+.16*sin(.145*y0+.01*x0)
                k+=.17*cos(x0*.055+y0*.017)+.13*sin(.38*y0-.017*x0)
                tri(*face,mix(0x0b3852,0x2eada3,k+.24))
    ant=nova
for _ in range(1204):
    x,y=u(-2,769),u(-31,612)
    r=u(1.2,9.2)
    losango(x,y,agua+.08,r,u(.22,.85),pick([0x32a599,0x146a78,0x134757,0x45c4be,0x7ae3c3]))
    if rng.random()<.094:
        for a,b in ((.44,2.36),(2.9,.38)):
            losango(x,y,agua+.16,a,b,0xdbfff0)


# Cada seção dá y, limite esquerdo e limite direito do patamar no piso.
# A clareira do nordeste reserva o ponto (499,104) de Betamon.
ne=[(62,507,568),(69,447,616),(78,422,662),(91,389,693),(119,374,718),
    (154,383,744),(188,423,752),(214,449,739),(235,459,723),(243,464,667),
    (249,493,642),(252,542,580)]
no=[(51,208,277),(57,186,303),(70,162,324),(86,147,343),(104,149,339),
    (119,146,328),(133,157,307),(143,195,273),(146,215,242)]
oeste=[(151,109,175),(161,56,193),(178,35,237),(196,35,256),(215,18,260),
       (232,20,251),(255,32,235),(273,61,220),(285,102,197),(292,127,172)]
sul=[(271,429,504),(282,387,551),(300,330,619),(320,297,646),(350,292,686),
     (378,284,694),(395,299,700),(433,321,706),(460,306,697),(474,269,685),
     (483,246,681),(510,209,667),(539,194,631),(567,185,610),(580,178,560),
     (629,162,583),(668,164,590)]


def corte(ilha,y):
    for a,b in zip(ilha,ilha[1:]):
        if y<=b[0]:
            return entre(a[1:],b[1:],max(0,(y-a[0])/(b[0]-a[0])))
    return ilha[-1][1:]


def margem(ilha,x,y):
    l,r=corte(ilha,y)
    return min(x-l,r-x,1.5*(y-ilha[0][0]),1.5*(ilha[-1][0]-y))


def cor_piso(x,y,d):
    k=facho(x,y)
    # Húmus sob o tapete de musgo, terra aparente no eixo das passagens.
    c=mix(0x815039,0xe5b965,k)
    musgo=mix(0x277253,0x99bd46,k+.12)
    p=.50+.24*cos(.036*x-.059*y)+.17*sin(.085*y+.088*x)+.081*sin(.21*x+.17*y)
    return mix(c,musgo,max((37-d)/46,(p-.53)*1.5))


def ilha(pontos):
    # Topo triangulado em carreiras irregulares; a mesma beirada forma o
    # barranco lateral, sem frestas entre o chão e as raízes.
    malha=[]
    y0,y1=pontos[0][0],pontos[-1][0]
    n=round(max(b-a for y,a,b in pontos)/7)
    ys=[]
    for a,b in zip(pontos,pontos[1:]):
        q=max(1,round((b[0]-a[0])/4.7))
        ys.extend(a[0]+(b[0]-a[0])*i/q for i in range(q))
    for y in ys+[y1]:
        l,r=corte(pontos,y)
        l+=u(-3,3)
        r+=u(-3,3)
        linha=[]
        for i in range(n+1):
            f=i in (0,n)
            t=(i+(0 if f else u(-.29,.29)))/n
            x=l+(r-l)*t
            linha.append((x,y+(u(-1,1) if y not in (y0,y1) else 0),u(-.17,-.02)))
        if malha:
            for a,b,c,d in zip(malha[-1],malha[-1][1:],linha[1:],linha):
                if rng.random()<.5:a,b,c,d=b,c,d,a
                for triade in ((a,b,c),(a,c,d)):
                    tx,ty,_=(sum(t)/3 for t in zip(*triade))
                    tri(*triade,tint(cor_piso(tx,ty,margem(pontos,tx,ty)),u(.956,1.041)))
        malha.append(linha)
    borda=malha[0][:-1]+[l[-1] for l in malha[:-1]]+malha[-1][:0:-1]+[l[0] for l in malha[:0:-1]]
    ant=None
    for x,y,z in borda+[borda[0]]:
        nova=[(x,y,z),(x,y,-3),(x+u(-2,2),y+u(-2,2),u(-15,-7)),(x+u(-5,5),y-4,-39)]
        if ant:
            for i,c in enumerate((0x60843c,0x79452e,0x442e32)):
                quad(ant[i],nova[i],nova[i+1],ant[i+1],tint(c,u(.74,1.23)))
            if rng.random()<.39:
                for _ in range(4):
                    dx=u(-2,3)
                    tri((x+dx,y+.43,-.11),(x+dx+1.8,y+.6,-1),(x+dx+u(-3,3),y+2,u(-6,-21)),
                        pick([0x2a7141,0x579136,0x86a739]))
        else:inicial=nova
        ant=nova
    for i in (0,1,2):
        quad(ant[i],inicial[i],inicial[i+1],ant[i+1],0x593a31)

    # Serrapilheira de duas faces e nervuras centrais.
    for _ in range(int((y1-y0)*n*.235)):
        y=u(y0+2,y1-2)
        a,b=corte(pontos,y)
        x=u(a+3,b-3)
        d=margem(pontos,x,y)
        k=facho(x,y)
        c=tint(pick([0xdca049,0x94643a,0x744a33,0xffbf5c,0xb7bd40,0x709e3b]),.83+.29*k)
        r=u(.66,3.9)
        t=u(-pi,pi)
        def p(j,v,h):
            return (x+r*(cos(t)*j-sin(t)*v),y+.61*r*(sin(t)*j+cos(t)*v),h)
        for lado in (-1,1):
            quad(p(-1,0,.16),p(-.23,.39*lado,.19),p(1,0,.16),p(0,0,.42),tint(c,1+lado*.13))
        if rng.random()<.33:
            for i in range(2):
                dx,dy=u(-4,4),u(-3,3)
                losango(x+dx,y+dy,.09,u(.72,3.7),u(.32,.93),tint(c,.81))
        if d<25 or (rng.random()<.16 and k>.5):
            grass(x,y,u(.67,1.19),.71+.37*k)
        if d<18 and rng.random()<.13:
            flowers(x,y,u(.79,1.19),pick([0xf9cb55,0xfff2ce,0xffab3e]))


for macico in (ne,no,oeste,sul):
    ilha(macico)


# Feixes de raízes. A face superior é rasa para a sombra do personagem
# acompanhar o piso. Fibras alternam o sentido e chegam à terra em cunha.
def ponte(a,b,largura,n,curva,onda):
    dx,dy=b[0]-a[0],(b[1]-a[1])/.60
    l=hypot(dx,dy)
    nx,ny=-dy/l,dx*.60/l
    r=largura/n
    m=round(l/6)
    def p(t,v,h):
        v=v+sin(pi*t)*curva+sin(tau*t)*onda
        return a[0]+dx*t+nx*v,a[1]+.6*dy*t+ny*v,h
    def nivel(t):
        return -.55+1.12*sin(pi*t)-max(0.,.115-min(t,1-t))*23
    for i in range(-1,n):
        ant=None
        c=pick([0x805335,0x9d653b,0x855238,0x976541,0x966039,0x996336])
        fase=u(0,tau)
        for j in range(m+1):
            t=j/m
            v=(i+.5-n*.5)*2*r
            v+=r*(.34*sin(t*tau*1.93+fase)+.62*sin(t*tau+fase))
            h=nivel(t)+1.27*cos(t*tau*1.28+fase)
            z=h-r*.67
            rr=r*(1.14+.29*sin(t*4.2+fase))
            if i==-1:
                pts=[p(t,-largura*1.15,-24),p(t,-largura*1.15,-3),
                     p(t,0,-2.45),p(t,largura*1.15,-3),p(t,largura*1.15,-24)]
                tons=[0x583534,0x54302a,0x4c3530,0x573933]
            else:
                pts=[p(t,v+rr*cos(k),z+.76*r*sin(k)) for k in (-1.6,-2.6,-3.5,-4.1,-4.7,-5.15,-5.8,-6.7,-7.9)]
                tons=[tint(c,b) for b in (.48,.62,.83,1.07,1.14,.90,.70,.54)]
            if ant:
                for q,cor in enumerate(tons):
                    quad(ant[q],pts[q],pts[q+1],ant[q+1],tint(cor,u(.93,1.11)))
            ant=pts
        if i<0:continue
        for _ in range(6):
            s=u(.12,.81)
            off=u(-.52,.59)
            ant=None
            tam=u(.03,.14)
            cerne=pick([0x583830,0xd79a50,0x5e402c,0xc79156,0x759139])
            for j in range(6):
                t=s+tam*j/5
                v=(i+.5-n*.5)*2*r+r*(off+.34*sin(t*tau*1.93+fase)+.62*sin(t*tau+fase))
                h=nivel(t)+1.27*cos(t*tau*1.28+fase)+.11*r
                w=.076*r*sin(pi*j/5)
                par=(p(t,v+w,h),p(t,v-w,h))
                if ant:quad(*ant,par[1],par[0],cerne)
                ant=par


ponte((-45,201),(129,209),69,6,-8,2.2)
ponte((113,201),(231,87),49,5,1,2)
ponte((240,92),(495,132),38,5,-13,2)
ponte((153,210),(425,319),62,6,-21,9)
ponte((523,182),(501,342),81,7,2,-4)


def curva(a,b,c,d,t):
    return tuple(p*(1-t)**3+3*q*t*(1-t)**2+3*r*t*t*(1-t)+s*t**3 for p,q,r,s in zip(a,b,c,d))


def cipó(a,b,c,d,r,cor,n=8,afinar=.12):
    ant=a
    for i in range(1,n+1):
        p=curva(a,b,c,d,i/n)
        raio=r*(1-(1-afinar)*((i-1)/n))
        beam(ant,p,raio,tint(cor,1.04-.26*i/n),6,raio-r*(1-afinar)/n)
        ant=p


# Uma bifurcação sustenta a curva sul da ponte central.
cipó((209,251,-11),(243,290,-10),(299,324,-9),(361,327,-14),12,0x754831,18,.88)


def estaca(x,y,dx,dy,r):
    c=pick([0x6f452b,0x59342b,0x654034,0x664330])
    z=u(-16,-2)
    a=(x,y,z)
    b=(x+.43*dx,y+.35*dy,z+u(-5,22))
    p=(x+dx,y+dy,agua-6)
    q=(x+1.23*dx,y+1.2*dy,z+u(-9,14))
    cipó(a,b,q,p,r,c,7,.37)
    t=curva(a,b,q,p,.54)
    cipó(t,(x+1.33*dx,y+.89*dy,-21),(x+.76*dx,y+1.49*dy,-16),
         (x+.75*dx,y+1.64*dy,agua-4),r*.48,c,6,.36)
    arco(x+dx,y+dy,agua+.18,1.72*r,0x71c4af,.54)


# Raízes aéreas nascendo da lateral de cada ilha e mergulhando no mangue.
for ilha_,n in ((ne,29),(no,16),(oeste,23),(sul,39)):
    for _ in range(n):
        y=u(ilha_[0][0],ilha_[-1][0])
        lado=pick([-1,1])
        x=corte(ilha_,y)[int(lado>0)]
        estaca(x-5*lado,y,lado*u(24,86),u(-42,39),u(3.2,8.3))
for x,y in ((42,246),(56,264),(126,287),(166,280),(235,127),(288,128),
            (677,227),(722,216),(231,251),(276,277),(334,303),(400,88)):
    for j in range(3):
        estaca(x,y,u(-64,41),u(21,68),u(4,7))


def folha(x,y,z,t,w,h,l,cor):
    c,s=cos(t),sin(t)
    def p(q,j,d):
        return x+c*l*q-s*j,y+.60*(s*l*q+c*j),z+h*(q+.27*sin(pi*q))+d
    v=[(0,.06),(.32,.91),(.66,1),(.84,.72),(1.03,.017)]
    for (k,r),(q,b) in zip(v,v[1:]):
        for d in (-1,1):
            quad(p(k,0,0),p(q,0,0),p(q,b*w*d,-b*w*.42),p(k,r*w*d,-r*w*.42),tint(cor,1.08 if d>0 else .84))
    tri(p(.18,0,.34),p(.54,-.057*w,.56),p(.99,0,.44),tint(cor,1.39))


def arvore(x,y,z,h,r,inclinacao,copa_r):
    # Sapopemas, tronco sulcado e bifurcação da árvore de mangue.
    c=pick([0x6c4536,0x684233,0x684334])
    def tronco(t):
        return (x+inclinacao*t+.22*r*sin(t*tau),y-.28*r*sin(pi*t),z+h*t)
    ant=None
    for i in range(12):
        t=i/11
        p=tronco(t)
        raio=r*(1-.53*t+.27*cos(t*pi*3)*(1-t))
        pts=[]
        for j in range(24):
            a=j*tau/24+.5*t
            k=raio*(1.08 if j%2 else .91)
            pts.append((p[0]+k*cos(a),p[1]+k*.6*sin(a),p[2]))
        if ant:
            for j in range(24):
                tom=tint(c,(.75 if j%2 else 1.04)*u(.89,1.04))
                quad(ant[j-1],ant[j],pts[j],pts[j-1],tom)
        ant=pts
    for i in range(9):
        a=tau*i/9
        dx,dy=cos(a)*r*u(1.88,2.84),sin(a)*r*u(1.13,1.77)
        t=u(.07,.24)
        p=tronco(t)
        cipó(p,(x+.31*dx,y+.31*dy,z+h*t*.19),(x+.55*dx,y+.69*dy,z+h*t*.47),
             (x+dx,y+dy,z-5),r*u(.27,.53),c)
        if z<0 or y>650:estaca(x,y,dx*1.23,dy*1.3,r*.31)
    if copa_r<=0:return
    for i in range(6):
        a=i*tau/6
        tx=x+inclinacao+cos(a)*copa_r*.61
        ty=y+sin(a)*copa_r*.36
        tz=z+h+u(-14,18)
        cipó(tronco(.53),(x+inclinacao*.59,y,z+h*.84),
             (tx,ty,tz-48),(tx,ty,tz),r*.49,c,7,.30)
        for j in range(5):
            rx=tx+u(-.31,.31)*copa_r
            ry=ty+u(-.19,.19)*copa_r
            rz=tz+u(-14,21)
            s=u(.22,.45)*copa_r
            shade=.91+(rz-z-h)*.008
            copa(rx,ry,rz,s,s*.55,s*.72,tint(pick([0x469332,0x428442,0x197659,0x83af31]),shade),s*.058,True)
            for m in range(5):
                folha(rx,ry+s*.39,rz+s*.27,m*2.39,5.1,9,u(8,18),pick([0x53983a,0x428737,0x9fc034,0x59a734]))


arvore(78,96,-34,129,16,-13,61)
arvore(244,26,-34,94,14,-18,54)
arvore(303,29,-36,201,13,-20,0)
arvore(366,52,-36,209,9,1,0)
arvore(751,242,-34,321,17,27,88)
arvore(58,566,-36,153,23,14,81)
arvore(129,670,-24,139,18,-54,77)
arvore(724,653,-36,177,23,4,81)
arvore(648,745,-36,188,24,13,92)


def samambaia(x,y,s,z=0):
    shadow(x,y,z+.09,16*s,8*s,.47)
    fase=u(0,2)
    for i in range(8):
        a=fase+2.40*i
        c=pick([0x6db133,0x238947,0x50962f,0x2b915c,0x62ae43])
        l=s*(30-i*1.61)
        h=s*(12+i*2.7)
        def p(t,k,v):
            return (x+l*t*cos(a)-sin(a)*k,y+.60*(l*t*sin(a)+cos(a)*k),
                    z+h*(t+.51*sin(pi*t))-l*t*t*.27+v)
        for j in range(10):
            t=j*.1
            q=t+.1
            quad(p(t,-.4,0),p(q,-.3,0),p(q,.3,0),p(t,.4,0),0xb9db54)
            for lado in (-1,1):
                w=lado*(1+5*sin(q*pi)**.67)*s*u(.81,1.14)
                quad(p(t,0,0),p(t+.065,w*.67,-.68),p(q+.09,w,-1.53),p(q-.003,0,0),
                     tint(c,.73+q*.52+lado*.095))
    for i in range(3):
        folha(x,y,z,fase+2.4*i,s*2.6,s*u(20,36),s*8,0xb9d945)


def touceira(x,y,s,cor,z=0):
    shadow(x,y,z+.13,12*s,6.5*s,.36)
    for i in range(10):
        folha(x,y,z,i*2.4,s*u(4,8),s*(5+i*2),s*u(10,21),pick([0x529e41,0x497c38,0x268c6a,0x499c43,0x87bf38]))
    if not cor:return
    for i in range(3):
        dx,dy=u(-7,7)*s,u(-3,3)*s
        h=u(15,26)*s
        beam((x,y,z),(x+dx,y+dy,z+h),.72,0x62a847,5,.46)
        for j in range(8):
            folha(x+dx,y+dy,z+h+j*.73*s,2.42*j,2.5*s,s*(3+j*.53),s*(7-.43*j),tint(cor,1+j*.047))
        ball(x+dx,y+dy,z+h+s*12.7,s*1.7,s*1.3,s*2.1,0xffca32,6,3)


# As folhagens altas se concentram nas margens e nas cavidades entre as pontes.
for x,y,s,z in [(137,107,.9,-14),(157,89,.6,0),(229,57,.84,0),(320,78,.65,0),
                (425,84,.88,0),(593,73,.82,0),(668,88,.93,0),(718,119,.74,0),
                (280,144,.81,-6),(315,156,.78,-23),(371,170,.93,-7),
                (429,226,1.14,-5),(435,259,1.17,-8),(416,287,.72,0),
                (21,267,.94,-4),(57,272,.69,0),(219,275,.67,0),
                (626,264,1.12,-10),(660,287,.77,-24),(355,298,.68,0),
                (286,357,1.25,-4),(303,402,.72,0),(313,442,1.23,-4),
                (282,474,.67,0),(203,541,.74,0),(185,572,.74,0),
                (690,369,.87,0),(709,435,1.1,-6),(669,493,.75,0),
                (615,549,1.22,0),(555,598,.93,0),(568,633,.91,0)]:
    samambaia(x,y,s,z)
    for i in range(2):
        touceira(x+u(-19,19),y+u(-4,7),u(.55,.85)*s,pick([0xe22c5a,0xff643a,None]),z)
for x,y in [(187,60),(264,55),(447,76),(562,65),(626,79),(687,95),
            (396,126),(81,160),(143,153),(131,285),(319,472),(230,503),
            (691,384),(664,496),(600,560),(188,606),(289,355),(322,417)]:
    for j in range(3):
        touceira(x+j*9-8,y+u(-4,5),u(.46,.87),pick([0xff9134,0xf6325a,None]))
    for i in range(19):
        flowers(x+u(-19,19),y+u(1,13),u(.72,1.31),pick([0xffc936,0xffefe0,0xff7e62]))


def vitoria(x,y,r,z,flor):
    t=u(0,tau)
    c=pick([0x258a61,0x449e4c,0x48a564,0x66a640])
    for i in range(15):
        def p(k,m,h):
            a=t+tau*k/16
            return (x+cos(a)*m*r,y+.61*sin(a)*m*r,z+h)
        tri((x,y,z),p(i,1,.41),p(i+1,1,.41),tint(c,u(.92,1.08)))
        quad(p(i,1,.41),p(i+1,1,.41),p(i+1,.95,1.14),p(i,.95,1.14),tint(c,1.36))
        if i%2==0:tri((x,y,z+.04),p(i,.79,.49),p(i+.4,.79,.49),tint(c,1.27))
    arco(x,y,agua+.22,r*1.31,0x57bbab)
    if flor:
        for i in range(15):
            folha(x,y,z+.78,i*2.4,r*.17,r*(.29+.031*i),r*(.65-.031*i),mix(0xe92b70,0xffeded,i*.103))
        ball(x,y,z+.69*r,r*.2,r*.13,r*.16,0xffcc33,7,4)


for x,y in [(36,108),(186,32),(356,177),(750,61),(700,248),
            (58,342),(158,387),(215,347),(238,411),(723,292),(748,414)]:
    for i in range(7):
        a=i*2.4
        vitoria(x+cos(a)*i*5.63,y+sin(a)*i*3.5,u(5,10) if i else 13,agua+.42+i*.18,i in (0,4))


def borboleta(x,y,z,s,cor):
    beam((x,y-1.4*s,z),(x,y+2.7*s,z+2*s),.61*s,0x172633,6,.46*s)
    for lado in (-1,1):
        def p(dx,dy,q):
            return x+dx*lado*s*(.72 if lado==1 else 1)*q,y+dy*s*q,z+dx*s*.55*q
        for w in ([(0,0),(2,-3),(5.4,-3.3),(5.8,-1),(5,1.3),(1,1.4)],
                  [(0,1),(3,1),(4.5,2),(3.2,4.5),(1,4.1),(.2,2.7)]):
            for a,b in zip(w,w[1:]+[w[0]]):
                quad(p(*a,.83),p(*b,.83),p(*b,1),p(*a,1),0x122f46)
                tri(p(2,1,.84),p(*a,.83),p(*b,.83),tint(cor,1.08 if a[0]>3 else .84))
        ball(*p(4,-1.1,1),.47*s,.31*s,.47*s,0xfff9ad,5,3)


for x,y,z,s,c in [(458,81,31,.72,0xff8127),(353,202,11,1.08,0x34daff),
                  (335,191,7,.8,0x1ad9fa),(285,439,22,.93,0xffad13),
                  (57,248,28,.95,0x62e6ff),(670,481,34,.88,0x29cbfe),
                  (628,532,22,1.03,0xff674d),(647,544,35,.67,0xfaae36)]:
    borboleta(x,y,z,s,c)

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000
cab=struct.pack('<4s4I',b'DWC2',W,H,len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tropical4.mesh').write_bytes(cab+f+s)
print(f'TROP04 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')

