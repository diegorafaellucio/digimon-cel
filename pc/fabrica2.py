"""FACT02, rua entre o cais e a praça da fábrica. Gerar com python -B pc/fabrica2.py."""
from math import sin,cos,pi,tau,hypot
from random import Random
from fabrica3 import (base,chapa,grade,curva,flange,veneziana,porca,
                      parafuso,medidor,alerta,viga,ferro,aco,zinco,menta,
                      painel,latao,cobre,laranja,noite,amarelo,creme,gelo,interp)
from scene import shadow,tri,quad,beam,box,cylinder,ball,ring,tint
from loja2 import salvar, scene
import struct


def asfalto():
    # Faixas desgastadas sobre a rua em L. O passeio e as grades laterais
    # mantêm o corredor livre nas posições das duas patrulhas.
    for pontos in [[(27,333),(321,349),(459,500),(-70,477)],
                   [(-23,440),(462,483),(400,679),(-35,592)],
                   [(247,203),(478,227),(428,498),(195,444)]]:
        chapa(pontos,0x858887,.017,False)
    def linha(a,b,r,cor):
        dx,dy=b[0]-a[0],b[1]-a[1]
        norma=hypot(dx,dy)
        x,y=r*dy/norma,-r*dx/norma
        quad((a[0]-x,a[1]-y,.16),(a[0]+x,a[1]+y,.16),
             (b[0]+x,b[1]+y,.16),(b[0]-x,b[1]-y,.16),cor)
    for pontos in [[(22,502),(357,574),(398,553),(425,406)],
                   [(66,365),(237,397),(262,392),(289,333)]]:
        for a,b in zip(pontos,pontos[1:]):linha(a,b,2.85,0xe4d4ab)
    for a,b,n in [((37,423),(305,475),8),((314,467),(394,238),7)]:
        for j in range(n):
            linha(interp(a,b,j/n),interp(a,b,(j+.63)/n),2.59,creme)
    r=Random(153)
    for _ in range(2400):
        x,y=r.uniform(18,411),r.uniform(223,581)
        if y>551+(x-287)*.21 or (y<358 and x<265):continue
        tri((x,y,.18),(x+r.uniform(1.1,6.81),y+.6,.19),(x+2,y-.55,.17),
            tint(0x818580,r.uniform(.84,1.18)))
    grade([(444,115),(603,121),(591,185),(435,157)])
    grade([(398,109),(445,124),(429,163),(382,197)])
    grade([(378,180),(438,156),(421,228),(355,219)])
    chapa([(417,52),(555,51),(610,122),(394,111)])
    chapa([(442,156),(560,173),(543,233),(419,226)],0x8d8b82)
    grade([(470,222),(594,243),(581,378),(447,362)])
    chapa([(450,359),(578,375),(556,536),(429,515)],0x969288)
    grade([(428,517),(593,539),(577,611),(418,557)])
    chapa([(417,560),(549,591),(551,683),(402,643)],0xc4b498)
    for a,b in [((476,224),(440,397)),((446,364),(398,658)),
                ((412,675),(27,588)),((431,515),(568,538))]:
        viga(a,b,4.62,0x945032)
    curva([(491,627,-133),(491,566,-23),(536,565,-23),(581,570,-46)],7.64,amarelo)
    flange((510,565,-23),(541,565,-23),7.64)
    curva([(472,212,-122),(473,210,-26),(525,218,-26),(529,346,-19)],13,zinco)
    flange((512,216,-26),(544,218,-26),13)


