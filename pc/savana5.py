"""Savana das máquinas de venda GIAS05 (74), python -B pc/savana5.py."""
from math import sin, cos, hypot, pi, tau
from random import Random
import struct
from loja2 import (scene, salvar, mix, tubo, porca, escuro, ferro, aco, estanho,
                   ouro, bronze, mel, aceso, menta)
from scene import box, quad, tri, beam, ball, shadow, tint, cylinder, ring
from arvores import _tuft, bush
from gramado import grass, flowers

W,H=768,640
rng=Random(740581)
u,pick=rng.uniform,rng.choice
cascalho=[0x9b6539,0xc48c49,0xac7644,0xb8804b]


def pedra(x,y,z,rx,ry,h,c):
    n=rng.randint(8,11)
    perfil=[]
    for k in range(n):
        a=tau*(k+u(-.27,.27))/n
        perfil.append((rx*cos(a)*u(.81,1.15),ry*sin(a)*u(.84,1.12)))
    dx=u(-.29,.29)*rx
    dy=u(-.23,.23)*ry
    ant=[]
    for t,w,l in [(-.16,.89,.58),(.24,1,.76),(.76,.84,1),(.94,.65,1.08)]:
        nova=[(x+a*w*u(.93,1.06)+dx*t,y+b*w+dy*t,z+h*(t+u(-.11,.11))) for a,b in perfil]
        if ant:
            for j in range(n):
                p,q,r,s=ant[j-1],ant[j],nova[j],nova[j-1]
                tri(p,q,r,tint(c,l*u(.8,1.13)))
                tri(p,r,s,tint(c,l*u(.91,1.1)))
        ant=nova
    for j in range(n):tri(ant[j-1],ant[j],(x+dx,y+dy,z+h),tint(c,u(1.07,1.28)))


def acacia(x,y,t,dx=0,altura=108):
    # Copa baixa, aberta como guarda-sol, e bases de bronze como no disco.
    z=altura*t
    a=(x,y,0)
    b=(x+dx*.07,y,z*.25)
    d=(x+dx*.58-3*t,y+1,z*.7)
    f=(x+dx,y,z*.88)
    for p,q,r,r2 in [(a,b,6,3.9),(b,d,4.2,3.2),(d,f,3.5,2.3)]:
        beam(p,q,t*r,0x5e3b28,8,t*r2)
    shadow(x,y,.28,21*t,11*t,.51)
    shadow(x+dx*.42+9*t,y-11*t,.22,61*t,24*t,.26)
    cylinder(x,y,.11,9*t,3.81*t,ferro,14)
    ring(x,y,3.82*t,8.7*t,.78*t,ouro,14)
    for j in range(5):
        a=tau*(j+.41)/5
        p=(x+dx+cos(a)*26*t,y+sin(a)*14*t,z*.93)
        beam(d,p,2.4*t,0x583827,7,.93*t)
    for camada,(n,raio,al,cor) in enumerate([(9,29,.92,0x5d943a),(8,31,1.02,0x8ebb3b),
                                              (7,21,1.13,0xb2c737),(4,9,1.21,0xc0d249)]):
        for i in range(n):
            a=tau*i/n+camada*.94
            px=x+dx+raio*t*cos(a)
            py=y+raio*t*sin(a)*.52
            pz=z*al+u(-4,4)*t
            r=t*u(20,28)
            _tuft(px,py,pz,r,r*.6,r*.45,tint(cor,u(.86,1.07)),1.16*t,True)
    for j in range(180):
        a=u(0,tau)
        r=u(10,50)*t
        px=x+dx+r*cos(a)
        py=y+r*.49*sin(a)
        pz=z*1.19-r*.25+u(-4,5)*t
        tri((px-1.6*t,py,pz),(px,py+1.21*t,pz-1.76*t),(px+2.8*t,py,pz+.88*t),pick([0xd8df5a,0xb2d344,0xd9de58]))


