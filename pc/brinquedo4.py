"""OMOC04 · Sala do relógio. Gerar com python -B pc/brinquedo4.py."""
from fabrica6 import *
from math import ceil

rubi=0xe52a37
bronze=0xb56c18
sol=0xffd02b
azul=0x203ead
cobalto=0x357cef
folha=0x30a852
porcelana=0xf6f4e9
vinho=0x8a2e31
uva=0x7c2398
madeira=0x91411e
fundo=0x080b1a
rng=Random(14781)
u,pick=rng.uniform,rng.choice


def vazio(w,h):
    quad((-8,-99,-98),(w+8,-99,-98),(w+8,h,-98),(-8,h,-98),fundo)


def encaixe(x,y,r,c,z=0,n=12):
    # Pino de injeção com lábio claro e sombra curta no plástico da base.
    ant=[]
    for k,h,cor in [(1.2,.01,.71),(1.06,.104,.63),(1,.18,1.04),(1,.63,1),(.89,.72,1.19)]:
        pts=[(x+r*k*cos(tau*i/n),y+.57*r*k*sin(tau*i/n),z+h*r) for i in range(n)]
        if ant:
            for i in range(n):
                quad(ant[i-1],ant[i],pts[i],pts[i-1],tint(c,cor))
        ant=pts
    for i in range(n):
        tri(pts[i-1],pts[i],(x,y,z+.72*r),tint(c,1.05))
    tri(pts[n//3],pts[n//3+1],(x-.5*r,y+.14*r,z+.77*r),mix(c,0xfffbea,.51))


def ladrilho(p,i,j,cor,a=4,b=3):
    # Alinhamento das emendas em blocos de quatro por três pinos.
    def f(t,z):
        return [(*p(i+k*a,j+l*b),z) for k,l in ((t,t),(1-t,t),(1-t,1-t),(t,1-t))]
    ant=f(0,-13)
    for d,z,c in [(0,-.75,tint(cor,.74)),(.013,0,cor)]:
        nova=f(d,z)
        for v in range(4):
            quad(ant[v-1],ant[v],nova[v],nova[v-1],c)
        ant=nova
    quad(*ant,cor)
    for k in range(a):
        for l in range(b):
            x,y=p(i+k+.5,j+l+.5)
            raio=(p(i+k+1,j+l)[0]-p(i+k,j+l)[0])*.278
            encaixe(x,y,raio,cor)


def painel(a,b,h,ini=0,padrao=False,cor=porcelana,escala=1):
    # Alvenaria modular em fiadas alternadas. Posição do rodapé independente
    # do número de fiadas, para encaixar os dois lados dos vãos.
    dx,dy=b[0]-a[0],b[1]-a[1]
    tam=hypot(dx,dy/.6)
    def p(x,y,z):
        return (a[0]+(x*dx-z*dy/.6)/tam,a[1]+(x*dy+z*dx*.6)/tam,y)
    placa(p,0,ini,tam,h-ini,tinta,-.5)
    for j in range(ini,ceil(h),14):
        c=azul if j==0 else sol if j==14 else cobalto if padrao and j%28==14 else cor
        w=50*escala
        pos=-w*.5 if j%28 else 0
        while pos<tam:
            lo,hi=max(pos,0),min(tam,pos+w)
            if hi-lo>1:
                casco(p,lo+.17,j,hi-lo-.34,13.85,-2,2,tint(c,.89))
                metal(p,lo+.17,j,hi-lo-.34,13.8,0,tint(c,u(.96,1.025)),min(1.16,(hi-lo)*.21))
            pos+=w


def escada(a,b,passos,prof=7,sobe=True):
    # Abertura entre dois pilares. Os degraus recuam para trás do marco.
    def ponto(i,j,z):
        x,y=meio(a,b,i)
        return x+j*1.1,y-prof*j,z
    h=9.7
    for j in range(passos):
        c=tint(azul,max(.35,.95-.057*j))
        z=h*(1+j) if sobe else -.18
        if sobe:
            quad(ponto(0,j,z-h),ponto(1,j,z-h),ponto(1,j,z),ponto(0,j,z),tint(c,.63))
        quad(ponto(0,j,z),ponto(1,j,z),ponto(1,j+1,z),ponto(0,j+1,z),c)
        for k in range(8):
            x,y,_=ponto((k+.5)/8,j+.51,z)
            encaixe(x,y,2.7,c,z,9)
    for k in [0,1]:
        a1=ponto(k,0,0)
        a2=ponto(k,passos,0)
        painel(a1,a2,146,cor=0x91a7c4)


def piso():
    def p(i,j):
        # As linhas convergem para o mesmo ponto que o tapete da imagem.
        q=j/30
        x=222+q*76+(i-18)*(10.25+7.7*q)
        y=126+q*(145+93*q)-(x-222)*(.044+.018*q)
        return x,y
    for j in range(0,27,3):
        for i in range(-2,38,4):
            if j==24 and not 0<=i<=32:continue
            c=folha
            if 1<i<32 and 2<j<24:
                c=sol if 6<=i<=26 and ((i+2)//4+j//3)%2 else rubi
            ladrilho(p,i,j,c)
    # Continuação das peças verdes junto à borda do gatilho 110.
    for i in (10,14,18,22):
        ladrilho(p,i,27,folha,4,3)


def relogio():
    # Caixa de relógio de pêndulo com placa de vidro e mostrador esmaltado.
    x,y=337,135
    def p(a,h,d):
        return x+a+.02*h,y-.05*a+.6*d,h
    shadow(x,y,.3,32,8,.59)
    casco(p,-19,0,38,144,-23,22,uva)
    metal(p,-19,4,38,140,-1,uva,2.4)
    for j,w,h in [(0,52,8),(8,46,5),(137,44,4),(141,49,7)]:
        casco(p,-w/2,j,w,h,-25,31,tint(uva,.68))
        metal(p,-w/2,j,w,h,6,0xad49bf,1.31)
    for k in (-14,14):ponto(p(k,152,-3),5,ouro)
    for a,c,h,d in [(12,ouro,70,1),(10,0x270f3a,66,2),(9,0x3c1b59,63,2.52)]:
        placa(p,-a,91-h*.5,a*2,h,c,d)
    beam(p(3,122,3),p(-3,78,3),.99,mel)
    for r,d,c in [(6,4,bronze),(4,5,ouro)]:
        beam(p(-3,76,d),p(-3,76,d+1),r,c,20)
    placa(p,-8,62,.73,55,0x9265ba,5.3)
    for d,r,c in [(2,17,vinho),(4,15.5,ouro),(6,13.6,porcelana)]:
        beam(p(0,33,d),p(0,33,d+3),r,c,32)
    for k in range(12):
        a=tau*k/12
        beam(p(11*cos(a),33+11*sin(a),9.2),p(12.7*cos(a),33+12.7*sin(a),9.2),.72,tinta,6)
    for i,j in [(0,11),(-5.5,4.4)]:
        beam(p(0,33,10),p(i,33+j,10),1.19,tinta,6,.52)
    ponto(p(0,33,10),1.65,bronze)


def cadeira(x,y,a):
    p=lambda i,j,h:(x+i*cos(a)-j*sin(a),y+.6*(i*sin(a)+j*cos(a)),h)
    for k in [-13,13]:
        for j in [-12,12]:
            beam(p(k,j,0),p(k,j,22),1.8,madeira)
    box(x,y,22,31,19,4,madeira,a)
    for k in range(-2,3):beam(p(6*k,-14,22),p(k*6,-14,50),1.43,cobre)
    beam(p(-13,-14,50),p(13,-14,50),3.6,madeira,9)
    shadow(x,y,.31,21,12,.51)


def sala():
    vazio(512,384)
    piso()
    painel((46,143),(179,134),181)
    painel((284,129),(402,120),181)
    painel((179,134),(284,129),183,140)
    painel((-16,290),(46,143),371)
    painel((402,120),(535,255),323)
    quad((178,117,-1),(285,112,-1),(285,130,-1),(178,136,-1),azul)
    escada((179,122),(284,117),9)
    relogio()
    # Mesa baixa e par de cadeiras, livres do acesso atrás do sofá.
    cadeira(66,194,-1.53)
    cadeira(110,173,-.14)
    shadow(108,204,.58,42,15,.48)
    for z,r,c,h,r2 in [(0,21,ferro,3,21),(3,20,zinco,3,8),(6,7,ferro,33,5),
                       (39,11,zinco,3,36),(42,36,grafite,4,36),(46,36,porcelana,2,33)]:
        cylinder(108,204,z,r,h,c,28,r2)
    # Poltrona de madeira com almofadas amarelas e costura contrastante.
    def q(i,j,k):
        return 426+.57*i-.78*j,164+.49*i+.36*j,k
    shadow(426,172,.07,39,22,.41)
    def move(i,j,z,w,d,h,c):
        p=lambda a,b,e:q(i+a,j+e,z+b)
        casco(p,0,0,w,h,0,d,c)
        metal(p,0,0,w,h,d,tint(c,1.1),1.9)
    move(-45,-24,1,90,52,14,madeira)
    for k in (-40,0):
        move(k,-23,12,39.1,11,42,sol)
        move(k,-12,15,39.1,38,11,sol)
        beam(q(k+1,-11,53),q(k+39,-11,53),1.55,ouro)
        beam(q(k+1,25,25),q(k+39,25,25),1.47,ouro)
    beam(q(0,-11,27),q(0,-11,52),.73,bronze)
    beam(q(0,-11,26),q(0,25,26),.73,bronze)
    for i in (-45,40):
        move(i,-25,13,6,54,17,madeira)
        cabo([q(i+3,-24,42),q(i+3,-11,40),q(i+3,17,35),q(i+3,27,32)],3.6,cobre)
    x,y=466,213
    cylinder(x,y,1,13,21,madeira,8,15)
    cylinder(x,y,22,18,4,cobre,8)
    cylinder(x,y,26,14,1,tinta,9)
    for i in range(13):
        a=tau*i/13
        k=u(9,21)
        p=lambda d,t,h:(x+d*k*cos(a)-t*sin(a),y+.69*(d*k*sin(a)+t*cos(a)),26+h)
        for j in (-1,1):
            quad(p(0,0,0),p(.44,5*j,13),p(1,0,10),p(.42,0,18),0x65bb37 if j==1 else 0x258452)
    salvar("brinquedo4",512,384)


if __name__=="__main__":
    sala()
