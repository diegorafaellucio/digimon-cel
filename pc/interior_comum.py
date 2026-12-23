"""Peças reutilizadas nas quatro salas da Vila dos Arquivos.
A câmera é fixa. A função v ancora uma peça na imagem, sem mudar a altura.
"""
from math import sin,cos,pi,tau,hypot,atan2
from random import Random
from loja2 import scene,salvar,mix,porca
from recuperacao import roda,placa,tabua,bilinear,tubo
from scene import box,beam,cylinder,ring,ball,tri,quad,tint,shadow

rng=Random(0)
u,pick=rng.uniform,rng.choice
preto=0x0e1120
noite=0x1b2536
azul=0x1c5475
ferro=0x374758
aco=0x608092
prata=0xb1c9c9
gelo=0xe7f1dc
ceano=0x4edbcf
menta=0x239589
branco=0xfff4d3
creme=0xf4d49b
luz=0xffdf79
ouro=0xe59b36
cobre=0xa95428
laca=0xdb3931
vinho=0x761e2c
cafe=0x412531
terra=0x73402d
pinho=0xab6132
mel=0xda9150

def inicio(seed,w,h):
    scene._faces.clear()
    scene._shadows.clear()
    rng.seed(seed)
    box(w/2,h/2,-12,w+8,h+8,10,0x0c0c15)

def v(x,y,z):
    return x,y+.8*z,z

def f(x,y,z):
    return x,y,z

def parede(a,b,h,c):
    def p(x,z,d=0):
        return a[0]+x*(b[0]-a[0]),a[1]+x*(b[1]-a[1])+d,z
    placa(p,0,0,1,h,0,c)
    return p

def fachada(x,y,w,h,z,subida=0):
    def p(i,j,d=0):
        return v(x+i*w,y+j*h+subida*i,z-j*h*1.25+d)
    return p

def quadro(p,t,cores):
    for k,cor in enumerate(cores):
        a=t*k
        placa(p,a,a,1-a*2,1-a*2,.24*k,cor)

def percurso(p,pts,r,c,z=0,n=6):
    a=[p(x,y,z)for x,y in pts]
    for j in range(1,len(a)):
        beam(a[j-1],a[j],r,c,n)

def chanfro(x,y,z,w,d,h,r,c,n=3):
    def plano(k,t):
        ww=w*.5-r
        b=d*.5-r*.6
        return [(x+a*ww+(r-k)*cos((i+j/n)*pi/2),
                 y+q*b+.6*(r-k)*sin((i+j/n)*pi/2),z+t)
            for i,(a,q) in enumerate([(1,1),(-1,1),(-1,-1),(1,-1)])for j in range(n+1)]
    pts=plano(0,0)
    for k,t,cor in [(0,h-min(h*.31,r*.71),c),(.48*r,h,tint(c,1.15))]:
        novo=plano(k,t)
        for j in range(len(pts)):quad(pts[j-1],pts[j],novo[j],novo[j-1],cor)
        pts=novo
    for a,b in zip(pts,pts[1:]+pts[:1]):tri((x,y,z+h),a,b,c)

def madeira(p,cor,n=28):
    placa(p,0,0,1,1,0,cor)
    placa(p,0,.008,1,.034,.045,tint(cor,1.22))
    placa(p,0,.942,1,.058,.053,tint(cor,.76))
    for _ in range(n):
        x,y=u(.01,.77),u(.06,.91)
        tri(p(x,y,.082),p(x+u(.04,.2),y+u(-.02,.025),.082),p(x+.03,y+.03,.082),
            tint(cor,u(.78,1.16)))
    for x in (.024,.976):
        for y in (.21,.79):roda(p,x,y,.004,.036,.12,terra,7)

def vaso(x,y,z,r):
    cylinder(x,y,z,.72*r,r,terra,18,top=r)
    cylinder(x,y,z+.76*r,1.04*r,.32*r,mel,18)
    ring(x,y,z+r,r,.08*r,ouro)
    cylinder(x,y,z+1.08*r,.94*r,.1,cafe,18)
    for k in range(18):
        a=k*tau/18
        beam((x+r*.75*cos(a),y+.45*r*sin(a),z),(x+r*.97*cos(a),y+.582*r*sin(a),z+.73*r),.37,mel,4)

def folhagem(x,y,z,r):
    for j in range(15):
        a=j*2.4
        d=r*u(.58,1.15)
        h=r*u(.07,.72)
        c=pick([0x35804d,0x639733,0x8bb83c,0x3dad63,0x8fc941])
        def p(t,k):
            w=k*d*.112*sin(pi*t)
            return (x+d*t*cos(a)+w*sin(a),y+.6*(d*t*sin(a)-w*cos(a)),z+h*t-d*.63*t*t+.25*d*sin(pi*t)-abs(w)*.48)
        for k in (-1,1):
            for i in range(5):
                a1,b1=i/5,(i+1)/5
                quad(p(a1,0),p(a1,k),p(b1,k),p(b1,0),tint(c,1.18 if k==-1 else .89))

# Letreiros construídos com segmentos retangulares no plano da respectiva placa.
letras={'A':[14,17,17,31,17,17,17],'B':[30,17,17,30,17,17,30],
        'C':[15,16,16,16,16,16,15],'D':[30,17,17,17,17,17,30],
        'E':[31,16,16,30,16,16,31],'F':[31,16,16,30,16,16,16],
        'G':[15,16,16,23,17,17,15],'I':[31,4,4,4,4,4,31],
        'L':[16,16,16,16,16,16,31],'M':[17,27,21,17,17,17,17],
        'N':[17,25,25,21,19,19,17],'O':[14,17,17,17,17,17,14],
        'P':[30,17,17,30,16,16,16],'R':[30,17,17,30,20,18,17],
        'S':[15,16,16,14,1,1,30],'T':[31,4,4,4,4,4,4],
        'U':[17,17,17,17,17,17,14],'W':[17,17,17,17,21,21,10],
        'V':[17,17,17,17,17,10,4],' ':[0]*7}

def texto(p,s,x,y,w,h,z,c):
    a,b=w/(len(s)*6-1),h/7
    for k,ch in enumerate(s):
        for j,row in enumerate(letras[ch]):
            q=0
            while q<5:
                if not row&(16>>q):
                    q+=1
                    continue
                t=q+1
                while t<5 and row&(16>>t):t+=1
                placa(p,x+a*(k*6+q),y+b*j,(t-q+.04)*a,b*1.04,z,c)
                q=t
