"""Santuário de Leomon. Gerar com python -B pc/leao1.py.

O pedestal recebe a tabuleta pelo evento 52 do jogo. O gerador também
fornece o abismo luminoso e a pedra entalhada de LEOM02.
"""
from math import sin,cos,pi,tau,hypot
from random import Random
import shapely as shp
from canion2 import p,entre,borda,inicio,pedra
from loja2 import salvar,mix
from scene import box,beam,cylinder,quad,tri,shadow,tint,ball,ring

rng=Random(11375)
u,pick=rng.uniform,rng.choice
aco=0x73888a
ferro=0x263544
musgo=0x4e7361
jade=0x699981
calcario=0xabb9a1
osso=0xe8dcab
peltre=0x788980
escuro=0x273e40
ouro=0xe8a434
luz=0xffed94
marfim=0xfff5c9


def cristal(x,y,z,t,d,c,desce=False):
    a=u(0,tau)
    lados=5
    s=-1 if desce else 1
    def r(i,k,w):
        v=a+i*tau/lados
        return x+w*t*cos(v),y+w*t*.61*sin(v),z+s*k*d
    for j in range(lados):
        co=tint(c,(1.24,1.08,.74,.54,.86)[j])
        quad(r(j,0,.9),r(j,.71,.93),r(j+1,.71,.93),r(j+1,0,.9),co)
        tri(r(j,.71,.93),r(j+1,.71,.93),(x-t*.23,y,z+d*s),tint(co,1.38))
        if j==0:
            tri(r(j,.71,.98),r(j,.19,.98),r(j+1,.22,.97),0xa7fed0)


def abismo(w,h):
    # Penhascos e luz difusa sobre a névoa. Os cristais pendentes são
    # feitos de prismas, com faces de brilho independente.
    for y in range(-30,h+22,6):
        c=mix(0x0d1c36,0xdefbd7,min(1,(y+14)/h*1.5))
        quad(*[p(x,v,-602) for x,v in ((-8,y),(w+8,y),(w+8,y+6),(-8,y+6))],c)
    for j in range(250):
        x,y=u(-43,w+40),u(-35,h*.78)
        r=u(7,39)
        cor=mix(0x1a1e35,0xd1e3c5,max(0,y/h))
        pedra(*p(x,y,-478),r,.61*r,r*u(.72,2.41),tint(cor,u(.79,1.23)))
    for j in range(26):
        x=u(-5,w+17)
        y=u(-73,6)
        for i in range(rng.randint(4,13)):
            cristal(*p(x+u(-24,24),y+u(-6,7),-214),u(4,13),u(29,122),
                    pick([0x149a5c,0x40c066,0x12b980,0x18895d]),True)
    for i in range(420):
        x,y=u(-5,w+1),u(h*.4,h+1)
        t=u(2,31)
        c=mix(0x98c7ae,0xfff9dc,(y-h*.4)/(h*.41))
        for k in range(8):
            def q(k):
                return p(x+t*cos(k*tau/8),y+.42*t*sin(k*tau/8),-290)
            tri(q(k),q(k+1),p(x,y,-288),tint(c,u(.96,1.09)))


