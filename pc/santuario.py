"""Peças de gelo esculpido para ICSA01–08. Cada sala tem seu próprio gerador.

O plano de jogo é z=0 na projeção original. As paredes sob as plataformas
prolongam-se em z negativo. Os circuitos são trilhas de geometria, e o
reflexo é uma segunda projeção simplificada no plano do espelho.
"""
import struct
from contextlib import contextmanager
from math import atan2,ceil,cos,hypot,pi,sin,tau
from random import Random

import shapely as shp
from loja2 import mix,salvar,scene
from scene import tri,quad,box,ball,beam,shadow,cylinder,ring,tint
from canion2 import p,entre

rng=Random(970104)
u,pick=rng.uniform,rng.choice
noite=0x132747
fosso=0x182957
fundo=0x2b4172
placa=0x3f638b
lago=0x74afcb
gelo=0x8ecae3
bruma=0xbde4f3
neve=0xe2fcff
aura=0x7dece9
turquesa=0x35becb
violeta=0x9899d8
lilas=0xe1cffa
prata=0xadc5cf
ouro=0xe8bc6f
mel=0xffedac
ferro=0x364777


def ret(x0,y0,x1,y1):
    return [(x0,y0),(x1,y0),(x1,y1),(x0,y1)]


def faixa(a,b,z,w,c):
    x=b[0]-a[0]; y=b[1]-a[1]; k=w*.5/max(.0001,hypot(x,y))
    def v(t,d):return (t[0]+d*y*k,t[1]-d*x*k,z)
    quad(v(a,-1),v(a,1),v(b,1),v(b,-1),c)


def contorno(q,z,w,c):
    for a,b in zip(q,q[1:]+q[:1]):faixa(a,b,z,w,c)


def disco(x,y,z,rx,ry,c,n=36):
    def v(i):return x+rx*cos(i*tau/n),y+ry*sin(i*tau/n),z
    for i in range(n):tri((x,y,z),v(i),v(i+1),c)


def anel(x,y,z,r,w,c,s=.6,n=44):
    def v(i,j):return x+j*cos(i*tau/n),y+s*j*sin(i*tau/n),z
    for i in range(n):quad(v(i,r),v(i+1,r),v(i+1,r-w),v(i,r-w),c)


def brilho(x,y,z,r,c=neve):
    for d in (1,-1):
        tri(p(x+d*r,y,z),p(x,y+r*.18,z),p(x,y-r*.18,z),c)
        tri(p(x,y+1.55*d*r,z),p(x-r*.15,y,z),p(x+r*.15,y,z),c)


