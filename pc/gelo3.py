"""FRZL03 (90). Cruzamento da Terra Gelada. python -B pc/gelo3.py.

Gelo e pedra são superfícies facetadas com bordas chanfradas. A grade
jogável está no nível zero. As alturas são registradas na projeção do MAP.
"""
import shapely as shp
from math import ceil
from neve import (tri, quad, shadow, beam, cylinder, ring, ball, box, tint,
                  rng, u, pick, num, cos, sin, tau, pi, hypot, ponto, mix, faixa,
                  tufo, cristal, arvore, rebite, branco, neve, gelo, azul, sombra,
                  preto, marinho, ferro, patina, laranja, ouro, latao, cobre)
from loja2 import salvar, porca
from savana5 import pedra
import savana5

geada=0xb0dcee
celeste=0x89e6f2
turquesa=0x39b9c4
rochas=[0x534557,0x645265,0x53465c,0x48405a,0x56516b]


def iniciar(n):
    rng.seed(98480+n)
    savana5.rng.seed(1921+n)


def p(x,y,z):return x,y+.8*z,z


def frio(x,y):
    return .43+.15*sin(.031*x+.039*y)+.19*cos(.041*x-.021*y)+.09*cos(.11*x+.13*y)+.06*sin(.035*x+.14*y)


def leito(x,y):
    t=frio(x,y)
    c=mix(0x56485b,0xb5806f,t)
    return mix(c,mix(0x4e7491,0x94b3be,t),.37+.27*sin(.021*x-.013*y)+.12*cos(.054*y))


def placas(contorno,cor=leito,passo=19,prof=0):
    """Crosta em placas, com microfissuras azuladas refletindo o céu."""
    forma=shp.Polygon(contorno).buffer(0)
    a,b,c,d=forma.bounds
    def semear():
        y=b-2*passo
        while y<d+passo*2:
            r=passo*(1+prof*(y-b)/(d-b))
            x=a-2*r
            while x<c+r*2:
                yield x+r*u(-.38,.38),y+r*u(-.26,.26)
                x+=r
            y+=.68*r
    centros=shp.MultiPoint(list(semear()))
    for t in shp.constrained_delaunay_triangles(forma).geoms:
        tri(*[p(x,y,-.32) for x,y in list(t.exterior.coords)[:-1]],0x7c9daa)
    poligonos=shp.get_parts(shp.voronoi_polygons(centros))
    partes=shp.get_parts(shp.intersection(poligonos,forma))
    for t in partes:
        if t.geom_type!='Polygon' or t.area<.56:continue
        x,y=t.centroid.coords[0]
        if not t.covers(t.centroid):continue
        c=tint(cor(x,y),u(.94,1.05))
        topo=[]
        borda=[]
        k=u(.931,.983)
        h=u(.19,.45)
        for v in list(t.exterior.coords)[:-1]:
            borda.append(p(*v,-.01))
            topo.append(p(*ponto((x,y),v,k),h))
        for i in range(len(topo)):
            n=mix(tint(c,.79),0xb9ebff,u(.08,.72))
            quad(borda[i-1],borda[i],topo[i],topo[i-1],n)
            tri(topo[i-1],topo[i],p(x,y,h+.12),tint(c,u(.968,1.045)))
        for j in range(2):
            v=ponto((x,y),pick(list(t.exterior.coords)),u(.19,.84))
            r=u(.36,2.26)
            tri(p(v[0]-r,v[1],.62),p(v[0]+r,v[1]-.2,.62),p(v[0],v[1]+r*.62,.63),
                mix(c,neve,u(.12,.62)) if j else tint(c,.68))


def banco(linha,h=18):
    """Cornija arredondada. A geometria segue as curvas do barranco."""
    pol=shp.Polygon(linha).buffer(0)
    fora=pol
    for larg,z0,z1,c in [(2,0,.21,0x6398bd),(4,.21,.61,0x9ec6e9),
                         (6,.61,.92,0xc2dff4),(9,.92,1,neve)]:
        dentro=fora.buffer(-larg,quad_segs=2)
        g=fora.difference(dentro)
        for face in shp.constrained_delaunay_triangles(g.segmentize(15)).geoms:
            def v(x,y):
                z=z0 if fora.boundary.distance(shp.Point(x,y))<.02 else z1
                return p(x,y,z*h)
            tri(*[v(x,y) for x,y in list(face.exterior.coords)[:-1]],tint(c,u(.966,1.022)))
        fora=dentro
    for t in shp.constrained_delaunay_triangles(fora).geoms:
        tri(*[p(x,y,h) for x,y in list(t.exterior.coords)[:-1]],0xd6edff)
    a,b,c,d=pol.bounds
    shp.prepare(fora)
    for _ in range(int(pol.area/216)):
        x,y=u(a,c),u(b,d)
        if not shp.contains_xy(fora,x,y):continue
        r=u(3,18)
        if rng.random()<.097:
            tufo(*p(x,y,h),r*1.45,r*.6,r*.27,neve,8)
        else:
            tri(p(x-r*.6,y,h+.08),p(x+r,y-.54,h+.08),p(x,y+1.67,h+.09),pick([0xb3d7ed,branco]))