def pedra_antiga(q,c,pontos,passo=16):
    # A borda das placas já acompanha a silhueta do MAP. As trilhas de
    # cobre são cortadas pela mesma silhueta e acompanham a superfície.
    forma=shp.Polygon(q).buffer(0)
    borda(q+[q[0]],57,0x567368,False,9)
    for face in shp.constrained_delaunay_triangles(forma).geoms:
        tri(*[(*v,-.21) for v in list(face.exterior.coords)[:-1]],tint(c,.72))
    xmin,ymin,xmax,ymax=forma.bounds
    centros=[(x+u(-.35,.35)*passo,y+u(-.23,.23)*passo)
             for x in range(int(xmin)-passo,int(xmax)+passo,passo)
             for y in range(int(ymin)-passo,int(ymax)+passo,round(.68*passo))]
    placas=shp.intersection(shp.get_parts(shp.voronoi_polygons(shp.MultiPoint(centros))),forma)
    for k in placas:
        if k.geom_type!='Polygon' or k.area<.44 or not k.covers(k.centroid):continue
        x,y=k.centroid.coords[0]
        v=list(k.exterior.coords)[:-1]
        f=.98+.04*sin(x*.04-y*.045)+.02*cos(x*.098+y*.14)
        cor=tint(c,u(.971,1.024)*f)
        for j in range(len(v)):
            tri((*v[j-1],0),(*v[j],0),(x,y,.043),tint(cor,u(.97,1.03)))
        if rng.random()<.45:
            tri((x-2.53,y,.07),(x+1,y,.07),(x+.8,y-.78,.07),tint(c,.81))
    for linha in pontos:
        for path in shp.get_parts(shp.intersection(shp.LineString(linha),forma)):
            if path.geom_type!='LineString':continue
            v=list(path.coords)
            for a,b in zip(v,v[1:]):
                d=hypot(a[0]-b[0],a[1]-b[1])
                if d<.1:continue
                ix,iy=(a[1]-b[1])/d,(b[0]-a[0])/d
                for w,z,co in [(1.95,.11,tint(c,.56)),(.98,.18,tint(c,.77)),(.34,.23,osso)]:
                    def n(p,s):return p[0]+ix*w*s,p[1]+iy*w*s,z
                    quad(n(a,-1),n(a,1),n(b,1),n(b,-1),co)
            for x,y in (v[0],v[-1]):
                cylinder(x,y,.17,4.3,.17,tint(c,.57),9)
                cylinder(x,y,.34,2.61,.22,tint(c,.87),9)
                cylinder(x,y,.58,1.37,.14,ouro,7)


def brasao():
    # Cabeça de felino de pedra esculpida em baixo-relevo. Uma gola de
    # lajes, arcos das sobrancelhas e presas enquadram o centro da estátua.
    def q(x,y,z):
        return 273+x,y+17-.226*x,z-6
    def volume(x,y,z,w,d,h,c):
        ball(*q(x,y,z),w,d,h,c,10,6)
    def laje(vertices,y,c):
        a=[q(x,y,z) for x,z in vertices]
        b=[q(x,y-9,z) for x,z in vertices]
        for j in range(len(a)):
            quad(a[j-1],a[j],b[j],b[j-1],tint(c,.69))
        for j in range(1,len(a)-1):tri(a[0],a[j],a[j+1],c)
    for i in range(22):
        a=.71+i*(tau-1.42)/21
        def v(a,r):return sin(a)*r,99-cos(a)*r*.83
        laje([v(a-.19,25),v(a,63+11*sin(1.4*i)),v(a+.18,27)],
             89+(i%2)*6,tint(jade,u(.73,1.12)))
    volume(0,95,95,37,13,38,calcario)
    for s in (-1,1):
        volume(28*s,92,119,11,7,13,peltre)
        laje([(s*8,85),(s*29,109),(s*24,84),(s*12,72)],108,peltre)
        laje([(s*4,94),(s*25,102),(s*15,88)],113,escuro)
        beam(q(s*12,114,94),q(s*18,114,97),1.11,ouro,7)
        laje([(s*4,96),(s*26,108),(s*17,111),(s*3,104)],114,osso)
        volume(s*9,115,78,11,5,11,osso)
        beam(q(s*11,114,71),q(s*9,116,49),3.91,osso,8,.6)
        # Ombros e garras sobre a cornija.
        volume(47*s,86,62,21,17,15,peltre)
        for j in range(4):
            x=s*(35+j*7)
            volume(x,102,57,4.31,6,11,calcario)
            beam(q(x,107,54),q(x,107,47),2.37,osso,6,.48)
    laje([(-9,86),(9,86),(0,77)],121,escuro)
    volume(0,106,69,16,6,9,ferro)
    laje([(-8,62),(8,62),(0,51)],115,calcario)
    laje([(-8,119),(0,132),(8,119),(0,103)],109,musgo)