def relva(w,h,trilha,dentro):
    # O caminho tem terra batida no centro e uma faixa de capim dourado.
    def cor(x,y):
        k=.51+.17*sin(x*.047-y*.029)+.12*sin(y*.066)+.11*cos(x*.091+y*.058)
        c=mix(0x669940,0xaaba47,k)
        d=trilha(x,y)
        c=mix(c,0xcac453,min(1,(d-.12)*1.66))
        return mix(c,mix(0xd2914b,0xf0c875,k),d)
    ant=[]
    for y in range(-12,h+17,6):
        linha=[(x+u(-3.14,3.14),y+u(-2.12,2.12),u(-.28,.04)) for x in range(-17,w+22,9)]
        for a,b,c,d in zip(ant,ant[1:],linha[1:],linha):
            px=(a[0]+c[0])*.5
            py=(a[1]+c[1])*.5
            if not dentro(px,py):continue
            base=tint(cor(px,py),u(.973,1.02))
            tri(a,b,c,base)
            tri(a,c,d,tint(base,u(.98,1.03)))
        ant=linha
    for _ in range(w*h//22):
        x=u(-1,w+1)
        y=u(-1,h+1)
        if not dentro(x,y):continue
        k=trilha(x,y)
        if rng.random()<.53-.45*k:
            grass(x,y,u(.53,.92),u(.84,1.06),.03)
        else:
            s=u(.37,2.92)
            tri((x-1.5*s,y,.08),(x+s,y+.35*s,.08),(x-.27*s,y-.33*s,.08),tint(cor(x,y),u(.79,1.18)))
    for _ in range(w*h//4100):
        x,y=u(0,w),u(0,h)
        if not dentro(x,y) or trilha(x,y)>.45:continue
        c=pick([0xfff4ce,0xffc444,0xf6e797,0xf39b39])
        for _ in range(rng.randint(4,13)):
            px,py=x+u(-12,12),y+u(-6,6)
            if dentro(px,py):flowers(px,py,u(.44,.75),c)
    for _ in range(w*h//2270):
        x,y=u(0,w),u(0,h)
        if not dentro(x,y):continue
        r=u(.76,3.3)
        pedra(x,y,.02,r*1.61,r,r*.62,pick(cascalho))
        shadow(x+r*.54,y,.21,r*1.98,r,.35)


def trilha(x,y):
    d=min(abs(y-357+.31*x-24*cos(.021*x)),abs(x-542+.22*y-23*cos(.015*y)))
    dl=hypot((x-161)*.79,(y-199)*1.12)
    k=max(1-d/91,1-dl/119,1-abs(y-556+.48*x)/127)
    return min(1,max(0,k*.81+.16*sin(x*.019-y*.024)+.061*sin(x*.13+y*.17)))


def medidor(x,y,z,r):
    cylinder(x,y,z,r,r*.32,ferro,24)
    cylinder(x,y,z+r*.32,r*.84,.54,0xe3bb6c,24)
    ring(x,y,z+r*.34,r*.95,r*.087,escuro)
    for i in range(13):
        a=pi*(1.04+i/13)
        def p(d):return (x+r*d*cos(a),y+r*d*.6*sin(a),z+r*.35+.67)
        beam(p(.63),p(.8),r*.021,0xaa4329 if i>8 else ferro,5)
    beam((x,y,z+r*.36+1),(x-r*.45,y-r*.25,z+r*.36+1),r*.046,0xaa2920)
    cylinder(x,y,z+r*.34+.73,r*.119,2,ferro,12)


def automato(x,y,azul):
    # A máquina azul é voltada para a direita. Rotacionar o conjunto
    # preserva a posição relativa das latas, seletores e portinhola.
    offset=len(scene._faces)
    c=0x236cb6 if azul else 0xbf382b
    c2=0x69b5d0 if azul else 0xed6534
    box(0,0,41,39,19,76,c)
    box(0,0,2,42,20,4,ferro)
    box(0,0,79,40,19.5,3,0xf0e3c3 if azul else c2)
    box(0,9.9,47,36,1,51,escuro)
    box(0,10.6,63,34,.71,11,c2)
    box(0,11.1,63,29,.8,7.2,aceso)
    for i in (-1,0,1):
        box(8*i,11.6,63,4,.62,4,c)
        box(8*i,12.1,63,1.35,.44,2,aceso)
    for j in range(2):
        h=29+15*j
        box(0,10.7,h+5,33,1.3,12,0x37526a)
        for i in range(5):
            t=6.23*(i-2)
            cylinder(t,12,h+2,2.22,6.6,[0xf1893f,menta,0x67b6db,0xea4441,0xffcd5b][(i+j*2)%5],10)
            cylinder(t,12,h+4,2.28,1.5,0xffedc3)
            cylinder(t,12,h+8,2.01,1.1,estanho)
            ball(t,12.61,h-.47,1.36,.6,1.25,0xffb74d)
        box(0,12.3,h+1,34,2,1,estanho)
    box(0,10.46,12,24,2,11,ferro)
    box(0,11.65,12,21,.91,8,escuro)
    box(0,12.13,15,19,.81,1,aco)
    box(12,11,22,8,1.1,6,aco)
    box(12,11.86,22,5,.77,1.48,escuro)
    for i in (-1,1):
        for z in (5,70):porca(i*17,10.3,z,.93)
    a=-.47 if azul else .11
    for i in range(offset,len(scene._faces),40):
        for j in [i,i+12,i+24]:
            X,Y=struct.unpack_from("<ff",scene._faces,j)
            struct.pack_into("<ff",scene._faces,j,x+X*cos(a)-Y/.6*sin(a),y+Y*cos(a)+X*.6*sin(a))
    shadow(x,y,.32,36,18,.74)


def maquinas():
    # Aresta dianteira em y=199 e 185. Interação de todas as vendas pela
    # célula 81 no piso do disco, entre x=100.71 e 214.87.
    for x in range(-18,256,24):
        y=181-.16*x
        pedra(x,y-22,0,u(27,39),22,u(154,212),pick(cascalho))
        shadow(x,y,.17,37,13,.56)
    for x,y,c in [(56,171,ferro),(121,156,aco),(92,163,ferro)]:
        box(x,y,144,24,7,30,c)
        for s in [-1,1]:porca(x+s*9,y+4,152)
    tubo([(56,174,143),(72,177,131),(87,177,76),(104,178,43)],7,aco)
    tubo([(121,159,144),(139,163,121),(140,163,96),(156,164,81),(179,166,68)],7.9,estanho)
    tubo([(92,167,139),(112,176,98),(123,176,38)],4.11,ferro)
    box(59,181,28,31,13,55,ferro,-.36)
    for z in (18,39):
        tubo([(57,187,z),(72,190,z),(89,192,z-12),(117,189,z-8)],4.1,escuro)
        beam((57,187,z),(61,188,z),6,aco,12)
    for i in range(2):
        tubo([(193,175,49+i*9),(207+i*3,175,44),(215,175,19),(222,175,7),(210,177,2),(184,175,6)],2.09,ferro)
    automato(121,180,True)
    automato(182,171,False)


def afloramento():
    # Os dois canos em U e o mostrador reaparecem no grupo rochoso ao sul.
    for i in range(4):
        for x in range(182,401,36):
            y=544+max(0,x-253)*.51+56*i+(24 if x>270 else 0)
            pedra(x,y,0,u(32,51),u(20,39),u(31,48),pick(cascalho))
        pedra(276+i*43,659,0,54,31,48,pick(cascalho))
    for x in range(489,669,27):
        pedra(x,668,1,25,19,37,pick(cascalho))
    for x in [274,288]:
        tubo([(x,589,9),(x,589,48),(x+9,597,61),(x+15,604,54),(x+15,606,3)],3.7,0xc94422)
    box(198,556,52,54,16,5,ferro)
    for x in (185,208):
        cylinder(x,556,54,8,4,escuro)
        cylinder(x,556,58,4.12,12,bronze)
    tubo([(175,555,49),(157,558,41),(143,559,39),(131,557,47)],5,aco)
    medidor(332,631,46,32)
    for x in range(147,358,27):
        bush(x,u(635,663),u(.78,1.38),u(.78,.92))


if __name__=="__main__":
    relva(W,H,trilha,lambda x,y:True)
    maquinas()
    afloramento()
    for x,y,t,dx in [(273,133,1.32,-14),(362,44,.87,-12),(676,59,.89,32),
                     (758,133,1.09,29),(748,379,1.01,26),(234,661,.82,-10)]:
        acacia(x,y,t,dx)
    for y in range(302,656,32):
        bush(766+u(-3,14),y,u(.8,1.6),u(.91,1.13))
    for x in range(151,279,13):
        bush(x,u(722,734),u(1.12,1.42),u(.78,1.02),126)
    for x,y,r in [(9,206,7),(586,377,4),(593,208,3.5),(367,365,2.7),(212,290,2.2)]:
        pedra(x,y,0,r*1.42,r,r*.77,0x9c623b)
    salvar("savana5",W,H)

