"""ICSA02, corredor dos circuitos. Gerar com python -B pc/santuario2.py.

As saliências alternadas seguem o estreitamento da pista. A galeria
lateral à direita, entre os dois capacitores, inclui a passagem 53.
"""
from santuario import *


def terminal(x,y,s):
    # Capacitor de cristal sobre um soquete com oito terminais de cobre.
    shadow(x,y,5,29*s,16*s,.38)
    for a,r,h,c in [(0,26,4,ferro),(4,24,3,ouro),(7,18,30,placa),(37,18,4,prata),
                    (41,15,2,gelo),(43,5,3,turquesa)]:
        cylinder(x,y,4+a*s,r*s,h*s,c,14)
    for i in range(8):
        a=tau*i/8
        b=(x+19*s*cos(a),y+11.4*s*sin(a))
        beam((*b,4+33*s),(*b,4+11*s),1.13*s,prata)
        k=(x+34*s*cos(a),y+20*s*sin(a))
        beam((*b,4+6*s),(*k,5),1.38*s,ouro,6)
        cylinder(*k,4.14,2.54*s,1,mel,9)


def corredor():
    laje(ret(-14,-37,553,928),0x344765,-98,0,borda=False,passo=32)
    laje(ret(-14,-37,553,853),0x5e83ae,-3,82,1.12)
    q=[(157,46),(367,64),(358,461),(507,476),(504,556),(342,556),
       (333,668),(279,658),(260,863),(56,852),(94,634),(36,634),(125,204)]
    via(q,c=0x355482)
    # Módulos laterais de alta densidade e trilha contínua sob o corredor.
    for q1 in [[(-5,38),(153,53),(82,405),(-21,405)],
               [(369,72),(548,59),(535,458),(370,453)],
               [(-10,489),(52,506),(8,817),(-21,812)],
               [(358,571),(544,585),(540,911),(285,890),(291,672),(352,676)]]:
        laje(q1,lago,4,12,.88)
    for q1,h in [
        ([(127,189),(202,189),(202,213),(127,212)],24),
        ([(289,194),(363,195),(364,219),(289,215)],24),
        ([(82,382),(138,388),(121,433),(60,432)],39),
        ([(294,405),(378,406),(374,465),(286,456)],40),
        ([(281,705),(425,716),(446,875),(269,861)],47),
        ([(-15,671),(83,677),(50,794),(-12,783)],38)]:
        laje(q1,0x80afd5,h,h+7,.78)
        x,y=q1[0]
        for j in range(3):
            a,b=entre(q1[0],q1[1],.64+.072*j)
            z=h-5
            beam((a,b,z),(a,b,21),1,prata)
    for x,y,s in [(386,429,.92),(34,685,.96),(83,141,.64),(441,163,.78)]:terminal(x,y,s)
    for x,y,z,w,h in [(420,615,4,57,33),(486,796,4,64,42),(347,762,47,77,69),
                        (438,323,4,64,54),(41,282,4,43,47),(32,766,38,31,18)]:
        chip(x,y,z,w,h)
    for x,y,s in [(21,209,.72),(458,267,.96),(480,179,.8),(32,553,.92),
                  (36,822,.79),(483,748,1.08),(387,837,.92)]:
        geodo(x,y,4,s)
    # Portão setentrional, escadaria sul e degraus laterais.
    with reflexo(0,placa,108):arco(261,54,29)
    for x in (192,325):farol(x,46,.69)
    for j in range(6):
        x=151-2*j; y=863+5*j
        box(x,y,-9*j-4,109,5,9,ferro,.09)
        box(x,y,-9*j,108,5.4,1,bruma,.09)
    for j in range(9):
        x=496+6*j
        box(x,513,1+j*4,6.1,61,4,lago)
        box(x,513,3+j*4,5.94,62,.9,bruma)
    for x,y in [(153,822),(257,72),(471,512)]:
        anel(x,y,.72,19,1.63,mel)
        for j in (-1,1):disco(x+j*19,y,.85,3,1.9,neve,9)
    for y in range(131,811,72):
        x=271-.13*y
        floco(x,y,7,aura)
    salvar("santuario2",512,896)


if __name__=="__main__":
    corredor()