def predio():
    # Quina chanfrada do depósito. O cano de drenagem desce à esquerda
    # do traçado da rua e desemboca junto à sarjeta.
    perfil=[(87,124),(276,155),(264,246),(232,377),(212,386),(111,365)]
    for i in range(len(perfil)):
        a,b=perfil[i-1],perfil[i]
        c=[0x818887,aco,0x858a7c,0xa6a897,0xbfc2af,0xadae99][i]
        for z,h,c1 in [(-4,17,ferro),(12,227,c),(239,9,aco),(248,14,zinco)]:
            quad((*a,z),(*b,z),(*b,z+h),(*a,z+h),c1)
        tri((*a,262),(*b,262),(179,251,262),tint(c,1.12))
        beam((*a,7),(*a,251),4.74,zinco)
        beam((*a,258),(*b,258),3.16,ferro)
    shadow(167,359,.3,106,35,.61)
    # Caixa de ventilação no telhado e chaminé metálica de topo aberto.
    box(147,321,291,102,35,58,gelo,.14)
    veneziana(162,342,291,60,40,13)
    box(106,342,286,23,8,38,aco)
    for x in (102,119):
        curva([(x,342,286),(x,368,282),(x+18,374,142),(x+61,374,108)],6.16,aco)
        flange((x,352,284),(x,368,282),6.16,ferro)
    for z,r,h,c in [(256,27,7,ferro),(263,19,52,0x948373),
                    (315,21,4,zinco),(319,18,.54,noite)]:
        cylinder(220,317,z,r,h,c,18)
    ring(220,317,319,19.6,1.73,latao)
    curva([(220,338,290),(252,341,254),(259,337,157),(273,322,145)],3.86,ferro)
    # Abraçadeiras, relógio e sinal luminoso na face principal.
    for x in (125,210):
        box(x,373,164,8,16,158,aco,.17)
        for z in (96,173,239):parafuso(x,381,z,2.55)
    box(165,377,150,52,12,78,0x929891,.16)
    medidor(162,385,166,13)
    alerta(164,385,129,32,6)
    for j in range(2):
        x=227+10*j
        curva([(191,376,100+j*9),(x,387,84+j*8),
               (x+12,327,73),(277+j*10,307,68),(278+j*10,307,3)],5.2,cobre if j else aco)
        flange((x+8,347,76),(x+12,327,73),5.21,ferro)
    for h in (45,98):
        curva([(112,318,h),(127,369,h),(151,374,h),(152,363,h)],7,aco)
    for x in (136,195):
        for y in (78,216):
            parafuso(x,378,y,1.8)
    for y in (177,198):
        curva([(301,y,57),(315,y-17,75),(315,y-22,125),(340,y-22,125)],5,zinco)
        flange((315,y-22,97),(315,y-22,120),5,ferro)
    for c,x,y in [(0x455269,286,399),(0x414858,339,337),(0x5d6167,287,529)]:
        for k in range(3):
            box(x,y+3.4*k,.25,21,2.18,.34,c,.27)
    # Derivações do tubo mestre que passam entre o depósito e o silo.
    curva([(213,304,230),(238,281,209),(245,268,181),(309,268,181),(343,152,153)],12,zinco)
    flange((275,268,181),(314,268,181),12)
    for i in range(2):
        y=234+17*i
        curva([(233,y,36),(266,y,36),(295,y,36),(302,y,8)],6.73,
              0xd13926 if i==0 else amarelo)
        flange((282,y,36),(316,y,36),6.73,ferro)
    # Fundo avermelhado com três condutos dobrados sobre a fachada.
    box(310,108,122,171,140,271,0x8f4631,.22)
    for k in range(3):
        y=184+k*3
        z=190+k*17
        curva([(205,y-20,z),(373,y,z-18),(369,y,6)],5,cobre)
        flange((369,y,87+k*14),(369,y,32),5)
    curva([(342,145,153),(365,160,147),(365,174,121)],7.03,aco)
    box(478,26,88,129,63,203,ferro)
    veneziana(474,58,68,78,44,10)
    medidor(471,63,24,11)
    for x in (431,507):
        cylinder(x,58,2,8,45,aco,12)
        ring(x,58,46,8,1.06,zinco)
    # Entrada do cais no canto oeste.
    box(27,283,215,137,134,437,painel)
    for i in range(4):
        x=i*29
        box(x,351,231,4.71,6.13,421,aco)
        for z in range(126,410,52):
            parafuso(x,355,z)
    box(40,354,41,81,20,92,noite)
    box(37,364,98,81,4,15,zinco)
    for x in (4,72):
        box(x,366,48,8,10,94,aco)
    alerta(36,367,98,54,7)
    box(38,365,84,55,6,3,menta)


