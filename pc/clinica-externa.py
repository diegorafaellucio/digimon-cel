"""Fachada da clínica de Centarumon em TWNB01, na posição de TWNB04.

Gerar com python -B pc/clinica-externa.py. A variante acrescenta somente
a clínica. Os triângulos e as sombras da praça original são preservados.
"""
from math import sin, cos, pi, tau
from pathlib import Path
import struct
import sys

PC=Path(__file__).resolve().parent
MAPAS=PC/'recursos'/'mapas'
sys.path.insert(0,str(PC.parent/'src'/'maps'))
import scene
from scene import ball, beam, box, cylinder, quad, ring, shadow, tint, tri

# Eixo u aponta para a saída da porta, v para o sul da praça.
# Bloco principal -145..0, -80..164 e cilindros 0..23, 80..164.
A=.30
C,S=cos(A),sin(A)
marfim=0xffe7ad
jade=0x168c6b
verde=0x3dbb65
cobre=0xb36034
latao=0xd89245
ouro=0xffcc66
ferro=0x374859
escuro=0x223347
azul=0x627681


def p(u,v,z):
    return 200+u*C-v*S,449+.60*(u*S+v*C),z


def bloco(u,v,z,w,d,h,c):
    box(*p(u,v,z),w,.60*d,h,c,A)


def cilindro(u,v,z,r,h,c,n=12,t=None):
    cylinder(*p(u,v,z),r,h,c,n,t)


def aro(u,v,z,r,t,c):
    ring(*p(u,v,z),r,t,c,16)


def placa(u,v,z,w,d,h,r,c):
    # Cantos arredondados com chanfro no topo, como uma caixa esmaltada.
    antes=None
    bisel=min(h*.34,1.65)
    for altura,dr in [(z,0),(z+h-bisel,0),(z+h,-bisel)]:
        pontos=[]
        for i in range(4):
            x=u+(1 if i in (0,3) else -1)*(w/2-r)
            y=v+(1 if i<2 else -1)*(d/2-r)
            for j in range(6):
                a=(i+j*.2)*pi/2
                pontos.append(p(x+(r+dr)*cos(a),y+(r+dr)*sin(a),altura))
        if antes:
            for i in range(len(pontos)):
                quad(antes[i-1],antes[i],pontos[i],pontos[i-1],
                     c if dr==0 else tint(c,1.07))
        antes=pontos
    for i in range(len(pontos)):
        tri(p(u,v,z+h),pontos[i-1],pontos[i],c)


def cruz(u,v,z,l,c,h=.51):
    bloco(u,v,z,l,l*.36,h,c)
    bloco(u,v-l*.34,z,l*.36,l*.32,h,c)
    bloco(u,v+l*.34,z,l*.36,l*.32,h,c)


def tubo(pontos,r,c):
    for a,b in zip(pontos,pontos[1:]):
        beam(p(*a),p(*b),r,c,10)
    for q in pontos[1:-1]:
        ball(*p(*q),r,r*.6,r,c,10,6)


def corpo():
    # A altura da cobertura embute as copas que já existem dentro da base.
    sombra=p(-72,42,.6)
    shadow(*sombra,125,101,.41)
    for z,w,d,h,r,c in [(0,145,244,12,8,escuro),(12,145,244,5,9,latao),
                        (17,144,243,9,9,ferro),(26,142,241,107,8,0xb3bbab),
                        (133,145,244,6,9,cobre),(139,143,242,15,9,jade),
                        (154,147,246,7,10,ferro),(161,152,251,4,11,latao),
                        (165,153,252,8,11,0xffe1a7),(173,149,248,5,11,0xa5a890),
                        (178,146,245,3,10,0xe2d4ac)]:
        placa(-72.5,42,z,w,d,h,r,c)
    for u in (-138,-113,-25,-7):
        bloco(u,163,80,5.4,3,107,ferro)
        for z in (33,126):
            bloco(u,165,z,5,1.6,4,latao)
    for z in (45,122):
        bloco(-72.5,163,z,127,1.6,1.8,azul)
    for u in (-118,-89,-60,-31):
        bloco(u,162.8,146,25,1.1,2,0xa8dfa7)
    for v in (-66,65,151):
        bloco(-1.1,v,78,3.7,4,111,ferro)
    for u in (-109,-10):
        bloco(u,165,69,5,4,8,cobre)
    # Vidros quentes, caixilho industrial e venezianas em baixo da moldura.
    for u in (-94,-69,-44):
        bloco(u,164,98,23,4,33,ferro)
        bloco(u,166,98,20,2,29,0xffc769)
        bloco(u,167,103,17,.8,17,0xffe699)
        bloco(u,168,98,2,1,30,cobre)
        bloco(u,168,102,21,1,1.9,cobre)
        bloco(u,166,81,25,6,3,latao)
    for j in range(5):
        bloco(-32,163.1,48+4*j,28,3,2,ferro)
        bloco(-32,164.8,49+4*j,28,1,.59,0xe4d5b5)


