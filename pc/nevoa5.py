"""MIST05 • Clareira de Cherrymon. python -B pc/nevoa5.py.

O espaço do ator 121 e os 39 centros de célula do seu gatilho 51
ficam livres. O aparelho enraizado está sob a orla oeste, como no MAP.
"""
from nevoa4 import *


def reator(x,y,s):
    # Antigo distribuidor mecânico que se perdeu em meio às raízes.
    # O ponto de origem do conjunto fica na base da turbina vertical.
    def v(i,j,k):return x+i*s,y+j*s,k*s
    shadow(x,y,1,81*s,33*s,.71)
    tubo(*v(0,0,0),47*s,81*s,grafite)
    for h,c,r in [(1,tinta,49),(6,cobre,48),(11,zinco,46),(60,ferro,49),
                  (66,zinco,49),(75,ferro,46),(82,cromo,44)]:
        ring(*v(0,0,h),r*s,2.31*s,c,19)
    for i in range(15):
        a=tau*i/15
        beam(v(48*cos(a),28.8*sin(a),13),v(48*cos(a),28.8*sin(a),58),
             1.97*s,cobre if i%3==0 else ferro,6)
    for r,h,c in [(36,80,zinco),(30,85,tinta),(25,87,ferro),(12,88,bronze),(8,91,mel)]:
        cylinder(*v(0,0,h),r*s,4*s,c,18)
    rebites(*v(0,0,83),39*s)
    for i in range(5):
        a=tau*i/5
        xx,yy=32*cos(a),22*sin(a)
        cabo([v(xx,yy,85),v(xx,yy,107),v(xx*.62,yy*.62,120),
              v(xx*.64,yy*.64,127+i%2*12)],2.45*s,zinco)
        cylinder(*v(xx*.64,yy*.64,127+i%2*12),4.67*s,7*s,bronze,9)
        ball(*v(xx*.64,yy*.64,134+i%2*12),2.4*s,1.53*s,2.2*s,ouro)
    for i in (0,1):
        a,b=v(19,6+i*22,34),v(60,12+i*19,34)
        d=v(69,6+i*20,15)
        cabo([a,b,d,v(69,6+i*20,1)],8*s,cobre)
        flange(meio(a,b,.46),meio(a,b,.69),8*s,bronze)
    for i in range(6):
        x0,y0,h=v(-31+i*11,25,18+12*sin(i))
        folhagem(x0,y0,.57*s,i%4==1,h)


def galho(x,y,z,s,lado):
    def t(a,b,h):
        return x+lado*a*s,y+b*s,z+h*s
    raiz([t(0,0,0),t(31,5,22),t(52,3,26),t(66,6,51),t(102,-4,63)],
         [s*k for k in [21,19,14,11,3]])
    raiz([t(47,3,25),t(49,-4,61),t(36,-2,82),t(44,1,96)],
         [s*k for k in [12,8,4,1.5]])
    for i in range(17):
        a,b,h=t(u(56,112),u(-10,24),u(53,71))
        folhagem(a,b,s*u(.46,1),i%3!=0,h)
    for j in [43,49,85]:
        cabo([t(j,4,54),t(j+3,3,45),t(j-3,5,24),t(j+4,6,7)],.96*s,pinheiro)


def orla(x,y,f,s=1):
    # Grama, líquens e folhas de outono seguindo a base dos troncos.
    folhico(x,y,61*s,104,s)
    for i in range(76):
        a,b=x+u(-34,34)*s,y+u(-17,17)*s
        grass(a,b,u(.68,2.66)*s,u(.53,1.03))
        if i%19==0:
            folhagem(a,b,u(.42,.95)*s,f and i%2==0)
        if i%16==0:
            r=u(3.6,9.1)*s
            pedra(a,b,r,u(.25,.71)*r)
        if i%26==0:
            flowers(a,b,u(.66,1.4)*s,pick([0xffebb5,0xffb757,0x9ed6fc]))


def clareira():
    rng.seed(119)
    def luz(x,y):
        centro=358+35*cos(y*.01)
        trilha=1-abs(x-centro)/246
        a=1-hypot(x-142,(y-150)*.91)/216
        b=1-abs(y-182)/160
        return sat(max(trilha*.82,b*.76,a*.8)+sol(x,y)+.21*a)
    def cor(x,y,c):
        t=sat((138-y)/108)*sat((243-x)/93)
        return mix(c,0xf1c675,t*.68)
    solo(768,640,luz,cor)
    # Limite superior. Entre a saída 112 e o começo dos troncos,
    # conservar a passagem aberta de X=6 até X=183 em Y=65.
    for i,(x,y,r) in enumerate([(225,92,26),(267,106,32),(313,87,34),(388,101,31),
            (442,86,35),(515,88,36),(556,79,26),(605,57,42),(691,58,32),(748,67,34)]):
        arvore(x,y,r,u(151,214),u(-11,12))
        if i%2:
            soquete(x-16,y+21,.52*r,20)
            raiz([(x-16,y+21,14),(x-12,y+21,42),(x+5,y+9,70)],[8,12,16])
    for x,y,r,h,k in [(19,333,24,64,-20),(48,395,31,112,-25),
            (14,475,35,181,-12),(26,558,43,220,3),(10,653,43,244,12),
            (738,391,27,94,23),(686,438,34,128,49),(738,574,45,237,-14),
            (646,527,35,165,26),(671,667,51,291,48),(774,657,49,185,-36)]:
        arvore(x,y,r,h,k)
    for x,y,r,s in [(82,369,12,-1),(211,454,11,-1),(153,560,24,-1),
                    (584,403,15,1),(583,546,21,1),(609,600,23,1)]:
        soquete(x,y,r,r*1.34)
        raiz([(x,y,r),(x+s*r*.56,y,r*3.2),(x+s*r*1.92,y,r*4.2),
              (x+s*r*2.54,y,r*6.8)],[r*.68,r*.93,r*1.35,r*1.45])
    reator(91,380,.72)
    galho(32,548,63,.82,1)
    galho(716,472,87,.83,-1)
    galho(747,599,81,1.13,-1)
    bobina(618,509,1.14,1)
    bobina(177,476,.85,-1)
    for i,(x,y,s) in enumerate([(213,107,.48),(356,122,.57),(429,103,.64),(659,83,.64),
            (214,469,.67),(173,551,.87),(160,619,1.05),(536,405,.71),
            (606,361,.9),(576,481,.87),(595,593,.95),(685,577,1.12),(80,326,.64)]):
        orla(x,y,i%2,s)
        if not i%3:
            luzinha(x+9,y+3,s)
            poeira(x,y,71*s,27)
    for x,y in [(70,108),(146,125),(204,147),(212,198),(109,199)]:
        folhico(x,y,49,52,.91)
        poeira(x,y,44,13)
    enevoar(-11,94,.37)
    salvar("nevoa5",768,640)


if __name__=="__main__":
    clareira()
