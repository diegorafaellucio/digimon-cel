"""KODA08, portal do crânio. Gerar com python -B pc/antigo8.py.

A abertura sob as vértebras conduz ao refúgio a norte. A passagem 110,
na extremidade direita do pátio, retorna ao túnel de ossos.
"""
from math import sin,cos,tau,pi
from random import Random
from antigo4 import terra,escarpa,cano,capim,roda,patina,ardosia,musgo,osso,medula
from antigo5 import osso_longo
from canion2 import entre,p
from loja2 import salvar,bronze,ferro,ouro,mix,aco,porca
from scene import ball,beam,quad,tri,box,shadow,tint,cylinder,ring
from savana5 import pedra
from gramado import grass,flowers

rng=Random(8708)
u,pick=rng.uniform,rng.choice
calcario=0xc3bc81
verdete=0x77934e
fundo=0x242337


def cavidade(x,y,z,r,h,a):
    # Órbitas recuadas com aresta elevada, paredes internas e fundo.
    def anel(t,w,v):
        c,s=r*cos(t)*w*(1-.11*sin(t)),h*sin(t)*w*(1+.16*cos(3*t))
        return p(x+c*cos(a)-s*sin(a),y+s*cos(a)+c*sin(a),z+v)
    for j in range(18):
        t,s=tau*j/18,tau*(j+1)/18
        for f,g,v,d,c in [(.01,.78,0,1,fundo),(.78,.93,1,6,0x454830),
                          (.93,1.1,6,8,0x92a25b),(1.1,1.46,8,-4,verdete)]:
            quad(anel(t,f,v),anel(s,f,v),anel(s,g,d),anel(t,g,d),tint(c,u(.94,1.05)))


def cranio():
    # Secções do focinho, da testa e da caixa craniana.
    perfil=[(336,188,226,6,7),(343,186,231,14,11),(360,173,242,16,13),
            (369,160,251,18,19),(382,143,259,27,26),(393,132,266,32,31),
            (404,129,263,27,25),(416,130,257,19,15)]
    ant=[]
    for x,y,z,r,h in perfil:
        f=[]
        for i in range(16):
            a=tau*i/16
            f.append((x,y+.8*z+.6*r*cos(a),z+h*sin(a)))
        if ant:
            for i in range(16):
                c=mix(calcario,verdete,.65+.26*sin(x*.16+i*.34))
                quad(ant[i-1],ant[i],f[i],f[i-1],tint(c,u(.91,1.09)))
        else:
            for i in range(16):tri(f[i-1],f[i],p(x-2,y,z),verdete)
        ant=f
    # Arcadas zigomáticas e suturas sagitais.
    for d in (-1,1):
        pts=[(x,y+z*.8+r*.51*d,z+.25*h,3.4) for x,y,z,r,h in perfil[1:-1]]
        osso_longo(pts,0x92a05d)
    osso_longo([(341,359,227,6),(342,362,209,3.3),(353,364,188,3.9),
                (367,370,168,7.5),(376,365,161,7),(387,357,169,6.7),
                (404,345,224,9),(407,344,249,11)],0x868952)
    osso_longo([(362,353,222,6),(364,357,190,5),(368,364,170,5)],calcario)
    for j in range(9):
        x=341+6.18*j
        y=195-3.97*j
        z=244+3.14*j
        a=p(x,y,z)
        h=22 if j in (1,6) else u(10,16)
        beam(a,(x-1,a[1],z-h),3.97,0xf8dc99,8,.35)
    for j in range(4):
        x=355+7.4*j
        beam((x,366,181),(x-1,366,191),2.7,calcario,7,.3)
    cavidade(392,130,302,10,14,-.36)
    cavidade(371,159,278,6,9,.47)
    cavidade(347,185,257,4.3,6.1,.34)
    for x,y,z,r in [(357,172,255,1.9),(362,169,260,1.22),(365,166,265,1.33),
                    (399,143,297,1.58),(404,141,295,1.2)]:
        ball(*p(x,y,z),r,r*.61,r,medula,7,3)


