"""Passagem do mangue à Floresta Amida. TROP05, área 16, 640 × 768.
Gerar no diretório do projeto com python -B pc/tropical5.py.

A borda do platô acompanha os acessos 110 e 111 da grade americana.
As raízes, samambaias e água usam a mesma construção do mangue TROP04.
"""
from math import sin, cos, tau, hypot, pi
from pathlib import Path
from random import Random
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / 'src' / 'maps'))
import scene
from scene import ring, box, beam, ball, cylinder, shadow, tri, quad, tint
from gramado import grass, flowers
from arvores import _tuft as copa

W, H = 640, 768
rng = Random(160581)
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
for y in range(-50,795,6):
    nova=[(x+u(-3.5,3.5),y+u(-1.4,1.4),agua) for x in range(-17,680,13)]
    if ant:
        for a,b,c,d in zip(ant,ant[1:],nova[1:],nova):
            for face in ((a,b,c),(c,d,a)):
                x0,y0,z0=(sum(v)/3 for v in zip(*face))
                k=.45*facho(x0,y0)+.22*sin(.024*x0+.042*y0)+.16*sin(.145*y0+.01*x0)
                k+=.17*cos(x0*.055+y0*.017)+.13*sin(.38*y0-.017*x0)
                tri(*face,mix(0x092d45,0x259e99,k+.24))
    ant=nova
for _ in range(1204):
    x,y=u(-2,647),u(-31,746)
    r=u(1.2,9.2)
    losango(x,y,agua+.08,r,u(.22,.85),pick([0x32a599,0x146a78,0x134757,0x45c4be,0x7ae3c3]))
    if rng.random()<.094:
        for a,b in ((.44,2.36),(2.9,.38)):
            losango(x,y,agua+.16,a,b,0xdbfff0)



# Perfis (y, oeste, leste), em pixels do fundo. O entalhe a noroeste
# acomoda o suporte da placa. A entrada sul se abre para o lado oeste.
platô=[
    (-28,250,441),(21,234,444),(37,212,454),(68,164,462),
    (84,153,460),(101,133,441),(115,116,418),(129,109,411),
    (146,109,415),(165,102,426),(182,95,431),(193,86,442),
    (209,94,436),(224,114,441),(239,150,451),(250,175,488),
    (265,181,508),(277,179,536),(295,166,545),(315,148,546),
    (345,139,537),(365,142,510),(390,171,465),(417,177,464),
    (447,168,483),(471,125,478),(498,100,457),(522,72,455),
    (531,25,454),(544,-22,453),(576,-21,433),(599,-27,392),
    (623,-29,363),(642,-22,347),(673,-14,307),(693,-19,276),
    (707,-12,261),(721,-7,245),(731,-9,219),(737,-8,202),
]


def corte(ilha,y):
    for a,b in zip(ilha,ilha[1:]):
        if y<=b[0]:
            return entre(a[1:],b[1:],max(0,(y-a[0])/(b[0]-a[0])))
    return ilha[-1][1:]


def enseada(x):
    # Reentrância entre o barril e o feixe de raízes do sul.
    return max(0.,62-abs(x-94)*.58)


def margem(ilha,x,y):
    l,r=corte(ilha,y)
    return min(x-l,r-x,1.5*(y-ilha[0][0]),1.5*(ilha[-1][0]-enseada(x)-y))


def cor_piso(x,y,d):
    # Aberturas na copa aquecem a terra no caminho entre as duas saídas.
    eixo = 319+42*sin(.013*y-2)-max(0,y-430)*1.18
    sol = facho(x,y) + .1*cos(.029*x+.012*y)
    luz = sol + .23 - abs(x-eixo)/485
    terra = mix(0x75452e,0xe5b060,luz)
    mato = mix(0x145749,0xa5c94b,sol)
    k = .38 + .22*cos(.035*x-.052*y) + .20*sin(.071*y+.057*x) + .10*cos(.14*x-.05*y)
    return mix(terra,mato,max(.085, (43-d)/52, (k-.52)*1.7))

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
            py=y-enseada(x)*max(0.,(y-584)/(y1-584))
            linha.append((x,py+(u(-1,1) if y not in (y0,y1) else 0),u(-.17,-.02)))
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
    for _ in range(int((y1-y0)*n*.107)):
        y=u(y0+2,y1-2)
        a,b=corte(pontos,y)
        x=u(a+3,b-3)
        if y>y1-enseada(x)-1: continue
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



