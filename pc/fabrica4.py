"""Passarela de guarda FACT04, área 155. Gerar com python -B pc/fabrica4.py."""
from fabrica3 import (base,chapa,grade,torre,curva,flange,veneziana,porca,
                      parafuso,medidor,alerta,viga,ferro,aco,zinco,menta,
                      painel,latao,cobre,laranja,noite,amarelo,creme,gelo)
from scene import shadow,quad,beam,box,cylinder,ring,tint
from loja2 import salvar


def ponte():
    # A catraca corre na direção da saída 52. O lacre circular é o
    # rebaixo da plataforma que conecta o corredor ao edifício.
    box(467,157,-6,208,71,12,ferro)
    box(466,156,-2,209,68,4,zinco)
    for y in (123,187):
        box(460,y,1,166,3,3,gelo)
        for j in range(6):porca(390+26*j,y,2.5)
    box(503,155,.24,113,41,.47,aco)
    cylinder(458,155,0,49,.87,ferro,34)
    cylinder(458,155,.9,45,.4,aco,34)
    ring(458,155,1.3,39,.71,painel,30)
    cylinder(458,155,1.4,30,.37,zinco,32)
    cylinder(458,155,1.8,9,.47,ferro,16)
    cylinder(458,155,2.3,6.16,.64,amarelo,12)
    for y in (134,176):
        box(513,y,1.45,49,2.11,1.85,painel)
        box(516,y,2.44,30,.91,.25,menta)
    for j in range(5):
        x=532+j*3
        quad((x,127,1.35),(x+2,127,1.35),(x+9,184,1.35),(x+7,184,1.35),
             amarelo if j%2==0 else noite)
    # Estrado com degraus de aço na célula do vigia.
    box(343,156,-1,58,78,3.5,ferro)
    box(343,156,1,53,74,.61,zinco)
    for j in range(12):
        y=127+j*5.1
        box(343,y,1.48,36,3.84,.76,painel)
        box(343,y+.5,1.95,36,1.22,.26,gelo)
    for x in (322,366):
        for y in (121,189):
            porca(x,y,1.32,1.98)


def portao():
    # Moldura industrial, com leves chanfrados sobre o batente.
    box(618,167,38,95,67,92,noite)
    box(619,134,107,96,94,59,zinco)
    for x in (591,624):
        box(x,219,75,23,64,203,ferro)
        for i in range(11):
            z=i*17-17
            cylinder(x,249,z,14.5,16.51,aco,12)
            ring(x,249,z+2,14.82,1.9,zinco,16)
        for z in (0,138):
            cylinder(x,249,z,17,19,latao,12)
        box(x,249,154,34,39,9,zinco)
        for y in (238,260):
            for ix in (-8,8):
                porca(x+ix,y,159,1.88)
    for x in (577,605,640):
        box(x,189,131,8,8,101,gelo)
        for z in (117,162):parafuso(x,193,z)
    box(609,193,89,79,12,12,ferro)
    alerta(609,199,90,61,6)
    box(609,197,102,52,6,4,menta)
    box(573,146,44,6,49,99,aco)
    for x in (492,516):
        curva([(x,99,-109),(x,97,125),(x+15,107,152)],10.21,aco)
        for j in range(9):
            flange((x,98,18*j-45),(x,98,151),10,zinco)
        curva([(x,236,-132),(x,242,-21),(571,242,-21),(596,266,-48)],8,aco)
        flange((x+18,242,-21),(565,242,-21),8)
    for y in (64,79,97):
        curva([(401,y,-113),(431,y,-81),(481,y,-81),(493,y,-23)],7.2,cobre)
    for j in range(3):
        box(461+j*32,381,-56,13,18,111,painel)
        beam((461+j*32,381,-88),(493+j*32,381,-17),3,aco,8)


def fabrica4():
    base(640,384)
    # Reaparece à esquerda o mesmo silo da praça e a passarela para oeste.
    torre(-548,-104)
    chapa([(181,29),(316,31),(313,163),(139,163)])
    chapa([(24,160),(313,159),(307,354),(33,354)],0xd7c4a7)
    grade([(109,-11),(168,1),(141,153),(29,161)])
    grade([(322,34),(407,32),(423,111),(318,120)])
    grade([(318,193),(436,202),(465,357),(311,354)])
    chapa([(148,-41),(471,-32),(473,31),(164,34)],0xbaab93)
    for a,b in [((14,162),(311,161)),((312,34),(311,353)),((118,353),(307,353)),
                ((166,31),(469,31)),((152,123),(141,162))]:
        viga(a,b,3.18)
    for i in range(7):
        x=190+i*41
        box(x,-5,19,39,25,48,tint(aco,.69+.08*(i%3)))
        if i in (2,3,4):veneziana(x,5,25,32,36,8)
        else:
            box(x-8,8,16,9,4,27,ferro)
            box(x-8,10,14,5,2,10,latao)
        shadow(x,18,.2,21,7,.44)
    # O conjunto de tubos em primeiro plano fica abaixo da faixa de
    # encontro, sem cobrir a portaria nem os três pontos de patrulha.
    box(-30,266,14,134,80,29,ferro,-.37)
    cylinder(2,264,28,57,38,zinco,24,50)
    ring(2,264,47,53,3.2,latao,22)
    curva([(-55,405,31),(141,405,31),(217,419,31),(262,440,6)],34.23,zinco,22)
    for x in (107,127,145):
        beam((x,405,31),(x+7,405,31),38,ferro,20)
        beam((x+3,405,31),(x+7,405,31),39,zinco,20)
    curva([(6,296,45),(59,296,45),(59,365,43),(118,387,30)],9.2,ferro)
    flange((42,296,45),(85,296,45),9.2)
    ponte()
    portao()
    salvar('fabrica4',640,384)


if __name__=='__main__':
    fabrica4()