def reservatorio():
    # Silo no lado oposto, entre a ponte estreita e a grade do passeio.
    inicio=len(scene._faces)
    x,y=588,278
    for z,r,h,t,c in [(-24,57,61,56,ferro),(37,54,149,58,zinco),
                      (186,63,42,72,aco),(228,73,29,64,0xa7a7a1),
                      (257,64,23,38,zinco)]:
        cylinder(x,y,z,r,h,c,22,t)
    for z,r in [(41,55),(85,56),(134,57),(186,62),(231,72),(257,64)]:
        ring(x,y,z,r,2.68,ferro)
    for a in (.28,.98,1.87,2.64):
        beam((x+55*cos(a),y+33*sin(a),41),
             (x+58*cos(a),y+35*sin(a),188),4.3,aco)
    cylinder(x,y,280,18,12,ferro,16)
    cylinder(x,y,292,19,3,zinco,16)
    for k in range(8):
        porca(x+14*cos(k*pi/4),y+8*sin(k*pi/4),295)
    curva([(527,291,168),(514,281,132),(519,248,81),(493,248,21)],7.88,aco)
    flange((506,248,51),(493,248,21),7.88)
    curva([(613,310,138),(627,323,114),(627,323,16)],11,latao)
    # Em vista ortográfica, o extremo da saída 51 passa por trás do
    # silo. Rebaixar a cobertura evita esconder o caminho de retorno.
    for i in range(inicio,len(scene._faces),40):
        for j in (i,i+12,i+24):
            x,y,z=struct.unpack_from("<fff",scene._faces,j)
            struct.pack_into("<fff",scene._faces,j,583+(x-588)*.84,y+29,z*.43)
    box(637,571,143,88,222,295,ferro,.02)
    for x in (598,621):
        curva([(x,690,5),(x,690,219),(x+3,665,235)],7.42,aco)
        for z in range(42,215,45):flange((x,690,z),(x,690,z+47),7.62)
    for x in (604,633):
        box(x+5,572,292,19,222,8,zinco)
        for k in range(13):
            box(x+5,476+14*k,297,18,6,3,painel)


def bombas():
    # Bombas geminadas em primeiro plano. O comprimento da plataforma evita
    # ocultar o encontro mais ao sul, em (385,601).
    inicio=len(scene._faces)
    box(114,740,21,334,149,83,ferro,.31)
    box(114,740,62,331,150,8,aco,.31)
    for j in range(2):
        x,y=52+j*106,684+j*31
        for z,r,h,c in [(61,48,13,ferro),(74,43,54,0xc7bda4),(128,46,6,zinco),
                         (134,41,7,ferro),(141,35,6,aco)]:
            cylinder(x,y,z,r,h,c,18)
        ring(x,y,144,34,2.32,zinco)
        for a in range(8):
            px,py=x+39*cos(a*pi/4),y+23*sin(a*pi/4)
            porca(px,py,134,2.05)
            beam((px,py,74),(px,py,130),1.87,ferro)
        curve=[(x+27,y,115),(x+74,y,115),(x+97,y+32,106),(x+97,y+32,55)]
        curva(curve,11.3,aco)
        flange((x+57,y,115),(x+74,y,115),11.3)
    cylinder(52,684,147,24,75,aco,20)
    ring(52,684,222,23,2.81,zinco)
    cylinder(52,684,222,20,1.22,noite,18)
    cylinder(158,715,147,20,5,zinco,16)
    ring(158,715,152,16,2,ferro)
    curva([(-20,741,108),(223,762,91),(223,776,17)],6,cobre)
    curva([(121,755,51),(115,743,108),(275,761,106),(295,745,93),(295,741,29)],4.97,cobre)
    for i in range(inicio,len(scene._faces),40):
        for j in (i,i+12,i+24):
            x,y,z=struct.unpack_from("<fff",scene._faces,j)
            struct.pack_into("<fff",scene._faces,j,x,y+37,z*.75)
    box(135,744,-4,368,187,31,ferro,.31)
    box(419,819,35,284,126,81,aco,.21)
    cylinder(419,825,74,60,7,ferro,24)
    ring(419,825,82,49,4.57,zinco,26)
    for j in range(2):
        porca(306+j*21,756,78,5)


def fabrica2():
    base(640,768)
    asfalto()
    predio()
    reservatorio()
    bombas()
    salvar('fabrica2',640,768)


if __name__=='__main__':
    fabrica2()