def curva(a,b,c,d,t):
    return tuple(p*(1-t)**3+3*q*t*(1-t)**2+3*r*t*t*(1-t)+s*t**3 for p,q,r,s in zip(a,b,c,d))


def cipó(a,b,c,d,r,cor,n=8,afinar=.12):
    ant=a
    for i in range(1,n+1):
        p=curva(a,b,c,d,i/n)
        raio=r*(1-(1-afinar)*((i-1)/n))
        beam(ant,p,raio,tint(cor,1.04-.26*i/n),6,raio-r*(1-afinar)/n)
        ant=p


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
            for m in range(4):
                folha(rx,ry+s*.39,rz+s*.27,m*2.39,5.1,9,u(8,18),pick([0x53983a,0x428737,0x9fc034,0x59a734]))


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



def converter(col, lin):
    # Projeção de TROP05.MAP obtida do disco na altura do piso.
    d = 11706.787781886593 - 67.49472112214015*lin
    return 320+(col-50)*119400/d, (62183.22976332495*lin-1586581.4785389528)/d


def placa():
    # A célula (39,49) tem valor 81, exatamente no encontro dos dois
    # braços da zona de leitura. O poste inclina-se para trás e para oeste.
    x,y = converter(39,49)
    shadow(x,y,.18,12,5.8,.43)
    beam((x,y,-1),(x-14,y-18,85),5.1,0x75412b,8,4.22)
    for i in (2,15,59,80):
        def poste(h):
            return x-14*h/85,y-18*h/85,h
        beam(poste(i),poste(i+3),5.27-i*.008,0x334757,10)
    cx,cy,cz=x-12,y-5,58
    a=-.285
    def p(dx,dh,d=3.9):
        return cx+dx*cos(a)-d*sin(a)/.6, cy+dx*sin(a)*.6+d*cos(a), cz+dh
    def tab(dx,dh,d,l,r,h,cor):
        box(*p(dx,dh,d),l,r,h,cor,a)
    # Quatro tábuas de tamanhos diferentes presas a duas travessas.
    for t in (-20,20):
        tab(t,0,-2.3,5,3.4,50,0x6a402c)
    tab(0,0,.1,58,3,46,0x482e2b)
    for i,cor in enumerate((0xa56636,0xb17a43,0xb77c44,0xc79158)):
        h=11.65*i-17.48
        larg=u(60,65)
        tab(0,h,2,larg,3,11.05,cor)
        tab(0,h+4.82,3.48,larg-.64,.39,1.04,tint(cor,1.31))
        for _ in range(11):
            x0=u(-30,21); x1=min(30,x0+u(3,17)); z0=h+u(-4.1,4.2)
            tri(p(x0,z0,3.64),p(x1,z0+u(-.6,.6),3.64),
                p(x0+.24*(x1-x0),z0+u(.17,.66),3.64),tint(cor,pick([.76,1.22])))
        for lado in (-1,1):
            z0=h+u(-4.2,4.2)
            tri(p(lado*larg*.5,z0),p(lado*(larg*.5-u(2,9)),z0+.6),
                p(lado*larg*.5,z0+1.35),0x5d3529)
            ball(*p(lado*26,h,3.6),1.23,.94,1.33,0x382d2d,7,4)
            ball(*p(lado*26,h+.23,4.09),.94,.7,1.,0xceba82,7,3)
    tab(0,24.5,.85,66,7.6,3.1,0x484441)
    tab(0,26.4,.85,67,7.7,1.21,0xbcb085)
    # Losango esmaltado e seta apontando a entrada norte. O aviso
    # escrito muda durante a campanha e aparece na caixa de diálogo.
    def emblema(l,h,d,cor):
        quad(p(-l,0,d),p(0,h,d),p(l,0,d),p(0,-h,d),cor)
    emblema(19,22,4.1,0x432e29)
    emblema(17.6,20.6,4.38,0xfdd058)
    emblema(15.4,18.2,4.62,0x146053)
    for y0 in (-8,1):
        for lado in (-1,1):
            quad(p(0,y0+5,4.98),p(lado*6,y0-1,4.98),
                 p(lado*6,y0+4,4.98),p(0,y0+11,4.98),0xffefb9)
    for j in (-1,1):
        for h in (-8,8):
            tab(20*j,h,4.,1.8,1.2,5,0x70432c)
    # Musgo agarrado ao rebordo e uma trepadeira curta.
    for j in range(18):
        s=u(-31,-16)
        ball(*p(s,27,u(-1,4)),u(.9,2.5),u(1,2),u(.7,2),pick([0x8aa736,0x58832e]),5,3)
    for i in range(7):
        v=p(-28+sin(i),26-4*i,5)
        if i: beam(q,v,.43,0x567a25,4)
        folha(*v,.5+3.1*(i%2),1.95,-3.7,3.6,0x6ba735)
        q=v


