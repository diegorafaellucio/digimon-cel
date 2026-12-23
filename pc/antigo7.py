"""KODA07, refúgio do meteoro. Gerar com python -B pc/antigo7.py.

O piso da queda fica vazio para o encontro com Meteormon. O item 59
ocupa o recuo da parede leste e a passagem 110 fica ao sul.
"""
from math import sin,cos,tau
from random import Random
from antigo4 import terra,escarpa,cano,capim,roda,patina,ardosia,musgo
from loja2 import salvar,bronze,ferro,ouro,aco,mel,porca
from scene import ball,beam,quad,tri,box,shadow,tint,cylinder,ring
from savana5 import pedra
from gramado import grass,flowers

rng=Random(8607)
u,pick=rng.uniform,rng.choice


def impacto(x,y):
    # Fissuras radiais e fragmentos baixos no solo queimado.
    shadow(x,y,.25,46,24,.35)
    shadow(x,y,.25,29,14,.52)
    for j in range(11):
        t=tau*(j+u(-.22,.22))/11
        def ponto(r,w=0):
            return x+r*cos(t)-w*sin(t),y+.59*(r*sin(t)+w*cos(t)),.25
        a,b=ponto(5,-.92),ponto(5,.92)
        for i in range(4):
            r=11+i*8+u(-2.6,2.6)
            t+=u(-.24,.24)
            c,d=ponto(r,-.25),ponto(r,.53)
            quad(a,b,d,c,0x71504a)
            if i==2:tri(a,b,ponto(r+4,7),0x84594b)
            a,b=c,d
        for k in range(5):
            xx,yy,_=ponto(u(22,44),u(-8,8))
            h=u(.74,3.24)
            pedra(xx,yy,.12,h*1.5,h,h,pick([0x77564c,0x675a5e,0x94714f]))
            shadow(xx,yy,.35,h*2,h,.53)


def ruinas():
    cano([(74,80,2),(65,82,32),(57,76,63),(34,55,78)],8.21)
    roda(92,89,76,29,16)
    cano([(255,63,0),(267,66,35),(267,67,84),(282,61,121),(325,53,127)],8)
    cano([(189,32,102),(181,57,95),(181,58,81),(197,58,77),(288,58,77),(337,29,72)],3.4)
    # Guincho antigo com elos e talha no remate do vale.
    roda(213,58,62,18,10,patina)
    for d in (-1,1):
        for j in range(4):
            x=213+13*d
            z=57-6*j
            beam((x,58,z),(x,58,z-6),1.4,ferro)
            ball(x,58,z,2.1,1.54,2.9,bronze if j%2 else ouro)
    box(213,58,33,33,10,9,ferro)
    for x in (201,225):porca(x,63,33,2,ouro)
    cylinder(213,58,22,5,9,bronze,8)
    ring(213,58,26,5.1,1.2,mel,10)
    cano([(213,58,22),(213,58,13),(220,59,10),(227,59,16),(227,59,19)],1.8,aco)
    # Esporões de rocha e elementos de máquinas parcialmente enterrados.
    for x,y,r,b,h in [(47,102,13,11,24),(16,121,22,17,43),(319,102,31,22,43),
                      (355,133,23,18,32),(259,209,15,8,6),(80,301,28,21,43),
                      (123,348,17,15,28),(321,353,30,22,27)]:
        pedra(x,y,0,r,b,h,ardosia)
        pedra(x,y,h*.79,r*.84,b*.86,h*.28,musgo)
    roda(360,161,56,18,12)
    roda(63,349,47,31,16,patina)
    roda(333,357,49,27,12)
    for j in range(4):
        z=12+j*12
        beam((27,365,z),(20,329,z+5),4.8,patina)
        beam((20,329,z+5),(17,294,z+15),4.8,patina)
        cylinder(20,329,z,6.3,10,ouro,9)
    cano([(87,371,2),(87,363,47),(77,325,52),(54,290,61)],6)


def refugio():
    terra(384,384,[[(206,382,45),(184,235,97),(143,139,81)],
                   [(59,189,34),(210,192,83),(333,218,32)]])
    escarpa([(-21,140,167),(59,91,133),(130,63,152),(218,46,118),
             (289,65,132),(330,92,146),(403,142,179)],0,-152)
    escarpa([(285,91,123),(331,137,110),(389,189,128),(432,218,146)],138,-18)
    escarpa([(-23,177,122),(9,254,102),(54,291,59),(104,323,47),
             (116,398,79)],-155,77,fecha=True)
    escarpa([(415,231,131),(341,291,73),(300,349,51),(303,411,93)],162,90,fecha=True)
    impacto(154.75,117.69)
    ruinas()
    for x,y,s in [(38,214,.79),(74,257,1.32),(141,293,.79),(183,214,.53),(250,253,.93),
                  (281,141,.43),(347,174,.94),(321,301,.73),(39,279,1.18),(134,331,.53),
                  (104,82,.56),(240,68,.68),(312,367,.88),(94,391,.9)]:
        capim(x,y,s)
    for _ in range(77):
        x,y=pick([(40,195),(119,318),(281,151),(294,306),(239,252),(252,65)])
        grass(x+u(-11,11),y+u(-6,6),u(.72,1.57),.83)
        if rng.random()<.11:flowers(x+u(-9,9),y,1.1,0xffdb6d)
    salvar("antigo7",384,384)


if __name__=="__main__":
    refugio()

