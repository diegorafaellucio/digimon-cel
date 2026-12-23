"""TWNB03/04 • restaurante-fogão da praça de File City.

Apenas o edifício e seus acessórios, para combinar com as variantes
da praça. Gerar com python -B pc/restaurante-externa.py.
"""
from math import sin,cos,tau,pi
from pathlib import Path
import sys

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/'src'/'maps'))
from loja2 import scene,salvar,mix
from scene import tri,quad,beam,box,ball,cylinder,ring,tint,shadow

a=.626
C,S=cos(a),sin(a)
carvao=0x1b2334
ferro=0x324252
aco=0x5a7788
aluminio=0x94adba
prata=0xd7e6e1
gelo=0xe8f5e9
louca=0xffefce
creme=0xf5ddab
bambu=0xf29b32
luz=0xffdf6b
brasa=0xd93424
jade=0x196352
musgo=0x20744b
verde=0x389c53
folha=0x70be51
lima=0xb0de54
agua=0x39c9ae
neon=0xbcfff2
noite=0x142546
gas=0x39d9fa
tomate=0xec4233


def p(u,v,z):
    return 597.871+u*C-v*S,161.151+.6*(u*S+v*C),z


def bloco(u,v,z,w,d,h,c,t=0):
    box(*p(u,v,z),w,d*.6,h,c,a+t)


def haste(q,r,d,c,n=10,t=None):
    beam(p(*q),p(*r),d,c,n,t)


def disco(u,v,z,r,d,c,n=24):
    haste((u,v,z),(u,v+d,z),r,c,n)


def aro(u,v,z,r,d,c,n=24):
    ring(*p(u,v,z),r,d,c,n)


def prato(u,v,z,r,h,c,n=24,t=None):
    cylinder(*p(u,v,z),r,h,c,n,t)


def curva(pts,r,c,n=9):
    for a,b in zip(pts,pts[1:]):haste(a,b,r,c,n)
    for q in pts[1:-1]:ball(*p(*q),r,.6*r,r,c,n,5)


def porca(x,y,z,r=1.77,direita=False):
    def m(t):return (x+t,y,z) if direita else (x,y+t,z)
    haste(m(0),m(.72),r*1.22,ferro)
    haste(m(.72),m(1.83),r,prata,6)
    o=m(1.92)
    bloco(*o,.37 if direita else r*1.15,r*1.15 if direita else .37,.46,ferro)


def estrutura():
    # Carcaça branca do fogão. O centro está recuado sob a chapa de vidro.
    shadow(*p(0,-52,.52),139,72,.52)
    bloco(0,-119,48,232,129,96,carvao)
    bloco(0,-98,111,234,175,53,verde)
    bloco(0,-96,137,232,173,4,0x4da64d)
    bloco(0,-88,140,216,136,3,musgo)
    bloco(0,-88,141.6,211,132,1.12,0x58b859)
    for t in (-1,1):
        x=90*t
        bloco(x,-92,43,52,164,85,aluminio)
        bloco(x,-89,52,53,160,69,gelo)
        bloco(x,-88,8,49,157,16,ferro)
        bloco(x,-9.51,50,52,2.25,68,louca)
        bloco(x,-8.38,19,51,1.26,2.52,creme)
        bloco(x,-82,16,53,151,3,aco)
        bloco(x,-95,1.11,47,146,2.41,carvao)
        for y in (-23,-151):
            prato(x,y,.03,13,5.6,carvao,12)
        for y in (-19,-56,-99,-146):
            bloco(t*116.45,y,43,1.41,1.08,62,aluminio)
            for z in (20.18,78.28,104.91):porca(t*116.8,y,z,2.61,True)
        # Dobradiças, tampas e botões de pressão.
        for u in (-20,20):
            for z in (24,76):porca(x+u,-8.3,z,1.38)
        botao(x)
    # Entrada larga com estrado de ferro e profundidade visível.
    bloco(0,-54,43,128,2.61,85,0x132135)
    for i in range(12):
        bloco(0,-52+4*i,1.36,127,3.84,.58,tint(ferro,.65+.071*i))
    for t in (-1,1):
        bloco(t*65,-34,47,2.8,49,77,ferro)
        for j in range(6):
            bloco(t*63.67,-47+5.57*j,47,1.34,2,72,aco)
    # Mangueira trançada de gás e união lateral de bronze.
    curva([(115,-48,31),(123,-48,31),(134,-48,31),(139,-52,31),(139,-125,31)],5.74,0xb7702f)
    for x in (119,126):
        haste((x,-48,31),(x+5,-48,31),8.41,aco,6)
        haste((x+4,-48,31),(x+5.8,-48,31),7.77,bambu,8)
    for i in range(21):haste((139,-56-i*3.11,31),(139,-57-i*3.11,31),6.1,0xfa9d30,10)
    for i in range(8):bloco(116.74,-83-i*4.1,54,1.82,2.31,17.65,ferro)