def lata():
    # Barril oxidado junto à saída oeste. A tampa é prensada em três
    # níveis com aros de aço, tampão rosqueado e faixas de ferrugem.
    x,y=21,677
    shadow(x,y,.21,32,15,.58)
    cylinder(x,y,.15,20.6,43,0x64504a,24)
    for i in range(42):
        a,b=u(0,tau),u(.02,.18)
        def pt(t,z):
            return x+20.73*cos(t),y+12.46*sin(t),z
        lo=u(1.1,35); hi=min(lo+u(1,26),42.2)
        quad(pt(a,lo),pt(a+b,lo),pt(a+b*.75,hi),pt(a+.02,hi),pick([0x91563c,0x7d5540,0x894129,0x445152]))
    for z in (1.8,15.7,28.6,42.5):
        ring(x,y,z,20.57,1.4,0x344048,24)
        ring(x,y,z+.72,20.81,.82,0xb9ab8a,24)
    cylinder(x,y,43.1,19.1,.5,0xa08e7c,24)
    cylinder(x,y,43.64,18.5,.5,0xb9b4a5,24)
    for off in (-12,-6,0,6,12):
        dy=(17**2-off**2)**.5
        beam((x-dy,y+off*.6,44.28),(x+dy,y+off*.6,44.28),.32,0xd4cbae,4)
    ring(x-8,y+3,44.6,4.6,.94,0x4c4d4a)
    cylinder(x-8,y+3,44.6,3.95,1.95,0xecbd69,6)
    cylinder(x-8,y+3,46.6,2.84,.5,0x875539,6)
    box(x-8,y+3,47.1,4,.64,.14,0x543327,.3)


def raiz(pontos,largura):
    # Veios de raiz que afloram rente ao caminho e se perdem no chão.
    a,b,c,d=pontos
    for lado in range(3):
        raio=largura*(1-lado*.3)
        ant=None
        for i in range(21):
            f=i*.05
            x,y=curva(a,b,c,d,f)
            r=raio*sin(pi*f)**.66
            pts=[(x+r*t*.26,y+lado*largura*.67+t*r,.07+r*(1-t*t)*.44)
                 for t in (-1,-.67,-.24,.32,.73,1)]
            if ant:
                for k,c0 in enumerate((0x87502c,0xc3873f,0x9b6234,0x633928,0x70422b)):
                    quad(ant[k],ant[k+1],pts[k+1],pts[k],tint(c0,1.02-.08*lado))
            ant=pts


ilha(platô)
# Raízes de sustentação entrelaçadas em ambas as margens.
for lado in (0,1):
    for i in range(83):
        y=u(21,713)
        x=corte(platô,y)[lado]
        estaca(x,y,(2*lado-1)*u(17,69),u(-46,65),u(2.5,7.8))
for x,y in [(67,679),(102,666),(152,703),(221,721),(263,708),(280,695)]:
    for j in range(5):
        estaca(x+u(-19,19),y,u(-36,42),u(27,69),u(4,8))