def teto():
    # Símbolo verde do estojo. Uma moldura de latão o separa do esmalte.
    for z,r,c in [(181.4,45,0xae9559),(181.96,42,marfim),
                  (182.54,38,jade),(183.10,33,verde)]:
        cruz(-32,21,z,r,c,.64)
    for v in (-65,150):
        for u in (-131,-72,-14):
            cilindro(u,v,181,2.28,1.15,latao,8)
            bloco(u,v,182.23,2.8,.51,.38,ferro)
    # Frisos, fechos e tampa de inspeção.
    for u in (-138,-7):
        bloco(u,40,181.18,1.24,199,.48,0xbdb496)
    for v in (-71,155):
        bloco(-72,v,181.18,108,1.18,.48,0xbdb496)
    for v in (-61,-55,-49):
        bloco(-94,v,181.24,33,2.32,.54,0x81877c)
    for u in (-124,-24):
        bloco(u,166,176,20,9,6,ferro)
        bloco(u,161,181.8,15,13,3,latao)
        bloco(u,164,184,12,3,1.88,ouro)
        bloco(u,169,167,13,4,14,cobre)
        bloco(u,172,165,9,2,4,ouro)
    # Alça articulada sobre a caixa de primeiros socorros.
    for v in (-7,83):
        placa(-82,v,181,22,15,2,4,0x84785b)
        for u in (-89,-75):
            cilindro(u,v,183,1.29,.99,ouro,8)
        cilindro(-82,v,183,5.24,4.36,cobre)
        aro(-82,v,187.5,4.4,1.19,ouro)
    tubo([(-82,-7,187),(-82,-7,198),(-86,-3,203),
          (-86,79,203),(-82,83,198),(-82,83,187)],3,azul)
    tubo([(-86,8,203),(-86,68,203)],4.53,ferro)
    for i in range(11):
        v=9+i*5.7
        tubo([(-86,v,203),(-86,v+1.35,203)],4.88,latao if i in (0,10) else 0x55656a)


def acesso():
    # Soleira no centro da fachada leste. O tapete deve ficar abaixo dos pés.
    for u,v,z,w,d,h,c in [(1,0,53,4,79,106,ferro),(3,0,50,2,68,99,latao),
                          (5,0,48,1.6,62,95,0x112436),(6,0,45,1.2,55,87,0x142523)]:
        bloco(u,v,z,w,d,h,c)
    for v in (-33,33):
        bloco(6,v,50,6,4,96,azul)
        bloco(9,v,51,2,1.4,76,0x73ffbe)
        for z in [9,91]:
            bloco(7,v,z,8,7,5,latao)
    for z,r,c in [(.72,49,ferro),(1.10,45,marfim),(1.42,42,jade)]:
        bloco(30,0,z,r,r+12,.54,c)
    cruz(30,0,1.94,32,verde,.54)
    cruz(30,0,2.33,26,0xc6f779,.42)
    for j in range(3):
        for v in (-22,22):
            bloco(15+j*5,v,1.81,2.36,4,.46,0xbcd571)
    # Marquise com friso dourado e lâmpadas voltadas para a entrada.
    for v in [-36,36]:
        tubo([(0,v,78),(33,v,105)],2.34,cobre)
        tubo([(0,v,106),(38,v,106)],3,ferro)
        cilindro(28,v,96,3.18,7,0xffef97,10)
        cilindro(28,v,102,4,3,cobre,10)
    for z,w,d,h,c in [(105,51,91,4,ferro),(109,53,93,3,latao),
                      (112,52,91,3,marfim),(115,48,87,1.14,0x76b48c)]:
        placa(24,0,z,w,d,h,6,c)
    cruz(22,0,116.6,24,marfim,.59)
    for v in (-32,32):
        bloco(24,v,116.8,43,1.38,.61,0xa3d5aa)


def equipamentos():
    for u in (-106,-61):
        # Saída curva em bronze, com abraçadeiras e junta na parede.
        tubo([(u,160,67),(u,179,67)],10.18,ferro)
        tubo([(u,165,67),(u,169,67)],11.31,latao)
        tubo([(u,179,67),(u,184,64),(u,188,56),(u,188,0)],6.84,0xcb6424)
        for z in (5,13,45,51):
            cilindro(u,188,z,7.91,3.44,ouro if z==45 else cobre,12)
    for i,v in enumerate((96,123,150)):
        x=12
        shadow(*p(x,v,.41),14,8,.48)
        for z,r,h,c,r2 in [(0,10,8,ferro,10),(8,9,65,0x14705f,9),
                           (73,9,7,0x239c66,5),(80,5,4,latao,5),
                           (84,2.8,5,ouro,2.8)]:
            cilindro(x,v,z,r,h,c,12,r2)
        for z in (10,64):
            aro(x,v,z,9.03,1.43,ferro)
        bloco(x,v,89,12,3,2.4,cobre)
        aro(x,v,90,5.88,1.07,ouro)
        bloco(x+2.46,v+8.07,47,3,1.32,14,0xefffd7)
        bloco(x+2.46,v+8.19,47,10,1.42,3.2,0xefffd7)
        tubo([(x,v,85),(x-7,v-3,91),(-2,v-3,100)],1.28,ferro)


corpo()
teto()
acesso()
equipamentos()

# O binário DWC2 armazena todas as faces antes da lista de sombras.
original=(MAPAS/'hub.mesh').read_bytes()
tag,w,h,n,s=struct.unpack_from('<4s4I',original)
assert (tag,w,h)==(b'DWC2',768,640) and len(original)==20+40*n+24*s
faces,sombras=scene._faces,scene._shadows
corte=20+40*n
nf,ns=n+len(faces)//40,s+len(sombras)//24
assert nf<=500000 and ns<=30000
saida=struct.pack('<4s4I',tag,w,h,nf,ns)+original[20:corte]+faces+original[corte:]+sombras
(MAPAS/'praca-clinica.mesh').write_bytes(saida)
print(f'Praça com clínica {w}x{h}, {nf} faces e {ns} sombras')

