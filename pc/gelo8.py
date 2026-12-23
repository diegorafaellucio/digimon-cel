"""FRZL08 · Clareira de Garurumon. Transição da mata para a neve."""
from gelo_costa import *


def abeto(x,y,s=1,k=1,base=0):
    # Coroa cônica em seis andares. Cada ramo tem face interna, face superior
    # e uma cunha de neve arqueada sobre o tufo de agulhas.
    shadow(x+3*s,y,.08,36*s,15*s,.54)
    cylinder(x,y,base,5.4*s,96*s,0x624339,10,1.55*s)
    for j in range(6):
        z=base+(24+j*16)*s
        n=13-j
        l=(34-4*j)*s
        v=(38-2*j)*s
        a=j*.56
        for i in range(n):
            b=a+i*tau/n
            r=l*u(.87,1.16)
            h=z+u(-4,3)*s
            def p(t,d,m):
                return x+t*r*cos(b)-d*r*sin(b),y+.59*(t*r*sin(b)+d*r*cos(b)),h+v*m
            # A ponta quebrada deixa à vista dois tons de verde.
            cor=tint(pick([0x175450,0x196057,0x237969,0x255261]),u(.77,1.05))
            ant=[]
            for d,f,m in [(0,.085,.88),(.44,.26,.34),(.77,.27,.02),(1,.018,-.1)]:
                atual=[p(d,-f,m),p(d,0,m+.16),p(d,f,m)]
                if ant:
                    for b1 in (0,1):
                        quad(ant[b1],ant[b1+1],atual[b1+1],atual[b1],tint(cor,1.08-.17*b1))
                ant=atual
            tri(p(.49,-.27,.34),p(.49,.27,.34),p(.85,.01,-.13),tint(cor,.57))
            if rng.random()<k:
                c=pick([neve,0xc9e9ee,0xc6e6fb,0xdeeffc])
                ant=[]
                fr=u(.61,.91)
                for d,f,m in [(0,.13,1.04),(.42,.27,.46),(fr,.19,.87-fr),(.84,.02,.12)]:
                    atual=[p(d,-f,m),p(d,0,m+.16),p(d,f,m)]
                    if ant:
                        for b1 in (0,1):
                            quad(ant[b1],ant[b1+1],atual[b1+1],atual[b1],tint(c,1.04-.1*b1))
                    ant=atual
                if rng.random()<.23:
                    beam(p(fr,.02,.92-fr),p(fr,.02,.57-fr),1.09*s,neve,5,.07)
    if k>.5:cylinder(x,y,base+108*s,6*s,19*s,po,8,.17)


def respiradouro():
    # Veneziana enterrada, paralela ao banco curvo do lado de dentro.
    p=lambda a,b,z:(548+a-z*.43,109-a*.42+z,b)
    casco(p,-8,0,91,46,-37,41,0x305373)
    metal(p,-8,0,91,46,5,0x6da5b2,2.4)
    grelha(lambda a,b,z:p(a,b,z+6),-3,5,81,35,9)
    for a in (-5,80):
        for b in (5,42):ponto(p(a,b,7),1.49,zinco)
    casco(p,-9,44,93,4,-40,48,neve)
    for i in range(11):
        a=-5+8*i
        ball(*p(a,49,2),10,6,u(3.16,7.1),neve,9,5)
        if rng.random()<.41:beam(p(a,48,10),p(a,u(28,39),10),1.66,glaciar,6,.06)
    for x in (561,569,577):placa(p,x-548,42,4,2,menta,7)
    for a in (0,77):
        for b in (3,40):ponto(p(a,b,8),1.41,ouro)


def entrada():
    w,h=896,512
    def terra(x,y):
        d=.82-x*.0062+.13*sin(.06*y-.031*x)+.1*sin(.024*x-.013*y)
        return max(0,min(1,d))
    calota(w,h,terra=terra)
    # Duas quinas com neve acumulada à margem da descida do norte.
    banco([(354,-31),(754,-29),(769,16),(686,100),(623,145),(532,130),(384,97)],1.84)
    banco([(757,182),(819,127),(930,104),(975,342),(761,321),(740,264)],2.76)
    respiradouro()
    for x,y,r,h in [(-24,103,148,166),(86,49,64,137),(152,47,71,121),(-17,329,46,64),
                    (35,416,55,85),(113,475,48,51)]:
        farilhao(x,y,r,r*.72,h,.82,0x745649,-21)
    # A mancha escura da floresta separa as saídas 110 e 111.
    for j in range(3):
        for i in range(8):
            x=181+i*44+u(-21,21)
            y=17+j*52+u(-13,13)
            abeto(x,y,u(.82,1.5),min(1,.28+i*.13))
    for x,y,s in [(419,151,1.47),(333,152,1.28),(294,157,1.15),(529,36,.79),
                  (627,49,.91),(736,42,.85),(868,217,1.03),(919,299,1.43),
                  (876,303,1.23),(891,381,1.33),(933,231,1.01)]:
        abeto(x,y,s,.92)
    for x,y,r,h in [(907,352,69,117),(824,393,67,144),(794,437,58,114),(747,509,89,162),
                    (659,565,78,122),(573,634,82,156),(492,631,73,116)]:
        farilhao(x,y,r,r*.79,h,.15,0x4d8193,11)
    for x,y,s,k in [(11,514,1.25,.21),(49,479,1,.25),(91,520,1.11,.26),(139,558,1.12,.29),
                    (198,602,1.22,.57),(276,627,1.4,.58),(328,619,1.2,.79),(384,627,1.35,.9),
                    (423,608,1.01,.88),(507,588,1.12,.89),(587,558,1.03,.94),
                    (677,514,.83,.93),(818,260,1.12,.96)]:
        abeto(x,y,s,k)
    for x,y in [(780,294),(730,354),(801,348),(858,473)]:
        for j in range(5):
            dx=u(-42,42)
            dz=u(39,85)
            cabo([(x,y,3),(x+dx*.18,y,dz*.42),(x+dx*.81,y,dz*.65),(x+dx,y,dz)],1.55,marinho,5)
    for j in range(74):
        x,y=u(20,148),pick([u(86,194),u(297,381)])
        for i in range(8):
            grass(x+u(-9,9),y+u(-4,4),u(.66,1.2),u(.67,1.11),.23)
    salvar('gelo8',w,512)


if __name__=='__main__':
    entrada()

