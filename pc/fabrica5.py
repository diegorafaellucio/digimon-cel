"""FACT05, passagem aberta da cidade para GIAS02, área 156.
Gerar com python -B pc/fabrica5.py. O estado fechado depende do evento 254
e da variável 328 do disco, portanto a malha não inclui o portão móvel.
"""
from fabrica3 import (base,chapa,grade,curva,flange,veneziana,porca,
                      parafuso,medidor,alerta,viga,ferro,aco,zinco,
                      painel,latao,cobre,laranja,noite,amarelo,creme,gelo)
from scene import shadow,quad,beam,box,cylinder,ring,tint
from loja2 import salvar


def torre_esquerda():
    # Edifício à esquerda do ponto de chegada, com conduítes ligados ao casco.
    box(-29,93,69,91,115,152,0x83503d,-.26)
    box(-18,88,66,37,131,159,0x854d36,-.26)
    for z in (2,52,98):
        box(-29,93,z,97,117,7,cobre,-.26)
    cylinder(3,104,23,22,174,zinco,22)
    for z in (48,105,145):
        ring(3,104,z,22,1.87,ferro,22)
    for x in (-1,12):
        curva([(x,110,-28),(x,136,49),(x,157,49),(x,157,5)],5.2,aco)
        flange((x,157,22),(x,157,39),5.2,latao)
    for k in range(3):
        curva([(15,152,17+k*7),(29,164,17+k*7),(28,164,1)],1.6,zinco)
    # Encosto do piso superior visível sobre o vão de saída.
    p=[(17,50),(193,96),(298,40),(170,-45)]
    for i in range(4):
        a,b=p[i-1],p[i]
        quad((*a,0),(*b,0),(*b,114),(*a,114),painel)
        for k in range(8):
            x=a[0]+(b[0]-a[0])*k/8
            y=a[1]+(b[1]-a[1])*k/8
            beam((x,y,0),(x,y,116),2,aco,5)
        beam((*a,3),(*b,3),3,ferro,6)
    veneziana(168,98,46,33,30,7)
    medidor(116,84,74,10)
    quad(*[(*a,114) for a in p],creme)
    curva([(11,71,148),(175,104,148),(273,49,142)],13,zinco)
    flange((124,93,148),(175,104,148),13)
    for j in range(6):
        box(285,30,3+j*12,25,8,4,gelo)


def pilar(x,y,cor,inversao=1):
    # Carcaças de chapa da comporta sul. A abertura entre elas permanece
    # livre até o fim da faixa 111, inclusive em (119,363).
    for w,d,h,c in [(77,73,83,cor),(83,75,9,aco)]:
        box(x,y,h/2,w,d,h,c,.57)
    box(x,y,83,77,73,7,ferro,.57)
    box(x,y,87,69,64,3,zinco,.57)
    box(x,y,89,59,57,2,ferro,.57)
    for i in (-1,0,1):
        a=x+i*14
        b=y+i*6
        for z,r,h,c in [(88,7,8,zinco),(96,5,7,aco),(103,4,2,zinco)]:
            cylinder(a,b,z,r,h,c,9)
        porca(a,b,105,2.77)
    for i in (-1,1):
        a=x+i*23
        b=y+i*7
        curva([(a,b-10,48),(a,b-10,95),(a+5,b+9,95),(a+5,b+14,46)],3.23,gelo)
    for j in (0,1,2):
        box(x+inversao*12,y+34,26+j*14,23,8,6,latao,.35)
    alerta(x,y+36,60,39,9)
    medidor(x-14,y+42,29,10)
    shadow(x,y,.55,51,37,.55)


def saida():
    # Perfis de aço e trilho duplo, oblíquos como a célula do cruzamento.
    chapa([(96,284),(234,351),(180,405),(42,345)],0xbb733e,.36,False)
    for n in (0,1):
        x0=67+9*n
        y0=320-9*n
        viga((x0,y0),(x0+131,y0+64),3.41,ferro,1.3)
        viga((x0,y0),(x0+131,y0+64),1.85,zinco,1.74)
    for j in range(16):
        x=68+j*8
        y=319+j*3.94
        quad((x,y,1.8),(x+4,y+1.9,1.8),(x+11,y-4.66,1.8),(x+7,y-6.6,1.8),aco)
    for x,y in [(115,282),(160,302)]:
        box(x,y,1.48,43,23,1.72,cobre,.62)
        for j in (-1,1):
            porca(x+j*12,y+5*j,2.45)
    chapa([(15,152),(108,186),(10,182),(-11,177)],0xc4aa87,.02,False)
    chapa([(211,293),(293,250),(337,304),(220,375)],0x847961,.71,False)
    pilar(-6,368,ferro)
    pilar(331,398,painel,-1)
    # Coluna da direita sobre o vão, com abraçadeiras e três dutos.
    for x in (349,361,373):
        curva([(320,241,-59),(x,241,-35),(x,232,251),(x+39,232,251)],5.28,aco)
        for z in range(30,211,43):flange((x,234,z),(x,232,z+33),5.28,gelo)
    box(417,230,116,65,253,319,aco,-.11)
    for z in range(23,350,47):
        box(415,230,z,71,258,6,painel,-.11)
    veneziana(389,358,156,35,86,15)


def fabrica5():
    base(384,384)
    chapa([(28,62),(211,106),(98,187),(15,154)])
    chapa([(157,207),(309,265),(175,358),(62,295)],0xd5bd91)
    grade([(0,178),(113,185),(161,216),(43,289)])
    grade([(98,187),(188,126),(350,177),(281,250)])
    grade([(183,128),(273,58),(365,72),(295,162)])
    grade([(297,162),(365,72),(390,99),(341,182)])
    chapa([(13,239),(88,270),(91,343),(-14,279)],0x87644c,.89,False)
    chapa([(52,349),(197,401),(78,453),(-5,391)],0xb38246,.04,False)
    for j in (0,1,2):
        x=190+j*41
        curva([(x,35,-136),(x,64,-36),(x+13,188,-41),(x-14,218,-90)],
              9.12,zinco if j==0 else aco)
        flange((x+9,144,-39),(x+13,188,-41),9.12)
    torre_esquerda()
    saida()
    salvar('fabrica5',384,384)


if __name__=='__main__':
    fabrica5()