def portal():
    for x,y in [(386,328),(536,344)]:
        shadow(x,y,.45,33,24,.6)
        for z,r,h,c in [(0,18,72,ardosia),(62,14,73,0x555950),(127,12,68,0x70634a),
                        (186,17,46,0x646848),(221,20,18,verdete)]:
            cylinder(x,y,z,r,h,c,9,r*.87)
            ring(x,y,z+h-2,r*.93,r*.12,medula,10)
        for j in range(5):
            a=j*tau/5
            beam((x,y,40),(x+28*cos(a),y+18*sin(a),-.5),9,ardosia,7,2)
        for j in range(9):grass(x+u(-18,18),y+u(0,9),u(1.2,1.8),.81)
    for j in range(6):
        x=409+22*j
        a=(x,331,257-7*sin(pi*j/6))
        b=(x+22,331,257-7*sin(pi*(j+1)/6))
        beam(a,b,15,medula,13)
        for v,w,r,t,c in [(0,.28,23,18,osso),(.28,.68,18,17,calcario),(.68,.92,17,22,verdete)]:
            beam(entre(a,b,v),entre(a,b,w),r,c,11,t)
        x,y,z=entre(a,b,.56)
        ball(x,y,z,13,17,16,0x879450,11,6)
        beam((x,y+9,z),(x+2,y+10,z+25),9,0xa2ae67,9,2)
        for d in (-1,1):
            beam((x,y,z),(x+d*5,y+15,z-16),6.4,verdete,8,2.8)
    cranio()
    # Grinaldas presas à lateral da estrutura deixam o centro livre.
    for x in (376,522,542):
        for k in range(2):
            a=(x+u(-2,2),350,226)
            for j in range(int(u(7,17))):
                b=(a[0]+u(-3,3),a[1]+u(-1.5,1.5),a[2]-7)
                beam(a,b,1.3,0x4b683b,5)
                t=1 if j%2 else -1
                tri(a,(b[0]+t*6,b[1]+3,b[2]-5),b,pick([0x699139,0x92a643,0x466143]))
                a=b


def vale():
    terra(640,768,[[(466,-10,39),(454,322,56),(421,469,82),
                   (331,587,144),(166,657,78)],[(367,648,80),(647,608,55)]])
    escarpa([(-26,631,375),(45,590,347),(94,475,299),(228,461,310),
             (307,432,275),(365,378,251),(379,307,231),(392,167,198),(398,-9,159)],-492,4)
    escarpa([(522,-18,197),(534,169,186),(535,313,224),(542,414,271),
             (581,498,239),(702,566,238)],332,-3)
    escarpa([(377,49,144),(421,34,187),(499,34,147),(585,59,192)],-6,-162)
    portal()
    for x,y,z,r in [(178,469,86,51),(223,466,134,33),(277,448,93,36),
                    (578,430,117,44),(612,468,51,31),(41,561,115,37)]:
        roda(x,y,z,r,14,patina if x==178 else 0xac7245)
    for j in range(3):
        x=40-j*13
        cano([(x,575,0),(x+5,574,105),(x+24,529,134),(x+31,471,139)],6.5)
    cano([(570,469,0),(566,468,81),(536,425,156),(587,359,217)],9)
    cano([(292,438,0),(289,437,104),(318,426,117),(349,396,152),(283,328,202)],7)
    cano([(108,488,1),(111,488,30),(123,483,36),(156,484,28),(171,481,36),(171,465,42)],5)
    for x,y,s in [(291,481,.78),(222,537,.59),(355,552,.73),(433,288,.64),(83,617,1.2),
                  (370,692,1.22),(52,666,1.16),(478,448,.72),(583,540,1.25)]:
        capim(x,y,s)
    for _ in range(347):
        x=u(-21,686)
        y=u(786 if 168<x<544 else 739,805)
        capim(x,y,u(.72,1.63),0,pick([musgo,0x6e973d,0x416941,0xa4b44e]))
    salvar("antigo8",640,768)


if __name__=="__main__":
    vale()

