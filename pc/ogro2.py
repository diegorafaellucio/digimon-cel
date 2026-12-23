"""OGRE02, dormitório e cozinha. Gerar com python -B pc/ogro2.py."""
from math import cos,sin,tau
from ogro0 import (piso,parede,escora,vao,caixa,tambor,garrafa,prato,
                   ferro,aco,zinco,noite,cobre,tabua,madeira,latao,vinho,
                   rubi,creme,gelo,laranja,amarelo,musgo,menta,painel,curva,flange,
                   luz,veneziana,porca,parafuso,alerta,salvar)
from scene import beam,box,quad,shadow,cylinder,ring,tri,ball,tint


def cozinha():
    for x in (99,201):
        box(x,148,76,5,55,148,painel)
    for h in (9,41,72,103,134):
        box(151,149,h,104,53,4,ferro)
        box(151,176,h-1,104,1.36,4.31,aco)
    for x in (127,155,181):garrafa(x,164,11,1.35,musgo)
    for k in range(7):
        x=117+11*k
        box(x,175,129,8,6,10,tabua if k%2 else creme,.06)
        beam((x,175,133),(x,175,136),.91,aco)
        beam((x-3,179,123),(x+3,179,131),.8,gelo)
    for j in range(6):garrafa(112+14*j,165,74,1.31,
                               [musgo,rubi,latao,aco,ferro,madeira][j])
    for j in range(4):
        cylinder(124,158,105+3*j,17,.61,creme,16)
        ring(124,158,105+j*3,15,1.23,gelo,16)
        box(168,158,128+4*j,41,23,4.3,creme)
    for k in (114,174):
        caixa(k,146,11,.69,0)
    prato(174,156,43,1.14)
    garrafa(109,157,43,1.3,musgo)
    prato(127,158,44,.89)
    # Geladeira portátil, puxador escuro e dois lembretes na porta.
    box(231,140,54,49,35,108,aco,-.17)
    for z,h in [(37,65),(95,43)]:
        box(231,160,z,46,11,h,creme,-.17)
        box(214,167,z,3.11,2,15,painel,-.17)
        parafuso(244,166,z+4,2.01)
    box(234,167,52,13,1,17,gelo)
    box(234,168,56,11,.93,2,laranja)
    box(234,168,52,8,.93,1,aco)
    for x in (218,239):garrafa(x,150,116,1.1,musgo)
    for x in (277,375):
        for y in (121,137):box(x,y,23,5,4,46,aco)
    box(326,121,47,105,27,4,zinco)
    tambor(290,123,49,.98)
    for x in (321,334,347):
        garrafa(x,125,49,1.29,ferro if x!=334 else madeira)
    for j in range(5):
        box(320,130,2.32+j*4.36,31,20,4.1,creme,-.15+j*.05)
    shadow(323,129,.31,66,17,.48)


def beliche():
    # Chapas leves, varões, dois travesseiros e lençol pendente.
    for x in (515,610):
        for y in (204,258):
            cylinder(x,y,0,2.35,239,ferro,8)
            ball(x,y,238,3.01,2.16,3,zinco,7,3)
    for j,z in enumerate((23,106,188)):
        box(562,231,z,103,64,7,painel)
        box(562,231,z+6,98,59,7,gelo)
        box(561,257,z,97,4,3,aco)
        box(562,228,z+12,94,56,8,0xbcb7a8)
        ball(591,239,z+17,17,14,6,creme,11,5)
        box(536,223,z+17,40,54,5,0xc6bba4,.1)
        for linha in range(3):
            y=210+linha*14
            beam((516,y,z+19.91),(555,y+2,z+19.91),.84,0x8e877d,6)
        if j==2:
            for i in range(6):
                y=202+i*10
                quad((515,y,z+16),(515,y+9.97,z+16),(511,y+10,z-12+i),
                     (511,y,z-8-i),tint(creme,.89+.067*(i%3)))
    for j in range(8):
        z=11+j*24
        beam((610,203,z),(610,258,z),2.25,aco)
    shadow(563,225,.23,71,39,.55)


def passadeira():
    box(111,295,.35,166,68,1.18,vinho,-.41)
    box(111,295,1.12,159,62,.56,creme,-.41)
    box(111,295,1.61,147,55,.47,0x923224,-.41)
    box(111,295,1.94,122,27,.22,0xb45930,-.41)
    for i in range(6):
        x=58+i*21
        y=309-i*5.32
        quad((x-9,y,2.21),(x-3,y-7,2.21),(x+9,y,2.21),(x+3,y+7,2.21),tabua)
    for i in range(23):
        x=57+i*6.3
        y=346-i*1.65
        beam((x,y,1.3),(x+4,y+5,1.3),1,creme)


def ogro2():
    piso(640,384)
    parede((43,176),(392,109),222)
    parede((464,114),(652,165),233)
    parede((49,202),(39,57),245,painel)
    escora(24,231,311,34)
    vao(427,140,62,124)
    # Cortina cor de vinho com emblema amarelo do esconderijo.
    for j in range(6):
        x=396+12*j
        box(x,145,141,12,4,54-(j%2)*8,
            0x712127 if j%2 else rubi)
    for s in (-1,1):
        tri((425,149,139),(426+s*17,149,153),(426+s*9,149,135),luz)
    box(425,149,129,17,1,3,amarelo)
    cozinha()
    beliche()
    passadeira()
    box(409,370,23,122,49,45,ferro,.22)
    box(409,370,46,125,50,4,creme,.22)
    for i,c in enumerate((vinho,aco,painel,madeira)):
        garrafa(382+i*18,367,48,.9+(i%2)*.37,c)
    caixa(323,365,0,.86,2)
    salvar('ogro2',640,384)


if __name__=='__main__':
    ogro2()