def botao(x):
    for v,d,r,c in [(-8.43,1.19,18.6,aluminio),(-7.2,1.26,17.86,prata),
                    (-6,1,15.54,ferro),(-5.1,4,14.2,jade),(-1.17,4,13.91,verde),
                    (2.83,1.12,13.12,folha),(3.96,.77,11.71,verde)]:
        disco(x,v,49,r,d,c)
    haste((x-8,4.01,40),(x+7.8,4.01,58.42),4.13,musgo)
    haste((x-8,7,40),(x+7.8,7,58.42),3.31,folha)
    haste((x-8,7,40),(x-4.8,7,43.93),3.62,lima)
    haste((x+5,9,55),(x+8.95,9,59.79),.87,brasa)
    for i in range(17):
        t=pi*(1.23-i*.091)
        def m(r):return (x+r*cos(t),-7.19,49+r*sin(t))
        haste(m(17.61),m(20.3 if i%4==0 else 19.39),.49,ferro,6)
    for h in (28,71):disco(x,-8,h,1.51,2.2,brasa)
    for k in (0,1,2):
        curva([(x+11+k*3,-7,27),(x+12+k*3,-7,29),(x+11+k*3,-7,31)],.73,brasa,5)


def marquise():
    def bloco(u,v,z,w,d,h,c):
        box(*p(u,.57*v-4.3,z+8.72),w,d*.6*.57,h,c,a)
    # A tampa de vidro aberta funciona como marquise. Dobradiças e
    # puxador mantidos acima das 17 células da entrada.
    for t in (-1,1):
        bloco(63*t,6,94,8.8,47,10,ferro)
        bloco(58*t,7,94,6.86,48,9.9,prata)
        bloco(62*t,7,98.8,10.4,46,1.04,aluminio)
        bloco(63*t,29.33,94,9,2,9.74,aco)
        porca(63*t,13.11,102.72,2.41)
    bloco(0,10,93.44,112,40,8.33,ferro)
    bloco(0,7,97.93,110,32,2.48,gelo)
    bloco(0,6,99.22,102,29,.46,0x334c5b)
    bloco(0,5,99.6,98,26,.44,0x455c68)
    bloco(0,25,94.34,116,12.1,10.33,louca)
    bloco(0,30.52,96,112,2.04,3.31,gelo)
    for j in range(6):bloco(-39+j*16,29,88.86,7,4.6,1.31,luz)
    for t in (-1,1):
        bloco(t*31,22,102,6,7.46,6,ferro)
        porca(t*31,10.52,110.72,1.13)
    bloco(0,22,108.6,76,8.7,11.1,jade)
    bloco(0,23,110.4,74,9,8.56,verde)
    bloco(0,24,114.9,71,6,1.41,folha)


def porta():
    # Estrado de boas-vindas e emblema de tigela fumegante.
    for j,c in enumerate((ferro,bambu,jade,musgo)):
        bloco(0,1,1.49+j*.34,103-4*j,35-j*2,.29,c)
    for t in (-1,1):
        for j in range(3):
            bloco((28+5*j)*t,1,2.75,2.23,11+5*j,.22,folha)
    for z,r,c in [(2.85,14.52,jade),(3.04,13.3,verde),(3.21,11.85,folha)]:
        prato(0,1,z,r,.18,c)
    quad(p(-9,1.04,3.45),p(9,1.04,3.45),p(4.7,7,3.45),p(-4.7,7,3.45),luz)
    bloco(0,8.47,3.56,6.41,1.46,.19,luz)
    for k in (-1,0,1):
        curva([(k*4+sin(i*.73),-7+i*.68,3.73)for i in range(10)],.63,louca,5)