for p,r in [
    (((99,206),(144,197),(153,238),(234,218)),4.1),
    (((133,240),(157,235),(162,215),(208,223)),2.8),
    (((320,278),(387,317),(391,276),(446,314)),3.9),
    (((426,275),(479,256),(466,309),(530,290)),3.5),
    (((463,415),(402,414),(389,480),(316,434)),5.1),
    (((388,456),(369,454),(287,452),(271,406)),2.8),
    (((103,499),(161,508),(203,455),(240,488)),3.2),
    (((224,586),(308,560),(271,606),(336,576)),2.9),
    (((71,603),(162,597),(156,688),(256,649)),3.8),
    (((99,638),(189,687),(172,655),(209,627)),2.4),
]:
    raiz(p,r)

for param in [
    (81,131,-29,133,19,-29,80),(147,98,-32,171,16,6,73),
    (36,369,-34,115,20,-29,52),(493,143,-34,147,29,13,54),
    (548,203,-32,239,13,0,64),(608,197,-34,88,17,0,0),
    (602,388,-36,191,21,8,70),(628,318,-31,148,15,0,0),
    (597,542,-31,153,23,11,86),(524,686,-34,102,16,-21,87),
    (595,739,-37,155,21,-5,83),(433,732,-34,168,21,30,77),
    (328,835,-32,119,11,0,67),
]:
    arvore(*param)
# Ponta visível de um tronco quebrado junto à margem leste.
for rr,c0 in [(13.4,0x966238),(11.1,0xe1aa58),(8.3,0xbd8849),(7.1,0xe7b15f),(4,0xc78841)]:
    cylinder(608,197,53+(14-rr)*.15,rr,.5,c0,12)

for x,y in [(32,148),(71,286),(116,357),(25,459),(349,713),(412,674),(558,135),
            (536,463),(469,548),(615,58),(363,656),(54,747)]:
    for i in range(6):
        a=i*2.38
        vitoria(x+cos(a)*i*6,y+sin(a)*i*4,11.4 if not i else u(4.7,8.7),agua+.3+i*.34,i in (0,4))

for x,y,s,z in [
    (241,72,.61,0),(196,84,.86,0),(136,170,.79,0),
    (112,192,.82,-1),(154,249,.68,-10),(387,140,.82,0),
    (437,202,1.32,-2),(462,226,1.23,-7),(529,303,.8,-2),
    (515,355,.86,-3),(458,478,.93,-1),(491,528,1.28,-14),
    (453,564,1.04,-6),(369,627,.94,-4),(296,700,.68,-2),
    (166,375,1.31,-1),(184,407,1.42,-1),(155,422,1.27,-2),
    (142,456,1.53,0),(87,477,1.32,-11),(47,519,1.51,-4),
    (12,538,1.23,0),(69,661,.74,0),(182,716,.53,0),
]:
    samambaia(x,y,s,z)
    for j in range(3):
        touceira(x+u(-18,18),y+u(-11,13),u(.43,.79)*s,pick([0xf93254,0xf68330,None,None]),z)
for x,y in [(183,89),(114,178),(378,142),(415,178),(474,246),(517,342),
            (456,439),(428,551),(389,605),(159,453),(196,418),(86,517),
            (62,666),(188,693),(282,681),(303,33)]:
    for _ in range(24):
        a,b=x+u(-20,18),y+u(-8,13)
        flowers(a,b,u(.57,1.45),pick([0xffac42,0xffea9e,0xf96543,0x9eeaff]))
for x,y,z,s,c in [(206,115,22,.68,0x2cddfa),(220,119,11,.66,0x6ee8ff),
                  (422,352,23,.82,0xff9840),(160,464,39,.91,0x3fe7df),
                  (364,592,20,1.14,0xffcc44),(373,592,33,.78,0xff993f)]:
    borboleta(x,y,z,s,c)
placa()
lata()

f,s=scene._faces,scene._shadows
assert len(f)//40<=500000 and len(s)//24<=30000,(len(f)//40,len(s)//24)
cab=struct.pack('<4s4I',b'DWC2',W,H,len(f)//40,len(s)//24)
(PC/'recursos'/'mapas'/'tropical5.mesh').write_bytes(cab+f+s)
print(f'TROP05 {W}x{H}, {len(f)//40} faces, {len(s)//24} sombras')