def rastro(pts,esc=1):
    # Marcas de uma travessia anterior sobre a crosta.
    lado=1
    for a,b in zip(pts,pts[1:]):
        d=hypot(b[0]-a[0],b[1]-a[1])
        if d<1:continue
        for j in range(max(1,int(d/14))):
            lado*=-1
            if rng.random()<.15:continue
            x,y=ponto(a,b,j/max(1,int(d/14)))
            c,d1=(b[0]-a[0])/d,(b[1]-a[1])/d
            s=esc*u(.81,1.08)
            def v(i,j):return p(x+(i*c-(j+lado*4)*d1)*s,y+(i*d1+(j+lado*4)*c)*s,.74)
            for i in range(3):
                quad(v(1.6*i,-2.34),v(1.6*i,2.34),v(1.6*i+1.1,1.67),v(1.6*i+1.1,-1.67),0x595871)
            quad(v(-2,-1.23),v(-2,1.23),v(-1,1.43),v(-1,-1.43),0x667087)


def agulha(x,y,h,r,dx=0,z=0):
    # Prismas com ponta descentrada, aresta translúcida e fraturas interiores.
    cores=[0x3a94ba,0x6cd5e5,0xc2fcff,0x4ea9d3,0x2474ad,0x5477b8]
    a=u(0,tau)
    base=[]
    meia=[]
    topo=[]
    for i in range(6):
        t=a+tau*i/6
        k=u(.71,.93)
        def v(q,l):return x+q*dx+cos(t)*r*l,y+sin(t)*r*.58*l,z+q*h
        base.append(v(-.04,1))
        meia.append(v(u(.33,.66),.96))
        topo.append(v(k,.75))
    for i in range(6):
        c=cores[i]
        quad(base[i-1],base[i],meia[i],meia[i-1],tint(c,.84))
        quad(meia[i-1],meia[i],topo[i],topo[i-1],c)
        tri(topo[i-1],topo[i],(x+dx*1.09,y,z+h),mix(c,branco,.66))
        tri(meia[i],topo[i],ponto(topo[i],topo[i-1],.18),0xe4ffff)


def agrupamento(x,y,s=1,z=0,dx=0):
    for j in range(7):
        d=(j-3)*9*s
        h=(82-abs(d/s)*1.91)*u(.76,1.25)*s
        agulha(x+d,y+u(-6,6),h,u(4,9)*s,dx*h+d*.26,z)
    tufo(x,y+5,z,31*s,11*s,7*s)


def cabine():
    # O eixo da cabine acompanha a diagonal de FRZL03. As grades 120
    # ficam à esquerda da soleira, sem penetrar na parede ou no telhado.
    a=.885
    def v(x,y,z):return 637+cos(a)*x-sin(a)*y,475+.6*(sin(a)*x+cos(a)*y)+13.6,z+17
    def bloco(x,y,z,w,d,h,c):box(*v(x,y,z),w,d*.6,h,c,a)
    bloco(0,0,4,121,121,8,marinho)
    bloco(0,0,10,111,118,5,0xa4bbc4)
    for i in range(10):
        for j in range(8):
            bloco(-48.6+10.8*i,-47+10.8*j,13.2,10.3,10.3,2.9,tint(0x397c90,u(.79,1.12)))
    bloco(0,-54,62,118,10,102,0x31526a)
    bloco(0,-49,60,104,1,84,0x1b3143)
    for i in (-1,1):
        bloco(i*55,0,62,8,116,106,0x42727d)
        bloco(i*55,55,62,9,7,112,0xa6c8c1)
        for k in range(3):
            bloco(i*60,-40+k*40,60,3,5,96,0x1d495b)
        for h in [15,94]:
            bloco(i*55,55,h,10,8,6,latao)
            ball(*v(i*55,61,h),1.89,1.31,2.15,ouro,8,3)
    bacia=[]
    for i in range(20):
        t=i*tau/20
        bacia.append(v(20*cos(t),-1+29*sin(t),22))
    for i in range(20):
        t=i*tau/20
        tri(bacia[i-1],bacia[i],v(0,-1,17),0x2c485b)
        beam(bacia[i-1],bacia[i],2.8,0xffedcd,8)
        beam(bacia[i],v(20*cos(t),-1+29*sin(t),13),2.3,0xb2c7c5,7)
    for i in (-1,1):bloco(i*29,-3,16,10,54,3,0xf1eacf)
    bloco(0,0,114,137,133,10,0x578299)
    bloco(0,0,120,139,136,5,gelo)
    bloco(0,0,124,137,134,4,neve)
    bloco(0,0,127,128,122,3,branco)
    bloco(0,67,110,99,3,11,patina)
    for i in range(5):
        bloco(i*15-30,69,111,9,1.8,3.9,0x8debef)
    for i in range(13):
        x=-64+10.6*i
        cristal(*v(x,68,121),u(8,31),u(1.56,3.28))
        tufo(*v(x,64,121),u(9,15),6,6)
    for x,y in [(739,389),(761,408),(674,555),(736,583)]:
        tufo(x,y,0,54,31,u(22,46))
    shadow(635,481,.31,109,63,.48)


