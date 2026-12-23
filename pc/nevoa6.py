"""MIST06 • Mirante de Gabumon. python -B pc/nevoa6.py.

A borda do penhasco do disco fica na linha 140. As nuvens ficam no
plano de fundo e os arbustos mais altos ficam fora do percurso do ator.
"""
from nevoa4 import *
from nevoa5 import orla


def nuvem(x,y,r):
    for i,j,t in [(-.52,.07,.27),(-.22,-.1,.37),(.09,-.23,.49),
                  (.43,-.13,.3),(.66,-.11,.18)]:
        # A base azulada é compartilhada pelos lóbulos iluminados.
        a,b=x+i*r,y+j*r*.59
        ball(*p(a,b,3),r*t,r*t*.37,2.2,0xb3d9ef,13,6)
        ball(*p(a,b-r*t*.11,4),r*t*.97,r*t*.31,2.4,0xfffaf1,12,6)
    for i in range(6):
        a,b=x+u(-.96,.99)*r,y+u(.03,.16)*r
        tri(p(a,b,3),p(a+u(.08,.38)*r,b,3),p(a+.04*r,b+.024*r,3),0xe7f6ff)


def mar():
    # Linha azul do oceano no horizonte, espuma e reflexos fragmentados.
    for i in range(68):
        c=mix(0x5395ea,0xafe7ec,(i/68)**1.3)
        quad(p(0,i,1),p(640,i,1),p(640,i+1,1),p(0,i+1,1),c)
    for i in range(68,142):
        s=(i-68)/74
        c=mix(0x315db4,0x60bedb,min(1,s*1.6))
        c=mix(c,0xa6e5e0,s**2)
        quad(p(0,i,1.2),p(640,i,1.2),p(640,i+1,1.2),p(0,i+1,1.2),c)
    for i in range(450):
        x,y=u(125,497),u(68,141)
        q=(y-68)/73
        r=u(1.3,10.4)*(.32+q)
        t=sat(.66-abs(x-305)/110)
        c=mix(0x98dbef,0xfffce3,t+q*.15)
        tri(p(x-r,y,1.43),p(x+r,y,1.43),p(x,y+r*u(.04,.11),1.65),c)
        if i%17==0:
            beam(p(x-r,y+2,1.61),p(x+1.6*r,y+2,1.6),.21,0xd3ffff,5)
    for x,y,s in [(194,16,60),(229,24,22),(380,19,36),(356,24,13)]:
        nuvem(x,y,s)
    for x,y,r in [(242,49,4),(258,41,3.5),(253,55,2.8)]:
        for d in (-1,1):
            beam(p(x,y,9),p(x+d*1.13*r,y-.51*r,9),.52,0x5175a1,6,.23)
    for x in range(0,643,4):
        a=137+1.2*sin(.056*x)+u(-1,1)
        quad(p(x-5,a,1.83),p(x,a,1.83),p(x,143,.35),p(x-5,143,.35),0x75ac58)


def motor():
    # Blocos de transmissão e motor sem tampa entre as raízes.
    for i,(x,y,s) in enumerate([(523,212,1),(580,235,1.13),(456,174,.6)]):
        k=1 if i%2 else -1
        a,b=p(x-28*s,y+k*12,19*s),p(x+29*s,y-k*12,26*s)
        beam(a,b,19*s,grafite,16)
        for a0 in (.14,.65,.81):
            flange(meio(a,b,a0),meio(a,b,a0+.11),19*s,ferro if i else zinco)
        for j in range(6):
            beam(meio(a,b,.27+j*.061),meio(a,b,.31+j*.061),20.4*s,
                 zinco if i==0 else turquesa,14)
        shadow(x,y+5,1,52,17,.68)
    bobina(487,191,.84,1)
    soquete(455,186,12,19)
    raiz([(455,186,16),(487,181,24),(504,173,76),(527,176,104)],[9,12,17,28])
    raiz([(448,158,8),(423,141,46),(427,135,79),(403,120,103),
            (371,115,103)],[13,17,22,15,5])
    raiz([(426,135,79),(412,130,122),(417,132,144)],[13,9,4])
    orla(566,281,.1,.65)
    for i in range(5):
        folhagem(487+i*28,229+i*10,u(.62,1.4),i>2)


def mirante():
    rng.seed(120)
    def luz(x,y):
        return sat(1.17+sol(x,y)-abs(x-309)*.0027-(y-150)*.0031)
    def cor(x,y,c):
        k=sat(1-(y-153-7*sin(x*.053))/47)
        return mix(c,mix(0x559348,0xc2dc64,sat(.53+sol(x,y)*2.13)),k)
    solo(640,384,luz,cor)
    mar()
    for i in range(1590):
        x=u(140,465)
        y=137+(u(0,1)**1.9)*68
        s=u(.64,2.17)
        grass(x,y,s,u(.77,1.27),1.25 if y<141 else .16)
        if i%31==0:
            flowers(x,y,u(.65,1.31),pick([0xfffcbd,0xe6ddf4,0xa7f8ed]))
    for x,y,r,h,d in [(571,169,61,256,7),(610,238,42,337,14),
            (516,115,49,263,12),(25,314,55,451,-18),(-28,430,75,513,-31),
            (68,231,31,284,-11)]:
        arvore(x,y,r,h,d)
    # Galho seco da árvore à esquerda do mirante.
    raiz([(62,211,39),(69,223,118),(108,208,177),
          (172,218,201),(176,225,244),(225,227,264)],[53,46,37,25,17,7])
    raiz([(173,215,213),(138,210,243),(127,199,270)],[12,13,6])
    raiz([(88,199,117),(146,177,123),(175,172,140)],[21,12,5])
    soquete(266,374,24,32)
    raiz([(265,384,24),(214,411,48),(146,423,92),(81,391,163)],
         [19,24,46,57])
    motor()
    for x,y,s in [(147,167,.43),(161,225,.86),(287,374,1.11),
                  (597,247,.77),(153,329,1.13)]:
        orla(x,y,False,s)
    for x,y in [(194,214),(311,373),(246,164),(410,247)]:
        poeira(x,y,42,14)
        folhico(x,y,52,46,.64)
    salvar("nevoa6",640,384)


if __name__=="__main__":
    mirante()
