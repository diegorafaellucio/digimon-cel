"""MAYO10, praia do lago com placa de pesca e máquina de vendas."""
from mata5 import *


def posto(x,y,z):
    def bloco(dx,dy,h,w,d,alt,c):box(x+dx,y+dy+.8*z,z+h,w,d,alt,c)
    bloco(0,0,33,41,19,66,0x135785)
    bloco(0,0,66,43,20,3,0xcfebe6)
    bloco(0,10,38,36,2,44,escuro)
    bloco(0,11,12,24,1,6,0x111b31)
    bloco(0,12,10,24,1,1,aco)
    for j in range(3):
        h=25+j*14
        bloco(0,11,h,35,3,1.43,estanho)
        for i in range(5):
            c=[0xe3553c,mel,0x3cae9d,0x4b8bc9,0xce5698][(i+j)%5]
            cylinder(x+i*6-12,y+12+.8*z,z+h,2.11,7,c,8)
            cylinder(x+i*6-12,y+12+.8*z,z+h+7,1.71,1.08,aceso,8)
            bloco(i*6-12,14,h+3,3,.41,2,aceso)
    bloqueio=[(x-47,y-16,z+22),(x-47,y-12,z+3),(x-19,y-6,z+3)]
    cano(bloqueio,4.7)
    cano([(x+17,y-4,z+9),(x+36,y-7,z+8),(x+49,y-11,z+46),(x+74,y-22,z+61),(x+79,y-56,z+72)],3,aco)
    for i in range(10):
        a=i*tau/10
        def aro(t):return p(x-47+10*cos(t),y-11+10*sin(t),z+29-10*sin(t))
        beam(aro(a),aro(a+tau/10),1.8,0xdb5232,6)
        if i%2==0:beam(aro(a),p(x-47,y-11,z+29),.99,bronze)
    shadow(x,y+.8*z,z+.11,35,12,.49)


def placa(x,y,z):
    # Um peixe e um anzol gravados na placa marcam a célula 82.
    def tab(i,h,w,d,c,fr=0):box(x+i,y+.8*z+fr,z+h,w,1.4,d,c)
    tab(0,38,118,77,casca)
    tab(0,39,111,69,0xffdfa3,1.8)
    for lado in [-1,1]:
        tab(50*lado,40,2.4,63,ouro,3)
        for k in [-1,1]:
            porca(x+54*lado,y+.8*z+4,z+40+k*31,1.69)
    def v(dx,h):return (x+dx,y+.8*z+4,z+h)
    ball(*v(-10,43),21,2.7,12,0x21768b,12,6)
    ball(*v(-20,46),3,3,3,aceso,8,5)
    ball(x-20,y+.8*z+7,z+46,1.4,1,1.4,escuro,7,4)
    tri(v(7,44),v(19,56),v(19,32),0x358698)
    for i in range(3):
        tab(-5,18+3*i,51-i*6,1.31,0x508799,3.6)
    for i in range(12):
        a=i*.273
        def gancho(t):return v(33+9*cos(t),35-11*sin(t))
        beam(gancho(a),gancho(a+.273),1.8,ferrugem)
    beam(v(42,35),v(42,59),1.87,ferrugem)
    tri(v(20,29),v(29,29),v(24,41),ferrugem)
    tab(39,61,9,4,ferrugem,4)


def pesqueiro():
    beira=[(-20,205),(188,238),(255,226),(338,256),(478,265),(569,281),(667,312),
           (726,306),(794,323)]
    mar(beira,640,768,True)
    def praia(x,y):
        t=y-107-.11*x+19*sin(.016*x)+9*sin(.201*x+.141*y)+5*sin(.58*x-.14*y)
        return mix(quintal(x,y),mix(0xf9df9f,0xe4ae69,(y-189)/141),(t+9)/13)
    campo([(-20,-13),(794,-13)]+beira[::-1],praia,pasto=lambda x,y:y<98+.08*x)
    topo=[(-19,266),(44,249),(92,197),(87,79),(163,58),(256,64),
          (370,51),(466,61),(594,38),(709,46),(798,42)]
    borda(topo,320,0x8e674b,True)
    for y in range(43,232,29):
        pedra(34,y,0,48,30,u(63,125),pick(pedras))
    posto(310,89,0)
    placa(524,58,0)
    mata([(739,111,1.04),(775,128,1.31),(695,42,.74)])
    moitas([(699,94),(742,109),(776,112),(178,68),(217,69)],.74)
    cano([(33,279,-6),(26,210,18),(68,113,58),(61,24,117)],8,ferro)
    for i,(x,y,w,h) in enumerate([(57,568,71,9),(125,506,53,34),(198,526,66,27),
                                  (19,446,91,48),(169,385,9,49),(-7,381,34,23)]):
        cano([(x,y,-8),(x+6,y-h+8,13),(x+.67*w,y-h,19),(x+w,y-12,-8)],8 if i!=1 else 4.5)
        for j in range(2):ring(x,y,-6.1,13+j*5,.69,0x6ccdca,16)


if __name__=="__main__":
    inicio(10)
    pesqueiro()
    salvar("mata10",768,640)
