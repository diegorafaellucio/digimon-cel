"""GCAN02, andar superior do esconderijo. python -B pc/canion2.py.

As ferramentas de rocha e pontes também servem aos outros andares.
Shapely 2 é usado só na geração de placas, nunca na execução do jogo.
"""
from math import sin, cos, hypot, tau, pi, ceil
from random import Random
import shapely as shp
from loja2 import (scene, salvar, mix, ferro, aco, estanho, bronze, ouro,
                   mel, aceso, escuro, menta, porca)
from scene import tri, quad, box, beam, ball, ring, cylinder, tint, shadow
from arvores import _tuft
from gramado import grass, flowers
from savana5 import pedra
import arvores,gramado,savana5

rng=Random(3702)
u,pick=rng.uniform,rng.choice
areia=0xe9ae69
argila=0xc37245
rubro=0x883c29
vinho=0x582e36
sombra=0x37263b
rochas=(0xae5734,0xbc7244,0x985038,0xa86032,0x98513a)


def inicio(k):
    scene._faces.clear()
    scene._shadows.clear()
    rng.seed(3702+k)
    gramado._rng.seed(191+k)
    arvores._rng.seed(195+k)
    savana5.rng.seed(292+k)


def p(x,y,z):return x,y+.8*z,z


def entre(a,b,t):return tuple(x*(1-t)+y*t for x,y in zip(a,b))


def curva(perfil,x):
    for (a,y),(b,v) in zip(perfil,perfil[1:]):
        if x<=b:return y+(v-y)*max(0,(x-a)/(b-a))
    return perfil[-1][1]


def fundo(w,h,ceu=None):
    # Paredões distantes e névoa junto ao leito seco do cânion.
    for y in range(ceu if ceu else -20,h+17,8):
        c=mix(0x52384a,0xcf7b53,(y/h)**2*.86)
        quad(p(-20,y,-421),p(w+30,y,-421),p(w+30,y+8,-421),p(-20,y+8,-421),c)
    for i in range(3):
        n=ceil(w/37)+4
        for j in range(n):
            x=j*37-48+u(-14,14)
            y=u(ceu+98 if ceu else 11,h+147)
            r=u(44,109)
            c=mix(0x593449,0xc2785a,.22+.19*i)
            pedra(*p(x,y,-379+44*i),r,r*.56,r*u(.29,.71),tint(c,u(.84,1.13)))
    if ceu is None:return
    for y in range(-16,ceu+7,3):
        c=mix(0x79cae7,0xffe5ac,(y+15)/(ceu+14))
        quad(p(-30,y,-900),p(w+34,y,-900),p(w+34,y+3,-900),p(-30,y+3,-900),c)
    for j in range(12):
        x=u(-8,w+27)
        y=u(-9,ceu*.57)
        for _ in range(8):
            r=u(7,18)
            a=x+u(-34,34)
            b=y+u(-5,4)
            for i in range(9):
                def v(t):return p(a+r*1.46*cos(t),b+r*.46*sin(t),-899.8)
                tri(v(i*tau/9),v((i+1)*tau/9),p(a,b,-899.3),0xfff5e3)
    for i in range(3):
        f=ceu+10*i
        for x in range(-27,w+31,27):
            y=f+u(-5,7)
            tom=mix(0xcc8260,0x79404a,i*.5)
            quad(p(x-17,y,-180+i*35),p(x+18,y-3,-180+i*35),
                 p(x+21,h+14,-180+i*35),p(x-24,h+14,-180+i*35),tint(tom,u(.85,1.11)))
            y-=u(6,16)
            pedra(*p(x,y+26,-168+i*35),u(17,28),7,u(21,35),tom)



