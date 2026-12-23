"""BETL02, coliseu dos insetos. Gerar com python -B pc/besouro2.py.

As entradas iluminadas da esquerda e direita são as academias. Os eventos
51 e 81 ficam sob a placa central e à frente do balcão de inscrição.
"""
from besouro1 import *
from loja2 import escuro,porca,tubo

rubro=0xbd2927
carmim=0x8b202f
lima=0xdcf856
luz=0xffed81


def letreiro():
    # Letras tubulares modeladas sobre o arco da antiga arena.
    formas={
        "C":[[(.95,.9),(.76,1),(.25,1),(0,.75),(0,.19),(.23,0),(.8,0),(1,.17)]],
        "O":[[(.72,0),(.3,0),(0,.19),(0,.8),(.25,1),(.79,1),(1,.82),(1,.23),(.72,0)]],
        "L":[[(0,1),(0,0),(1,0)]],
        "I":[[(.5,1),(.5,0)],[(.14,1),(.86,1)],[(.14,0),(.86,0)]],
        "S":[[(1,.89),(.74,1),(.2,1),(0,.78),(.19,.58),(.8,.42),(1,.2),(.76,0),(.15,0),(0,.12)]],
        "E":[[(1,1),(0,1),(0,0),(1,0)],[(0,.5),(.76,.5)]],
        "U":[[(0,1),(0,.21),(.28,0),(.73,0),(1,.2),(1,1)]]}
    def v(x,z,d):
        return 438+x,278+d,101+z+19*cos(x*.014)
    for i in range(20):
        a=-102+10.2*i; b=a+10.2
        quad(v(a,0,0),v(b,0,0),v(b,58,0),v(a,58,0),escuro)
        for z in [0,58]:
            beam(v(a,z,0),v(b,z,0),3.3,ouro)
            beam(v(a,z,2),v(b,z,2),1.95,lima)
        if i%2==0:
            for z in [6,52]:ball(*v(a+5,z,2),1.7,1.26,1.8,mel)
    for d in (-1,1):
        x=102*d
        beam(v(x,0,0),v(x,58,0),3,lima)
        cylinder(438+x,273,0,5.6,140,rubro,10)
        for z in (6,11,88,98,147):
            cylinder(438+x,273,z,7,3.3,ouro,10)
        ball(438+x,273,155,7.4,4.7,7.4,mel)
        shadow(438+x,273,.39,14,6,.43)
    for i,letra in enumerate("COLISEU"):
        for linha in formas[letra]:
            for r,c,d in [(3.92,0xdc232e,3),(1.63,0xffc453,6)]:
                pts=[v((i-3)*26.5-8.2+16.4*a,14+30*b,d) for a,b in linha]
                tubo(pts,r,c)
                for t in (pts[0],pts[-1]):ball(*t,r,r*.64,r,c,8,4)
    # Emblema de besouro no topo do arco.
    ball(438,278,207,14.6,9,17,ferro)
    for d in (-1,1):
        ball(438+d*7.1,284,204,6.7,5,12.71,0x57b197)
        tubo([(438+d*5,284,214),(438+d*11,284,228),(438+d*5,284,235)],2.71,ouro)
        ball(438+d*3.6,288,218,1.86,1.22,1.97,aceso)
        for j in range(3):
            beam((438+d*8,284,212-7*j),(438+d*19,283,219-14*j),1.95,ouro)


def inscricao():
    # Monitor, esquema de disputa, folhas afixadas, caderno e sineta.
    for x in [568,642]:
        box(x,262,80,8,8,171,bronze)
        for z in (8,83,153):box(x,262,z,10,10,5,ouro)
    box(605,258,121,106,22,93,casca)
    box(605,271,122,99,6,82,ferro)
    box(605,275,125,92,4,65,0x172f42)
    for j in range(14):
        box(605,277.31,95+j*4.5,90,.2,.56,0x2c5856)
    for d in (-1,1):
        for i in range(4):
            z=105+13*i
            box(605+34*d,277.7,z,14,.4,4.8,0x61e3b7 if d<0 else 0xff9952)
            box(605+d*23,277.7,z,8,.4,1.4,estanho)
        for i in range(2):
            z=111.5+i*26
            box(605+19*d,278,z,1.2,.5,14,estanho)
            box(605+14*d,278,z,10,.5,1.3,estanho)
        box(605+9*d,278,124,1.28,.5,27,estanho)
        for z in (86,151):
            for x in (559,651):porca(x,275,z,1.36)
    ball(605,279,124,6.8,2.7,6.8,mel)
    box(563,281,52,101,6,52,bronze)
    for j,c in enumerate([0xf8d984,0xf3ead0,0xadd5c4]):
        x=534+28*j; z=58-4*(j%2)
        box(x,285,z,19,.6,23,c)
        porca(x,285.7,z+9,.91,rubro)
        for i in range(4):box(x,285.5,z+4-4*i,12,.6,.89,0x927255)
    box(536,303,14,98,35,28,casca)
    for j in range(5):
        box(536,289.6+7*j,30,107,6.9,4,tint(cedro,u(.82,1.08)))
    for d in (-1,1):
        box(536+44*d,320,15,5,4,29,ouro)
    box(536,322,16,73,2,25,carmim)
    for z in [5,26]:box(536,323,z,72,1.7,1.9,mel)
    for x in [511,561]:
        porca(x,323,15,3.3,ouro)
    # Livro aberto sobre o pano vermelho.
    box(536,324,16,21,2,13,ferro)
    for d in (-1,1):
        box(536+4.9*d,326,16,9,1.1,11,marfim)
        for z in (14,17,19):box(536+4.9*d,326.8,z,6,.6,.62,cedro)
    box(511,308,33,25,13,2,aceso,.19)
    for j in range(3):box(510,304+j*3,34.29,13,.64,.55,ferro,.19)
    box(537,301,33,17,15,2,0x539378,-.13)
    cylinder(571,309,32,7,2,ferro)
    ball(571,309,35,5,3.2,4.7,ouro)
    ball(571,309,40,1.7,1.2,1.7,mel)
    shadow(536,308,.14,74,29,.47)


def coliseu():
    inicio(106)
    def cor(x,y):
        d=min(hypot(x-438,y-334),abs(y-405)+max(0,abs(x-448)-317))
        return mix(tapete(x,y),0xc4db5d,.56-d/167)
    campo([(-10,-8),(911,-8),(911,528),(-10,528)],cor,
          pasto=lambda x,y: y>370 and not (y>468 and 346<x<553))
    for x,y,s in [(197,104,1.71),(274,125,1.65),(633,121,1.81),(712,127,1.89)]:
        tree(x,y,s,.75)
    gigante(95,335,132,487,(71,149))
    gigante(438,258,167,369,(65,143))
    gigante(779,322,134,456,(72,149))
    for x,y,s in [(163,272,1.32),(232,218,1.74),(653,133,1.16),(706,111,1.3),
                  (157,143,1.42),(339,96,1.7),(532,116,1.76),(882,242,1.58)]:
        bush(x,y,s,.96,132)
        cipo(x,y+14,135,8,s*.74)
    letreiro()
    inscricao()
    for x,y,s in [(201,333,1.15),(254,303,1.24),(285,273,.94),(641,303,.88),
                  (683,325,.66),(871,331,.77),(21,488,1.21),(859,503,1.33)]:
        bush(x,y,s,.83)
        folhagem(x,y,7,s,0x589544)
    moitas([(18,317),(318,267),(662,315),(234,334),(887,324)],.65)
    salvar("besouro2",896,512)


if __name__=="__main__":
    coliseu()

