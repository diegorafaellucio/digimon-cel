"""KODA06, espinha fossilizada. Gerar com python -B pc/antigo6.py.

O arco de vértebras acompanha a borda da clareira. Sua parte mais alta
passa acima do ponto de encontro com Saberdramon em (384, 138).
"""
from math import sin,cos,tau,hypot
from random import Random
from antigo4 import terra,escarpa,cano,capim,roda,patina,ardosia,osso,medula,musgo
from antigo5 import osso_longo
from canion2 import p,entre
from loja2 import salvar,bronze,ferro,ouro,mix
from scene import ball,beam,quad,shadow,tint,cylinder,ring
from savana5 import pedra

rng=Random(8506)
u,pick=rng.uniform,rng.choice


def vertebras():
    # Centro de cada vértebra em projeção, elevação sobre o chão e raio.
    guias=[(111,182,13,6),(132,146,33,10),(194,114,77,13),
           (285,77,128,16),(354,46,162,19),(414,47,166,21),
           (475,66,178,24),(539,101,185,27),(582,138,188,28),
           (605,218,147,31),(567,287,112,32),(551,320,94,32),
           (595,356,74,36),(684,402,48,44)]
    pontos=[]
    for a,b in zip(guias,guias[1:]):
        n=max(1,round(hypot(a[0]-b[0],a[1]-b[1])/(.85*(a[3]+b[3]))))
        for j in range(n):pontos.append(entre(a,b,j/n))
    pontos.append(guias[-1])
    for i,(a,b) in enumerate(zip(pontos,pontos[1:])):
        x,y,h,r=a
        l=p(x,y,h); d=p(*b[:3])
        c=mix(0x91654b,0xd4a373,u(.17,.84))
        beam(l,d,r*.68,medula,13,b[3]*.68)
        # Articulações com dois rebordos claros, cavidades e processo inferior.
        for t,s,w,k,f in [(.02,.22,1,.79,1.11),(.22,.68,.79,.76,.93),
                          (.68,.85,.76,1,1),(.85,.93,1,.98,1.18)]:
            beam(entre(l,d,t),entre(l,d,s),w*r,tint(c,f),11,r*k)
        m=entre(l,d,.47)
        ball(*m,r*.74,r*.61,r*.87,c)
        for j in (-1,1):
            q=(m[0]+r*.42*j,m[1]+r*.38,m[2]-r*.34)
            beam(m,q,r*.46,tint(c,.77),9,r*.39)
            ball(*q,r*.39,r*.18,r*.37,c)
        beam(m,(m[0]-r*.13,m[1]+r*.11,m[2]-r*1.13),r*.33,tint(c,.86),7,r*.11)
        # Altas cristas de osso lascado do lado mais próximo da câmera.
        w=1.61 if r<22 else u(2.25,3.35)
        topo=(m[0]+r*u(-.42,.42),m[1]+r*.13,m[2]+w*r)
        osso_longo([(*m,r*.69),(*entre(m,topo,.44),r*.54),
                    (*entre(m,topo,.89),r*.31),(*topo,r*.16)],tint(c,1.11))
        if i>1:
            ponta=(m[0]-.92*r,m[1]-.3*r,m[2]+r*w*.79)
            beam(m,ponta,r*.51,c,8,r*.09)


def clareira():
    terra(640,640,[[(560,482,68),(353,318,117),(348,169,112)],
                   [(131,188,53),(366,193,111),(508,207,54)],
                   [(174,499,69),(277,351,93)]])
    escarpa([(-17,187,228),(116,147,167),(224,94,148),(341,68,129),
             (448,82,139),(543,130,165),(667,172,249)],-4,-187)
    escarpa([(13,185,187),(54,237,169),(109,323,173),(166,349,129),
             (76,419,112),(25,478,66),(-33,527,56)],-228,41)
    escarpa([(690,120,153),(610,240,143),(539,320,93),(562,380,77),
             (676,456,65)],192,56)
    for x,y,z,r in [(104,152,56,36),(95,154,112,23),(442,90,83,22),
                    (37,258,111,32),(609,284,71,32),(128,353,48,26)]:
        roda(x,y,z,r,12,patina)
    cano([(94,139,3),(103,137,57),(139,123,77),(211,107,104),(275,85,106),(301,57,107)],6)
    cano([(369,66,27),(379,74,91),(436,86,95),(459,92,14)],8)
    cano([(61,380,3),(101,406,28),(129,403,33),(164,366,39),(163,340,85)],5.3)
    for x,y in [(158,347),(176,337)]:
        cylinder(x,y,.1,4.5,69,ferro,9)
        for z in (2,55,67):
            cylinder(x,y,z,7.7,4,bronze,10)
            ring(x,y,z+3.6,7,.91,ouro,10)
    for x,y,r,d,h in [(85,394,33,24,42),(120,393,28,17,29),(45,472,30,25,43)]:
        pedra(x,y,0,r,d,h,ardosia)
        pedra(x,y,h*.74,r*.76,d*.84,.33*h,musgo)
    vertebras()
    for x,y,s in [(129,207,.68),(178,382,.64),(266,331,.54),(382,260,.73),
                  (99,406,.72),(521,194,.68),(195,459,.56),(83,356,1.14)]:
        capim(x,y,s)
    for _ in range(570):
        x=u(-15,687)
        y=u(max(462,min(574,614-.30*x),568+.71*(x-490)),705)
        if y<689:capim(x,y,u(.9,2.03),0,pick([0x648530,musgo,0x3b6542,0xb1be47]))
    salvar("antigo6",640,640)


if __name__=="__main__":
    clareira()