def abismo(w,h):
    # Luz da geleira nas profundezas, fragmentos longínquos de cristal.
    for y in range(-8,h+7,8):
        c=mix(0x142346,0x32488c,.52+.4*cos(y*.007))
        quad(*[p(x,t,-730) for x,t in ret(-9,y,w+9,y+9)],c)
    for _ in range(w//7):
        x,y=u(-18,w+26),u(-34,h+340)
        r=u(12,66); t=u(47,287)
        c=pick([0x2b3d76,0x1d3461,0x264076,0x314676])
        a=(x-r,y); b=(x,y+.5*r); d=(x+r,y)
        for v,q,k in [(a,b,1),(b,d,.71)]:
            quad(p(*v,-664),p(*q,-664),p(q[0],q[1]+234,-664),p(v[0],v[1]+234,-664),tint(c,k))
            tri(p(*v,-664),p(*q,-664),p(x+.2*r,y-t,-664),tint(c,k*1.27))
    for _ in range(w*h//1400):
        brilho(u(0,w),u(0,h),-493,u(.3,1.45),pick([0x6782bf,0x4b96b9,0x446cb0]))


def cristal(x,y,z,r,h,dx=0,c=gelo,n=6):
    # Corte hexagonal e inclusões nas arestas da ponta.
    a=u(0,tau)
    def v(i,t,d):
        w=a+tau*i/n
        return x+t*dx+r*d*cos(w),y+.6*r*d*sin(w),z+t*h
    topo=v(0,1,0)
    for i in range(n):
        k=u(.7,1.18)
        l,rr=v(i,-.031,.9),v(i+1,-.031,.9)
        e,f=v(i,.68,1),v(i+1,.68,1)
        tri(l,rr,e,tint(c,k*.78));tri(e,f,rr,tint(c,k))
        tri(e,f,topo,mix(tint(c,k),neve,.31))
        t=u(.11,.45)
        tri(e,entre(e,f,.08),entre(e,l,t),neve)
        tri(e,entre(e,topo,u(.52,1)),entre(e,f,.062),0xf4ffff)
    if r>9:brilho(topo[0],topo[1]-.8*topo[2],topo[2]+.12,2.42)


def geodo(x,y,z,s=1):
    shadow(x,y,z+.39,21*s,10*s,.49)
    for a,b,r,h,d in [(-6,0,6,29,-12),(5,-1,5.9,36,12),(0,0,8,47,-2),
                      (6,5,4,17,11),(-3,4,5,22,-7)]:
        cristal(x+a*s,y+b*s,z,r*s,h*s,d*s,pick([gelo,lago,aura,0xa6c5ff]))


def filao(a,b,z,altura,cor):
    # O ângulo de cada aresta é preservado. Faixas de cor sugerem
    # inclusões e a passagem da luz azul nos blocos de gelo.
    l=hypot(b[0]-a[0],b[1]-a[1])
    n=max(1,ceil(l/11))
    for i in range(n):
        r,s=entre(a,b,i/n),entre(a,b,(i+1)/n)
        def v(t,h):return (*entre(r,s,t),z-h)
        k=u(.9,1.07)
        u1=0
        for d in (1.3,3,6,13,21,31,42,58,71,84,96,114,127,143,161,179,195,221,244,349,470,740):
            v1=min(d,altura)
            c=mix(mix(bruma,cor,min(1,v1/22)),fundo,(v1+u(-9,11))/245)
            if d<4:c=neve
            tri(v(0,u1),v(1,u1),v(1,v1),tint(c,k))
            tri(v(1,v1),v(0,v1),v(0,u1),tint(c,k*u(.91,1.05)))
            if v1==altura:break
            u1=v1
        for _ in range(2):
            h=min(altura,u(5,109))
            k=u(.03,.65)
            tri(v(k,0),v(k+.12,0),v(k+.06,h),mix(cor,bruma,u(.15,.75)))


def circuitos(forma,z,c,esc=1):
    # Feixes de pistas e ilhas de solda. Recorte vetorial nas bordas
    # conserva o vão entre plataformas e os contornos das escadas.
    xmin,ymin,xmax,ymax=forma.bounds
    passo=77*esc
    for i in range(ceil((xmax-xmin)/passo)):
        for j in range(ceil((ymax-ymin)/(.63*passo))):
            x=xmin+passo*(i+.5); y=ymin+passo*.63*(j+.5)
            x+=u(-6,6)*esc; y+=u(-6,6)*esc
            a=pick([-1,1])*esc; b=pick([-1,1])*esc
            vertical=rng.random()<.28
            for g in (1,-1):
                tom=mix(c,pick([aura,neve,lilas]),u(.22,.53))
                padrao=rng.randrange(4)
                for k in range(rng.randint(2,4)):
                    yy=-16+4.4*k
                    xx=-36+u(-3,9)
                    l=32-3.5*k+u(-3,3)
                    q=[(xx,yy),(-11-k*1.38,yy),(3-k*1.38,yy+12),(l,yy+12)]
                    if padrao==1:q=[(xx,yy),(-17,yy),(-9,yy+6),(7+k*2,yy+6),(17+k*2,yy-2),(l,yy-2)]
                    if padrao==2:q=[(xx,yy),(-7+k*3,yy),(2+k*3,yy+7),(2+k*3,yy+14)]
                    if padrao==3:q=[(xx,yy+3),(9-k*5,yy+3),(18-k*5,yy+9),(l,yy+9)]
                    if vertical:q=[(n*1.34,m*.77) for m,n in q]
                    pts=[(x+a*m*g,y+b*n*g) for m,n in q]
                    if not shp.contains_xy(forma,*pts[1]):continue
                    for f,h in zip(pts,pts[1:]):
                        if shp.contains_xy(forma,*f) and shp.contains_xy(forma,*h):
                            faixa(f,h,z,.8*esc,tom)
                    for xx,yy in (pts[0],pts[-1]):
                        if not shp.contains_xy(forma,xx,yy):continue
                        disco(xx,yy,z+.03,1.74*esc,1.18*esc,tom,7)
                        disco(xx,yy,z+.06,.76*esc,.49*esc,c,5)


def laje(q,c=gelo,z=0,h=246,pcb=False,borda=True,passo=14):
    forma=shp.Polygon(q).buffer(0)
    if h:
        for a,b in zip(q,q[1:]+q[:1]):filao(a,b,z,h,mix(c,lago,.34))
    # O piso contínuo cobre pequenas costuras entre os veios da superfície.
    for f in shp.constrained_delaunay_triangles(forma).geoms:
        tri(*[(*a,z-.04) for a in list(f.exterior.coords)[:-1]],c)
    coords=list(forma.exterior.coords)[:-1]
    for a,b in zip(q,q[1:]+q[:1]):
        n=max(1,ceil(hypot(a[0]-b[0],a[1]-b[1])/passo))
        for i in range(1,n):coords.append(entre(a,b,i/n))
    x0,y0,x1,y1=forma.bounds
    y=y0
    shp.prepare(forma)
    while y<y1:
        x=x0
        while x<x1:
            m=x+u(.08,.92)*passo;n=y+u(.06,.69)*passo
            if shp.contains_xy(forma,m,n):coords.append((m,n))
            x+=passo
        y+=passo*.71
    f=shp.get_parts(shp.delaunay_triangles(shp.MultiPoint(coords)))
    f=f[shp.contains(forma,shp.centroid(f))]
    for a,b,d in shp.get_coordinates(f).reshape(-1,4,2)[:,:3]:
        x,y=a
        k=.99+.064*cos(.027*x-.041*y)+.047*sin(.11*y+.04*x)+.04*sin(.06*x+.13*y)
        tri((*a,z),(*b,z),(*d,z),tint(c,k*u(.943,1.05)))
    if pcb:circuitos(forma.buffer(-3.2),z+.16,c,1 if pcb is True else pcb)
    for _ in range(int(forma.area/592)):
        x,y=u(x0,x1),u(y0,y1)
        if not shp.contains_xy(forma,x,y):continue
        l=u(2.9,21)
        if not shp.contains_xy(forma,x+l,y-.25*l):continue
        tri((x,y,z+.25),(x+l,y-.25*l,z+.24),(x+l*.72,y-.25*l+1.4,z+.26),mix(c,neve,u(.12,.49)))
        if u(0,1)<.068:brilho(x,y-.8*z,z+.32,u(.75,2))
    if borda:
        contorno(q,z+.32,4.4,mix(c,bruma,.69))
        contorno(q,z+.38,1.7,neve)
    return forma


@contextmanager
def reflexo(base=0,cor=lago,fade=130):
    # A silhueta dos objetos é espelhada no gelo. A distância dissipa
    # o contraste, e pequenas ondulações quebram a imagem refletida.
    ini=len(scene._faces)
    yield
    dados=bytes(scene._faces[ini:])
    for f in struct.iter_unpack("<9fI",dados):
        t=sum(f[2:9:3])/3-base
        if not (0<t<fade):continue
        def v(x,y,z):
            d=z-base
            b=y+.8*d
            return p(x+.57*sin(b*.34),b-.8*base,base+.125-d*.00045)
        a,b,d=[v(*f[j:j+3]) for j in (0,3,6)]
        tri(a,b,d,mix(f[-1],cor,min(.98,.64+.32*t/fade)))


def coluna(x,y,s=1,h=213,z=0):
    shadow(x,y,z+.55,22*s,10*s,.56)
    for v,w,r,t,c in [(0,4,15,15,ferro),(4,8,14,12,placa),(12,2,13,13,ouro),
                      (14,4,11,9,prata),(18,6,10,8,bruma)]:
        cylinder(x,y,z+s*v,r*s,w*s,c,12,t*s)
    n=12
    for i in range(n):
        a=i*tau/n
        def v(i,d,z1):
            return x+d*s*cos(i*tau/n),y+.6*d*s*sin(i*tau/n),z+z1
        d=8.8
        c=[gelo,bruma,aura,lago,neve,lago][i%6]
        faixas=[23*s,46*s,*range(round(46*s)+10,round(h)-22,14),h-21,h]
        for l,b in zip(faixas,faixas[1:]):
            w=1 if l>=46*s and b<h else .82
            quad(v(i,d,l),v(i+1,d,l),v(i+1,d,b),v(i,d,b),tint(c,w))
        if i%3==0:
            beam(v(i,9,17*s),v(i,9,h-6),.65*s,neve,5)
    for v,w,r,t,c in [(0,12,9,12,bruma),(12,3,13,13,ouro),(15,6,14,15,ferro)]:
        cylinder(x,y,z+h+s*v,r*s,w*s,c,12,t*s)


def portal(x,y,r=27,c=aura,z=.46):
    # Placa de teletransporte com runas embutidas em torno de um prisma.
    disco(x,y,z,r,.6*r,mix(ferro,c,.24))
    for i,(s,k) in enumerate([(1,bruma),(.91,c),(.78,ouro),(.68,neve),(.56,c)]):
        anel(x,y,z+.03*i,r*s,r*.046,k)
    for j in range(8):
        a=j*pi/4
        def v(t,d):return x+r*t*cos(a+d),y+.6*r*t*sin(a+d),z+.24
        quad(v(.74,0),v(.90,.094),v(1.09,0),v(.90,-.094),neve)
        tri(v(.49,-.12),v(.19,0),v(.49,.12),c if j%2 else bruma)
    disco(x,y,z+.27,r*.17,r*.11,neve,12)
    anel(x,y,z+.29,r*.69,r*.061,c)
    for j in range(4):
        a=j*pi/2
        quad(v(.09,0),v(.45,.33),v(.65,0),v(.45,-.33),c)


def degraus(a,b,dx,dy,n,h=4,z=0):
    # O primeiro degrau toca o piso de jogo, os demais sobem em direção
    # ao fundo. Os espelhos e os frisos seguem a perspectiva das laterais.
    for i in range(n):
        def v(f,q,e):
            x,y=entre(a,b,f)
            return x+(i+q)*dx,y+(i+q)*dy,z+h*(i+e)
        quad(v(0,0,0),v(1,0,0),v(1,0,1),v(0,0,1),placa)
        quad(v(0,0,1),v(1,0,1),v(1,1,1),v(0,1,1),bruma if i%2 else gelo)
        for k in (0,1):
            quad(v(k,0,-n-1),v(k,1,-n-1),v(k,1,1),v(k,0,1),fundo)
        beam(v(0,0,1),v(1,0,1),.72,neve,6)
        for k in (.09,.91):beam(v(k,0,1),v(k,1,1),.74,ouro,6)


def chip(x,y,z,w,h,c=fundo):
    box(x,y,z+2,w,h,4,c)
    box(x,y,z+4.43,w-5,h-4,1.15,ferro)
    for d in (-1,1):
        for j in range(8):
            a=(j-3.5)/8
            box(x+d*w*.5,y+a*h,z+1,8,1.9,2,prata)
            box(x+a*w,y+d*h*.5,z+1,2.7,6,2,prata)
    cylinder(x-.28*w,y-.28*h,z+5,2.74,.24,aura,8)
    for j in range(3):box(x+.11*w,y+3*j,z+5.21,(.22+j*.08)*w,1.24,.37,prata)


def floco(x,y,r,c=bruma,z=.38,miolo=True):
    # Rosácea hexagonal entalhada no chão do santuário.
    def v(a,l):return x+l*r*cos(a),y+.6*l*r*sin(a)
    anel(x,y,z,r,.022*r,c,.6,64)
    anel(x,y,z,r*.94,.011*r,c,.6,64)
    for j in range(6):
        a=pi/6+j*tau/6
        faixa(v(a,0 if miolo else .33),v(a,.95),z+.02,.033*r,c)
        for d in (-1,1):
            faixa(v(a,.58),v(a+d*.21,.78),z+.02,.03*r,c)
            faixa(v(a,.39),v(a+d*.28,.54),z+.02,.023*r,c)
            faixa(v(a+d*.26,.77),v(a+d*.52,.5),z+.02,.014*r,c)
        disco(*v(a,.94),z+.08,.05*r,.032*r,mel if miolo else c,8)
    if miolo:disco(x,y,z+.08,.09*r,.054*r,neve,8)


def farol(x,y,s,z=0,c=aura):
    shadow(x,y,z+.43,21*s,11*s,.39)
    for a,b,r,t,k in [(0,5,18,17,ferro),(5,2,18,18,ouro),(7,9,15,12,prata),
                      (16,39,11,9,placa),(55,4,12,13,ouro),(59,6,13,18,bruma),
                      (65,3,18,18,ferro),(68,4,15,12,ouro)]:
        cylinder(x,y,z+s*a,r*s,b*s,k,8,t*s)
    for j in range(8):
        a=j*pi/4
        beam((x+11*s*cos(a),y+6.6*s*sin(a),z+16*s),
             (x+9*s*cos(a),y+5.4*s*sin(a),z+55*s),1.25*s,c,6)
    cristal(x,y,z+72*s,11*s,37*s,0,c)
    for i in (-1,1):cristal(x+s*i*11,y,z+71*s,4*s,20*s,i*6*s,c,5)


def via(q,z=0,c=placa):
    laje(q,c,z,620,True)
    for d in (5,9):
        for g in shp.get_parts(shp.Polygon(q).buffer(-d,join_style=2)):
            contorno(list(g.exterior.coords)[:-1],z+.45,1.6 if d==5 else .73,bruma if d==5 else aura)


def arco(x,y,r,s=1):
    # Fundo escuro, aduelas de cristal e friso luminoso.
    h=r*1.32
    box(x,y-3,h*.5,r*2,5,h,noite)
    for j in range(16):
        def v(i,t,d):return x+t*cos(pi*i/16),y+d,h+t*sin(pi*i/16)
        tri((x,y-1,h),v(j,r,-1),v(j+1,r,-1),fundo)
        quad(v(j,r,1),v(j+1,r,1),v(j+1,r+13*s,1),v(j,r+13*s,1),pick([bruma,gelo,lago]))
        for t,w,c in [(r,1.61,aura),(r+11*s,2.5,prata),(r+14*s,1.3,ouro)]:
            beam(v(j,t,2),v(j+1,t,2),w*s,c)
    for d in (-1,1):
        box(x+d*(r+7*s),y,h/2,15*s,10*s,h,placa)
        for l,c in [(1,aura),(5,neve),(11,ouro)]:
            cylinder(x+d*(r+l*s),y+5*s,0,1.29*s,h,c,8)
    for j in range(6):
        box(x,y-.3,3+j*6,2*r,2.3,5,mix(placa,noite,j/5))
    cristal(x,y+8,h+r-9,7,22,0,aura)

