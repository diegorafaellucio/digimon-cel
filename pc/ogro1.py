"""OGRE01, sala da ponte e do elevador 51. Gerar com python -B pc/ogro1.py."""
from ogro0 import (piso,parede,escora,vao,caixa,ferro,aco,zinco,noite,cobre,
                   madeira,tabua,menta,painel,amarelo,rubi,gelo,creme,laranja,
                   curva,flange,alerta,medidor,veneziana,viga,porca,parafuso,
                   chapa,interp,salvar)
from scene import beam,box,quad,shadow,cylinder,ring,tri


def elevador():
    # O evento 51 ocupa a faixa x204..279 em frente ao batente.
    vao(242,67,91,115)
    for x in [175,311]:
        escora(x,78,154,34)
    for j in range(10):
        box(242,59,42+j*7,91,5,6.18,aco)
        box(242,62,44+j*7,91,1.71,1.11,zinco)
    for x in (192,292):
        box(x,68,59,7.01,9,117,zinco)
        box(x,74,49,2.73,2,71,painel)
        for h in (13,47,97):parafuso(x,75,h)
    box(242,64,40,91,4,4,ferro)
    alerta(242,67,44,82,7.5)
    box(197,72,46,9,4,22,ferro)
    for j in (-1,1):
        beam((197,75,46+j*5),(197,76,46+j*5),2.32,menta if j==1 else rubi,10)
    chapa([(197,68),(289,68),(284,85),(200,89)],0x635644,.31,False)
    for x in range(201,282,5):
        box(x,77,.84,2.81,14,1,aco)
    viga((201,89),(285,85),1.88,zinco,.94)
    for x in (174,311):shadow(x,81,.32,23,8,.58)


def gerador():
    # Bomba, relógio e caldeira em uma única base encaixada na parede.
    box(482,107,2.1,87,55,7,aco,.13)
    box(479,103,17,76,44,31,ferro,.1)
    cylinder(480,106,29,22,72,painel,16)
    for h in (31,66,91):ring(480,106,h,22.22,2.8,aco)
    box(457,118,75,36,27,75,aco,.08)
    box(457,132,76,31,3,62,painel)
    medidor(457,136,87,11)
    alerta(457,136,55,22,6.8)
    cylinder(455,117,112,6,5,ferro)
    cylinder(455,117,117,4,5,rubi)
    curva([(452,134,36),(465,149,42),(471,148,68),(498,136,69),
           (500,123,55)],6.5,ferro)
    flange((479,144,68),(498,136,68),6.5)
    shadow(455,134,.24,54,17,.61)
    for y in (44,69):
        curva([(442,y,0),(442,y,24),(480,y,63),(531,y,62)],7.63,aco)
    curva([(542,127,22),(542,118,92),(663,127,92)],8.41,zinco)
    flange((597,122,92),(632,125,92),8.41,ferro)


def ponte():
    # Vão da direita. O trecho de metal ainda utilizável acompanha a
    # faixa de passagem entre (366,190) e (610,264).
    for j in range(3):
        x=191+j*54
        curva([(x,182,-32),(x,256,-41),(x+35,273,-51),
               (x+35,285,-117)],6.5,zinco)
        flange((x,230,-38),(x,251,-41),6.5)
        for l in (-1,1):
            beam((x-23,265,-34),(x+21,265,-34+59*l),2.35,aco)
    curva([(49,265,-106),(49,262,-22),(153,248,-17),(155,232,-91)],4.71,aco)
    for j in (197,251,294):
        box(j,229,-35,5.12,68,69,ferro)
    for a,b in [((184,210),(373,148)),((172,225),(180,264)),
                ((211,185),(327,166)),((16,271),(196,237))]:
        viga(a,b,2.85,ferro,-2)
    chapa([(187,163),(307,142),(320,171),(194,203)],0xac8967,.11,False)
    chapa([(263,122),(462,145),(400,211),(332,196)],0xb79f79,.18,False)
    chapa([(350,163),(478,165),(653,242),(534,301)],0xb29b7e,.31,False)
    chapa([(373,190),(421,207),(406,232),(357,213)],0xcdb48b,.38,False)
    chapa([(14,195),(197,161),(201,234),(-2,273)],0xbaa982,.094,False)
    for j in (35,114,185):porca(j,249-j*.179,.23,1.92)
    for x in (459,531,598):
        z=.74
        porca(x,212+.37*(x-459),z,2.11)
    for a,b in [((212,196),(283,176)),((405,208),(520,289)),((533,300),(637,246))]:
        viga(a,b,1.42,0x89603b,.41)
    for i in range(5):
        x=460+i*20
        y=215+i*10
        tri((x,y,.55),(x+8,y+.7,.55),(x+2,y+1.42,.55),creme)


def ogro1():
    piso(640,384,lambda x,y:(184<x<374 and y>181) or
         (x<182 and y>270) or (331<x<464 and y>254))
    parede((-11,266),(24,106),312,0x626069)
    parede((17,105),(163,79),176,0x665950)
    parede((319,65),(365,67),189)
    parede((424,55),(655,126),216,0x615856)
    vao(395,68,64,108)
    curva([(130,84,0),(130,84,136),(159,78,162)],14.45,0xaa7248,22)
    flange((130,84,67),(130,84,90),14.45,ferro)
    shadow(130,84,.24,28,12,.46)
    escora(63,88,169,24)
    elevador()
    gerador()
    ponte()
    caixa(554,163,0,1.83,1,.42)
    caixa(351,425,0,2.87,1,.55)
    caixa(238,420,0,1.21,0,-.2)
    salvar('ogro1',640,384)


if __name__=='__main__':
    ogro1()