def visor():
    # Placa de vidro sobre uma raiz congelada e tampa de manutenção.
    a,b,c,d=(283,234),(420,250),(388,325),(239,305)
    def v(t,s,z):return p(*ponto(ponto(a,b,t),ponto(d,c,t),s),z)
    for t,h,cor in [(0,.92,marinho),(.012,1.31,0x738d96),(.035,1.59,0x9eb8be),(.07,1.92,0x3b6378)]:
        quad(v(t,t,h),v(1-t,t,h),v(1-t,1-t,h),v(t,1-t,h),cor)
    for i in range(6):
        n=i/6
        quad(v(.08,.08+n*.84,2),v(.92,.08+n*.84,2),v(.92,.22+n*.84,2),v(.08,.22+n*.84,2),
             mix(0x34738b,0x849caa,i/6))
    for t,s,u1,h,l in [(.15,.10,.62,.86,3),(.22,.21,.15,.77,2),(.32,.35,.71,.37,2),(.36,.44,.29,.83,1),
                       (.47,.38,.51,.13,1),(.61,.37,.74,.19,.74),(.47,.59,.8,.81,1.4),(.4,.51,.72,.56,.95)]:
        tri(v(t-.01*l,s,2.23),v(t+.01*l,s,2.23),v(u1,h,2.24),marinho)
    for t in [.3,.37,.55,.84]:
        tri(v(t,.08,2.31),v(t+.038,.08,2.31),v(t-.21,.91,2.31),0xa0d9e4)
    for i in range(8):
        for j in [.025,.975]:
            cylinder(*v(.037+i*.131,j,1.89),1.37,.73,ouro,7)
    box(394,231,1.16,46,27,1.83,marinho,.213)
    for i in range(5):
        box(396-i,222+4*i,2.42,36,2.16,.55,ferro,.213)


def bifurcacao():
    placas([(-24,-33),(796,-33),(796,661),(-24,661)],passo=16,prof=.44)
    norte=[(45,-39),(65,28),(107,91),(170,135),(239,174),(344,190),(451,187),
           (509,171),(562,142),(613,83),(656,39),(685,-41)]
    banco(norte,31)
    for x,y,s in [(117,51,.63),(168,31,.63),(245,128,1.28),(281,97,.68),
                  (379,82,.77),(412,141,.79),(501,65,1.11),(542,114,.62),(581,89,.91)]:
        arvore(*p(x,y,31)[:2],s,0,31)
        tufo(*p(x,y,31),20*s,8*s,5*s)
    for x in range(173,540,32):
        y=165-.00091*(x-333)**2
        tufo(*p(x,y,26),u(19,42),10,u(5,14))
    banco([(-65,251),(20,257),(53,285),(57,403),(80,454),(117,515),(169,544),
           (180,586),(165,693),(-41,686)],19)
    for x,y,s in [(16,318,.22),(22,394,.45),(103,602,.48),(32,696,.94)]:
        arvore(*p(x,y,18)[:2],s,0,18)
    banco([(793,266),(739,270),(715,305),(527,330),(502,374),(501,428),(533,473),
           (571,494),(611,526),(617,591),(608,691),(799,691)],16)
    for x,y,s in [(755,360,.55),(726,616,.61),(688,685,.81)]:arvore(x,y,s)
    rastro([(737,173),(640,208),(497,227),(386,342),(348,455),(300,661)])
    rastro([(51,199),(157,223),(216,263),(319,355)],.94)
    visor()
    cabine()


if __name__=="__main__":
    iniciar(3)
    bifurcacao()
    salvar("gelo3",768,640)