def fogao():
    # Duas bocas de ferro fundido, bandeja de gordura e suportes radiais.
    for j in (0,1):
        u,v=((-21,-36),(66,-48))[j]
        for z,r,h,c in [(142,32,1,jade),(143,30,.6,aco),(143.6,28,.7,aluminio),
                        (144.3,24,.4,ferro),(144.7,14,2,carvao),(146.7,11,1.47,aco)]:
            prato(u,v,z,r,h,c,32)
        aro(u,v,143.7,29,.91,prata)
        aro(u,v,149,26.37,1.68,ferro)
        for i in range(6):
            t=tau*i/6
            def q(r,z):return u+cos(t)*r,v+sin(t)*r,z
            haste(q(28,145),q(26,152),1.83,ferro)
            haste(q(26,152),q(12,152),1.66,carvao)
        for i in range(15):
            t=tau*i/15
            x,y=u+12*cos(t),v+12*sin(t)
            prato(x,y,146.74,1.22,.4,agua if j else carvao,7)
            if j:haste((x,y,147),(x+cos(t),y+sin(t),151.52+i%3),1.66,gas,6,.23)
    # Panela esmaltada e sopa com cenouras, cebolinhas e legumes.
    x,y=66,-48
    for z,r,t,h,c in [(153,32,37,6,ferro),(159,37,38,23,aco),(181,38,39,2,prata),(183,39,37,1.61,gelo)]:
        prato(x,y,z,r,h,c,36,t)
    aro(x,y,164,37.4,1.1,aluminio,32)
    prato(x,y,184.7,36,.33,carvao,36)
    prato(x,y,185.1,34,.24,0xb45824,36)
    for j in range(15):
        t=j*2.4
        r=8+(j%6)*3.82
        ball(*p(x+cos(t)*r,y+sin(t)*r,185.43),4.31,2.6,1.41,(tomate,bambu,folha,creme)[j%4],9,5)
    for t in (-1,1):
        curva([(x+t*36,y-6,174),(x+t*46,y-6,176),(x+t*48,y-3,177),
               (x+t*48,y+3,177),(x+t*46,y+6,176),(x+t*36,y+6,174)],2.31,ferro)


def letreiro():
    # Tubos de luz verde-água sob as bordas arredondadas do painel.
    nomes={
        'R':[[(0,0),(0,1),(.77,1),(1,.84),(1,.63),(.77,.49),(0,.49)],[(.44,.49),(1,0)]],
        'E':[[(1,0),(0,0),(0,1),(1,1)],[(0,.52),(.79,.52)]],
        'S':[[(1,.93),(.81,1),(.22,1),(0,.86),(0,.64),(.21,.52),(.79,.48),(1,.35),(1,.14),(.76,0),(.14,0),(0,.08)]],
        'T':[[(0,1),(1,1)],[(.5,1),(.5,0)]],
        'A':[[(0,0),(.43,1),(.57,1),(1,0)],[(.18,.37),(.82,.37)]],
        'U':[[(0,1),(0,.19),(.2,0),(.8,0),(1,.19),(1,1)]],
        'N':[[(0,0),(0,1),(1,0),(1,1)]]
    }
    bloco(0,-9.55,123,230,4.71,26,musgo)
    for z,c in [(110.72,jade),(136.22,folha),(138.1,lima)]:
        bloco(0,-8.34,z,230,3.53,1.32,c)
    for j,s in enumerate('RESTAURANT'):
        for linha in nomes[s]:
            for d,r,c in [(-6,2.25,jade),(-4.94,1.61,agua),(-3.86,1.08,neon)]:
                curva([(-94+j*19.37+13.6*x,d,115.52+17.34*y)for x,y in linha],r,c,7)
    for t in (-1,1):
        for z in (116,123,131):porca(108*t,-7,z)
    # Piso de latão sob a válvula e folhagem da lateral.
    for i in range(7):
        bloco(136,-12-i*18,1.18,39,17.34,1.44,tint(aco,.95+.09*sin(i)))
        bloco(154,-12-i*18,1.94,1.74,17.34,.51,bambu)
    for i in range(8):
        bloco(161,-12-i*16,1.1,10.56,15.41,1.96,ferro)
        for j in range(4):bloco(161,-17-i*16+j*3.33,2.1,8,1.53,.42,aluminio)


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    estrutura()
    porta()
    marquise()
    fogao()
    letreiro()
    salvar('restaurante-externa',768,640)


if __name__=='__main__':montar()