def borda(contorno,altura=260,cor=argila,sobe=False,passo=13):
    # Perfis fraturados com grupos horizontais de arenito e xisto.
    pontos=[]
    for a,b in zip(contorno,contorno[1:]):
        n=max(1,ceil(hypot(a[0]-b[0],a[1]-b[1])/passo))
        for i in range(n):
            x,y=entre(a,b,i/n)
            pontos.append((x,y,u(-6,6),u(-5,5),u(.79,1.21),u(-.08,.08)))
    pontos.append((*contorno[-1],0,0,1,0))
    ant=[]
    for j,d in enumerate([0,2,5,12,22,24,28,43,60,64,68,85,106,112,134,163,167,181,201,229,243,272,310,361,430,540,670,840]):
        pts=[]
        for x,y,dx,dy,k,v in pontos:
            t=min(1,d/36)
            w=t*(.85+.26*sin(.056*d+.013*x))
            px=x+w*(dx+u(-2,2)+d*v)
            py=y+(-1 if sobe else 1)*(d+t*(dy+u(-2,2)+4*sin(.036*x)))
            z=(1 if sobe else -1)*(d*(.91+v)+t*u(-3.2,3.2))
            pts.append(p(px,py,z))
        if ant:
            c=mix(cor,sombra,min(1,d/214)**.63)
            if sobe:c=mix(cor,vinho,min(1,d/311)**1.4)
            if j<=2:c=mix(c,areia,.39)
            if j in [5,9,13,16,20]:c=tint(c,.68)
            for i in range(1,len(pts)):
                a,b,g,l=ant[i-1],ant[i],pts[i],pts[i-1]
                cc=tint(c,pontos[i][4]*u(.94,1.07))
                tri(a,b,g,cc)
                tri(g,l,a,tint(cc,u(.83,1.17)))
        ant=pts
        if d>=altura:break


def chao(contorno,c=areia,passo=24):
    # As placas são sólidos com chanfro sobre uma base triangular fechada.
    forma=shp.Polygon(contorno).buffer(0)
    xmin,ymin,xmax,ymax=forma.bounds
    altura=passo*.74
    centros=[]
    for i in range(-1,ceil((xmax-xmin)/passo)+2):
        for j in range(-1,ceil((ymax-ymin)/altura)+2):
            centros.append((xmin+passo*(i+u(-.42,.42)),ymin+altura*(j+u(-.41,.41))))
    base=shp.constrained_delaunay_triangles(forma)
    for face in base.geoms:
        tri(*[p(x,y,-.87) for x,y in list(face.exterior.coords)[:-1]],tint(c,.68))
    celulas=shp.get_parts(shp.voronoi_polygons(shp.MultiPoint(centros)))
    placas=shp.get_parts(shp.intersection(celulas,forma))
    for pl in placas:
        if pl.geom_type!="Polygon" or pl.area<.9:continue
        x,y=pl.representative_point().coords[0]
        if not pl.covers(pl.centroid):continue
        x,y=pl.centroid.coords[0]
        h=u(.11,.62)
        base=tint(c,(1+.06*sin(.041*x+.025*y)+.047*cos(.087*y-.023*x))*u(.92,1.04))
        fora=[]
        topo=[]
        for v in list(pl.exterior.coords)[:-1]:
            fora.append(p(*entre(v,(x,y),.011),-.76))
            topo.append(p(*entre(v,(x,y),u(.064,.15)),u(.12,.8)*h))
        for j in range(len(fora)):
            quad(fora[j-1],fora[j],topo[j],topo[j-1],tint(base,u(.79,1.02)))
            tri(topo[j-1],topo[j],p(x,y,h),tint(base,u(.945,1.047)))
        if rng.random()<.57:
            s=u(.69,2.6)
            pedra(x,y,.21,s*1.4,s*.72,s*.64,tint(c,u(.64,.93)))


def mesa(contorno,c=areia,passo=24):
    borda([*contorno,contorno[0]],350,tint(argila,u(.88,1.06)))
    chao(contorno,c,passo)


def ponte(a,b,c,d,n,largura=1.):
    # Tábuas de ferro com frisos transversais e apoios sextavados;
    # a/b e d/c são as duas soleiras, acompanhando a câmera de cada MAP.
    def v(t,s,h):return p(*entre(entre(a,b,t),entre(d,c,t),s),h)
    quad(v(0,0,.33),v(1,0,.33),v(1,1,.33),v(0,1,.33),ferro)
    for i in range(n):
        f,g=i/n,(i+.88)/n
        co=tint(0x96918f,u(.81,1.08))
        quad(v(0,f,.77),v(1,f,.77),v(1,g,.77),v(0,g,.77),co)
        beam(v(0,f,1),v(1,f,1),.48*largura,0xc5c3b7,5)
    for t in (.013,.987):
        beam(v(t,0,.08),v(t,1,.08),1.37*largura,bronze,7)
        for i in range(0,n,4):
            cylinder(*v(t,i/n,1.32),1.48*largura,1.12*largura,ferro,7)
    for t in (0,1):
        beam(v(-.08,t,1.21),v(1.08,t,1.21),2.39*largura,aco,7)
        for j in (-.054,1.051):
            cylinder(*v(j,t,1.8),3.69*largura,1.62*largura,ouro,8)
            cylinder(*v(j,t,3.51),1.89*largura,.65*largura,ferro,6)


