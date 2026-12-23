"""GIAS07 · Desfiladeiro de Leomon. As duas faixas de evento cruzam o vale."""
from savana0 import *


def escarpa(linha,normal,altura):
    # Seções da escarpa com sedimento, nervuras e um topo de grama contínuo.
    ant=[]
    for a,b in zip(linha,linha[1:]):
        n=max(2,int(hypot(a[0]-b[0],a[1]-b[1])/13))
        for j in range(n):
            x,y=meio(a,b,j/n)
            x+=u(-4,4)
            y+=u(-3,3)
            h=altura*u(.977,1.028)
            sec=[]
            for f,r in [(-.04,0),(.32,6),(.38,12),(.43,6),(.87,22),(.94,24),(.95,23),(1,25),(1,290)]:
                d=r*u(.85,1.1)
                px=x+normal[0]*d
                py=y+normal[1]*d
                sec.append((px,py,h*f if r<290 else altura))
            if ant:
                for k,c in enumerate([0x874635,0x693c2d,0xbe7a42,0xa56038,0xd9954e,
                                      0x795731,0x658833,0xaec54a]):
                    tri(ant[k],sec[k],sec[k+1],tint(c,u(.974,1.025) if k==7 else u(.84,1.14)))
                    tri(ant[k],sec[k+1],ant[k+1],tint(c,u(.974,1.025) if k==7 else u(.86,1.15)))
            ant=sec
            for i in range(17):
                r=u(24,170)
                grass(x+normal[0]*r,y+normal[1]*r,u(.66,1.38),1,h+1)
            if rng.random()<.51:brita(x,y,u(1.2,7.3))
            shadow(x,y,.31,22,15,.36)


def encontro():
    w,h=640,768
    trilha=estrada((80,.66,[(336,-10),(313,123),(280,252),(342,371),(396,486),
                              (359,605),(304,712),(333,785)]),
                   (57,.58,[(-40,196),(100,196),(245,236)]))
    # Subsolo sob o gramado irregular, inclusive na margem da grade.
    quad((0,0,-.65),(w,0,-.65),(w,h,-.65),(0,h,-.65),0x91b243)
    relva(w,h,trilha,lambda x,y:True)
    escarpa([(-20,123),(96,132),(161,119),(183,67),(207,0),(221,-50)],(-.49,-1),107)
    escarpa([(-40,377),(85,382),(153,410),(184,485),(137,573),(89,715),(95,921)],(-1,0),105)
    # Nos extremos da parede o capim se mistura ao talude. O ponto 145,291
    # fica ao lado da crista para que o personagem aponte para o vale.
    talude((583,75,109,97,148),(603,199,105,72,126),(578,281,108,71,79),
           (478,266,25,38,68),(537,343,48,41,27),(627,371,93,91,66),
           (598,461,54,55,42),(624,537,69,59,63),(652,613,56,47,46))
    acacia(44,443,1.26,-13,123)
    acacia(480,222,1.1,18,130)
    acacia(619,365,1.04,-4,108)
    acacia(635,816,1.47,-18,97)
    for x,y,z in [(82,482,105),(57,547,105),(103,88,107)]:
        pedra(x,y,z,23,18,25,0xb87741)
    cano([(572,210,18),(572,210,219),(586,206,233),(644,179,236)],20)
    boca((562,157,113),(496,185,135),13)
    for y in (384,398):cano([(139,y,2),(171,y,37),(189,y,31)],4.1)
    for x in (146,164):cano([(x,92,-2),(x,93,88),(x-7,75,111)],6.2)
    for x in (521,534):cano([(x,303,56),(x,337,31),(x,345,4)],3.7,zinco)
    for z in (13,26):cano([(572,468,z),(594,454,z+19),(666,442,z+29)],4)
    motor(579,400,71,29,ferro)
    for x,y in [(119,542),(110,643),(567,539),(603,497),(511,251)]:
        boca((x,y,28),(x+23,y+21,21),8)
    for x,y in [(474,223),(537,409),(573,451),(621,568),(6,146),(89,101)]:
        bush(x,y,.82,.98)
    salvar('savana7',w,h)


if __name__=='__main__':
    encontro()

