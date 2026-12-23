"""GCAN09, portaria na encosta, área 44. Gerar com python -B pc/canion9.py."""
from math import sin,cos,pi,tau
from canion1 import vista
from canion2 import (mesa,borda,chao,rochas,inicio,
                     u,pick,ferro,aco,estanho,bronze,ouro,aceso,mel,menta,
                     porca,escuro,pedra,salvar)
from fabrica3 import curva,flange,cobre,painel
from ogro0 import caixa
from scene import quad,box,tri,cylinder,ring,beam,shadow,ball,tint


def placa(x,y,z,w,c,subida):
    box(x,y,z,w+3.41,5,19,0x783b24)
    box(x,y+3,z,w,1.18,16,c)
    for l in (-1,1):porca(x+l*(w/2-3),y+3.5,z+4,1)
    if subida:
        for lado in (-1,1):
            def p(dx,dy):
                return x+lado*10+dx,y+4,z+dy*lado
            quad(p(-1.6,-6),p(1.6,-6),p(1.6,2),p(-1.6,2),ferro)
            tri(p(-6,2),p(6,2),p(0,7),ferro)
    else:
        # Placa da fortaleza pintada de vermelho, com o emblema dos chifres.
        for s in (-1,1):
            tri((x,y+4,z-4),(x+s*10,y+4,z+7),(x+s*7,y+4,z-5),0xa82917)
            for j in (16,24):
                box(x+s*j,y+4,z,4,.71,1.69,cobre)


def elevador():
    # A soleira 120 fica de x337 a 410 na borda da vila. A moldura se
    # concentra no fundo, para preservar a saída sudoeste do volume.
    box(396,157,39,49,23,82,escuro)
    box(396,165,44,39,5,85,painel)
    for j in range(11):
        box(396,167,5+j*7,39,1.41,5.43,tint(aco,.83+j*.046))
    for s in (-1,1):
        x=396+s*24
        box(x,168,47,7,15,95,ferro)
        box(x,175,47,2.46,3,94,estanho)
        for k in range(7):porca(x,177,8+k*12,1)
    box(396,169,89,52,11,6,menta)
    box(396,166,101,56,12,24,bronze)
    placa(396,171,102,59,aceso,True)
    for j in range(8):
        box(396,171+j*1.13,1.32,38,.97,.91,tint(menta,.71+j*.04))
    for j in range(4):
        x=381+j*9
        quad((x,184,.82),(x+4,184,.82),(x+7,188,.82),(x+3,188,.82),ouro)


def esconderijo():
    # Entrada decorada com dois grandes alto-falantes e dutos laterais.
    box(575,145,44,87,58,92,escuro)
    box(575,170,51,64,13,101,0x101422)
    for s in (-1,1):
        x=575+s*38
        box(x,168,52,9,22,105,ferro)
        for z in range(9,106,22):porca(x,179,z,1.62)
    box(575,175,101,93,15,6,0x74361f)
    box(575,163,113,88,16,26,0x7a4128)
    placa(575,173,125,87,0xffe8b1,False)
    for x in (511,524):
        curva([(x,184,0),(x,184,41),(x,156,52)],4.99,aco)
        flange((x,184,17),(x,184,32),4.91,bronze)
    box(475,164,36,38,24,72,ferro)
    box(475,177,36,33,3,68,escuro)
    for z in (21,51):
        for j,(r,c) in enumerate([(13,bronze),(11,ferro),(6,aco),(3,escuro)]):
            beam((475,179+j,z),(475,180+j,z),r,c,16)
    box(624,166,48,16,13,37,ferro)
    beam((624,173,51),(624,175,51),4.6,mel,10)
    porca(624,174,39,2)
    curva([(714,161,0),(714,161,95),(669,160,95),(669,160,201)],5.6,ferro)
    flange((714,161,51),(714,161,81),5.6)
    cylinder(694,161,0,15,41,aco,13,25)
    ring(694,161,41,26,1.58,estanho)
    cylinder(694,161,41,23,.46,escuro,14)


def canion9():
    inicio(9)
    vista(896,256,108)
    # A borda sul parece estreita em planta, como a passagem do mapa.
    perfil=[(30,182),(82,168),(154,153),(238,150),(292,153),(363,138),
            (552,141),(668,168),(773,174),(864,165),(923,169),
            (927,225),(863,231),(790,246),(686,241),(572,237),(428,228),
            (266,223),(176,218),(80,207),(41,196)]
    mesa(perfil,0xd39055,14)
    borda([(302,129),(327,150),(366,161),(394,146),(428,163),(478,152),
           (552,156),(593,164),(676,156),(704,132)],247,0x944d36,True,11)
    for x,y in ((338,162),(356,168),(438,156)):
        caixa(x,y,.36,.67,0)
    elevador()
    esconderijo()
    for x,y in [(316,146),(287,143),(648,182),(720,188),(694,185)]:
        for j in range(5):
            r=u(1.52,4.8)
            pedra(x+u(-9,8),y+u(-4,5),0,r,r*.52,r*.64,pick(rochas))
    for x in [312,327,338,436,471,504,689]:
        shadow(x,165,.56,33,16,.37)
    salvar("canion9",896,256)


if __name__=='__main__':
    canion9()