def elevador(x,y,t,ang=0):
    # Os cabos e a chamada são externos ao vão de passagem.
    def v(a,b,h):return x+t*a,y+t*(b+ang*a),h*t
    for i in (-1,1):
        a=35*i
        beam(v(a,-6,0),v(a,-6,352),5*t,ferro,10)
        beam(v(a,-3,0),v(a,-3,340),1.5*t,aco,7)
        for z in (12,81,157,234):cylinder(*v(a,-6,z),6.36*t,4*t,aco)
    for i in (-1,1):
        a=27*i
        for j in range(8):
            k=j*11
            quad(v(a-4,0,k),v(a+4,0,k+4),v(a+4,0,k+15),v(a-4,0,k+11),ouro if j%2 else escuro)
    quad(v(-24,-2,-2),v(24,-2,-2),v(24,-2,80),v(-24,-2,80),0x101523)
    for j in range(-20,24,7):beam(v(j,-1,5),v(j,-1,78),.47*t,0x28233a)
    beam(v(-36,0,84),v(36,0,84),9.4*t,ferro,5)
    beam(v(-24,6,84),v(24,6,84),3.87*t,aceso,4)
    box(*v(-41,0,47),t*11,6*t,19*t,escuro)
    for j in [1,-1]:
        a=v(-41,3,46+4*j)
        ball(*a,2.7*t,1.7*t,2.7*t,menta if j==1 else mel)
    for j in range(4):
        beam(v(-31,3+j*2,.85),v(31,3+j*2,.85),.96*t,aco if j%2 else estanho)
    for i in range(9):
        x0=i*7-29
        beam(v(x0,4,1),v(x0+4,9,1),.86*t,ouro if i%2 else escuro)


def topo():
    fundo(640,256,94)
    mesa([(17,151),(76,118),(160,99),(242,107),(290,102),(322,114),(311,137),
          (259,169),(191,181),(104,180),(39,167)],0xe5ac67,15)
    mesa([(288,153),(342,134),(412,133),(478,143),(491,157),(461,165),
          (418,170),(313,181),(286,171)],0xe8af67,14)
    mesa([(394,98),(423,83),(501,82),(554,93),(547,107),(451,110)],0xd59961,12)
    mesa([(567,99),(581,73),(653,65),(670,101),(647,115)],0xc3915a,13)
    ponte((277,110),(297,122),(438,99),(416,89),33,.55)
    ponte((421,165),(463,158),(687,232),(638,261),47,.69)
    ponte((502,95),(504,105),(585,106),(584,96),19,.49)
    for k in range(12):
        x=475+k*10
        pedra(x,79,0,18,11,u(58,68),pick(rochas))
        _tuft(x,77,71,18,8,10,pick([0x59983b,0x94b83f,0x69a738]),.83)
    borda([(73,113),(94,140),(157,142),(210,134),(237,136),(222,111)],181,0x794335,True,9)
    for x in [92,101,148,165,183]:
        beam((x,132,3),(x,129,227),u(1.6,3.2),ferro,7)
    elevador(211,136,.61,-.11)
    # Cesto e escada de serviço na lateral do contrapeso.
    for x in [127,138]:beam((x,144,32),(x,144,154),1.43,ferro,6)
    for i in range(17):beam((125,144,32+i*7),(140,144,32+i*7),.97,aco,5)
    for j in range(7):box(91,143,57+j*5,57,7,1.93,ferro)
    for x in [67,79,91,103,115]:
        box(x,144,72,1.77,7,33,aco)
        ball(x,144,88,3.5,2.14,3.5,ouro)


if __name__=="__main__":
    inicio(2)
    topo()
    salvar("canion2",640,256)

