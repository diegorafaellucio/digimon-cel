"""ICSA05, salão dos quatro portais. python -B pc/santuario5.py."""
from santuario import *


def salao():
    abismo(768,640)
    # Duas galerias em cruz e escada inferior. A plataforma da direita
    # no fundo, de cor dourada, conduz à câmara da bênção.
    q=[(16,42),(757,42),(756,156),(482,156),(481,238),(769,238),
       (787,369),(469,369),(471,517),(439,517),(439,562),(330,562),
       (330,517),(299,517),(302,369),(-23,369),(-8,238),(290,238),
       (291,156),(5,156)]
    via(q)
    # Bancadas altas e veios prateados no vão entre os dois andares.
    for d in (-1,1):
        x=143 if d<0 else 626
        laje(ret(x-130,186,x+130,220),gelo,4,270,1.27)
        for a in (-1,1):
            geodo(x+a*97,208,4,.59)
        for j in range(3):
            chip(x+52*(j-1),207,4,31,16)
        for y in (41,240):
            faixa((x-131,y),(x+131,y),.73,1.95,neve)
        for j in range(2):
            a=x-64+j*124
            farol(a,32,.72,0)
    laje(ret(-8,-52,777,48),lago,2,210,.84)
    for x in (22,334,438,741):geodo(x,35,2,1.04)
    for x,y,c in [(79,310,0x6bdffa),(707,310,0xe394c1),(106,113,violeta),(666,113,mel)]:
        portal(x,y,29,c)
        for j in range(12):
            a=j*pi/6
            brilho(x+33*cos(a),y+20*sin(a),.89,1.4,c)
    # Escadaria a descer em direção à câmera.
    for j in range(8):
        z=-9*j
        y=564+5*j
        box(385,y,z-4.5,108,5.23,9,fundo)
        box(385,y,z,108,5.7,1.26,bruma)
        for d in (-1,1):box(385+45*d,y,z+.9,2,5.2,.49,ouro)
    for x in [306,465]:
        for i in range(5):
            y=390+27*i
            tri((x-4,y,.55),(x+4,y,.55),(x,y-8,.55),mel)
    floco(387,298,57,0xb6e5f1)
    salvar("santuario5",768,640)


if __name__=="__main__":
    salao()