def altar():
    a=-.362
    def q(x,y,z):
        return 296+cos(a)*x-sin(a)*y,122+.6*(sin(a)*x+cos(a)*y),z
    def bloco(x,y,z,w,d,h,c):
        box(*q(x,y,z),w,d*.6,h,c,a)
    for x in (-1,1):
        for j in range(3):
            bloco(x*125,-34,55+j*91,41,169,95,tint(musgo,u(.83,1.06)))
            bloco(x*125,-34,99+j*91,45,178,9,peltre)
        bloco(x*125,53,57,31,6,62,peltre)
        bloco(x*125,56,55,22,4,6,musgo)
        bloco(x*125,56,55,5,4,28,osso)
        bloco(x*125,56,41,12,4,6,ouro)
        for h in (19,88):
            bloco(x*125,55,h,31,4,3,ouro)
        bloco(x*91,94,10,26,253,21,peltre)
        bloco(x*91,94,20,29,253,3,calcario)
        for j in range(5):
            bloco(x*91,j*38+24,20,30,2.11,3.71,musgo)
        for y in (62,175):
            px,py,pz=q(x*91,y,22)
            cylinder(px,py,pz,12,4,ferro,14)
            ring(px,py,pz+4,11,1.51,ouro,12)
            if x<0:
                if y==165:
                    cylinder(px,py,pz+4,9,15,aco,10,7)
                    ring(px,py,pz+19,9,1.61,ouro,12)
                continue
            cylinder(px,py,pz+3,8,9,ouro,10,13)
            cylinder(px,py,pz+12,12,4,luz,10)
            ball(px,py,pz+26,10.71,6.61,17,marfim,11,6)
            ring(px,py,pz+17,10,1.18,ouro)
            for j in range(5):
                t=j*tau/5
                beam((px+10*cos(t),py+6*sin(t),pz+13),
                     (px+8*cos(t),py+4*sin(t),pz+35),.93,ouro)
    bloco(0,-65,31,166,85,62,jade)
    bloco(0,-62,61,163,89,6,peltre)
    bloco(0,-42,12,146,61,23,calcario)
    bloco(0,-36,22,149,56,3,osso)
    bloco(0,-85,74,117,34,64,escuro)
    # Reserva da peça de missão. A célula 52 fica adiante desta base.
    bloco(0,-13,7,68,21,14,peltre)
    bloco(0,-13,15,70,22,4,osso)
    bloco(0,-11,17,53,11,1.5,ferro)
    for x in (-1,1):
        for j in range(5):
            bloco(x*(40+j*6),-8,32,3,4,4+(j%2)*5,ouro)
    shadow(*q(0,40,.24),101,45,.41)
    brasao()


def leao1():
    inicio(113)
    abismo(640,512)
    q=[(22,119),(47,93),(177,-7),(221,-16),(412,-17),(501,74),
       (609,114),(647,188),(635,278),(658,328),(570,365),(525,423),
       (575,532),(451,541),(404,457),(301,431),(232,465),(124,435),
       (30,392),(-6,338),(43,269),(27,221)]
    trilhas=[]
    for i in range(4):
        trilhas.append([(171+13*i,171),(243+i*17,375),(302+i*13,391),(365+14*i,472)])
        trilhas.append([(614-16*i,141),(565-9*i,163),(493-11*i,328),(408-12*i,373),(384-9*i,413)])
        trilhas.append([(520-i*14,482),(443-i*13,396),(395-i*14,384),(371-i*16,355)])
        trilhas.append([(600,295+i*13),(550,288+i*13),(485,353+i*13),(455,359+i*12)])
    for i in range(3):
        trilhas.append([(47,151+i*19),(51,242+i*17),(88,266+i*18),(145+i*18,241+i*17)])
    pedra_antiga(q,0xb3a082,trilhas,18)
    altar()
    for x in (455,508,561):
        box(x,105,17,51,49,37,musgo,-.23)
        box(x,104,37,52,49,4,calcario,-.23)
        for i in range(14):
            r=u(1.7,8)
            pedra(x+u(-18,21),99+u(-16,12),38,r,.6*r,r,pick([escuro,musgo,jade]))
    salvar('leao1',640,512)


if __name__=='__main__':
    leao1()

