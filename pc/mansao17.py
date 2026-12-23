"""YAKA17 · Sala da lareira. Gerar com python -B pc/mansao17.py."""
from mansao13 import *


def luminaria(x,y,h,s):
    beam((x,y-17,h),(x,y,h),2.1,bronze)
    beam((x,y-7,h),(x,y-3,h),7,nogueira,12)
    ponto((x,y,h),4.6*s,bronze)
    for a in (-1,1):
        cabo([(x,y,h),(x+10*s*a,y,h+3*s),(x+13*s*a,y,h+14*s)],1.42*s,dourado)
        cylinder(x+13*s*a,y,h+12*s,2*s,5*s,cobre,9,4*s)
        ball(x+13*s*a,y,h+20*s,s*6,s*4,s*6,ouro,13,7)
        ball(x+13*s*a-.5*s,y+1*s,h+21.65*s,s*5.6,s*3.7,s*5.6,0xfffce9,13,7)


def vitral(p,j):
    x,y=j,3
    casco(p,x,y,102,282,4,6,nogueira)
    metal(p,x-4,y+269,111,17,11,ocre,3)
    placa(p,x+4,y+4,94,265,0x14233c,11)
    for i in range(4):
        for h in range(7):
            cor=mix(0x213455,0x466897,h/6)
            metal(p,x+6+23*i,y+7+h*37,21.7,35,12,tint(cor,u(.81,1.13)),1.31)
        placa(p,x+4+23*i,y+7,1.65,259,bronze,14)
    for s in [7,19,26]:
        a=x+s
        quad(p(a,63,13),p(a+13,63,13),p(a+51,148,13),p(a+36,148,13),0x507e9b)
    for k in range(8):
        placa(p,x+4,y+5+k*37,94,2,ocre,14.14)
    for a in [x+2,x+48,x+93]:
        casco(p,a,y+1,6,267,10,7,carvalho)
        placa(p,a,4,1,265,dourado,17.1)
    casco(p,x,93,103,6,11,9,carvalho)
    ponto(p(x+48,91,20),3,dourado)


def adornos(p,d,w):
    casco(p,d,0,w,82,3,15,carvalho)
    for k in range(3):
        painel(p,d+k*w/3,3,w/3,74,carvalho,18)
    casco(p,d-2,80,w+4,8,3,17,ocre)
    casco(p,d-2,0,w+4,5,3,18,nogueira)


def sala():
    vazio(640,512)
    piso((1,522),(140,252),(493,252),(643,522),22,
         lambda x,y:.93+.29*cos(.013*(x-315)),0x955f40)
    postura=0x566484
    p,w=parede((2,516),(142,255),653,postura,0,True,[(259,79,121,False)],348)
    adornos(p,365,86)
    # Arandela sobre a porta esquerda.
    x,y,z=p(289,163,16)
    luminaria(x,y,z,.79)
    p,w=parede((142,255),(493,255),348,postura,0,True)
    for x in [37,241]:adornos(p,x,71)
    lareira(p,119,111,84)
    # Friso em pedra, medalhão dourado e lamparinas.
    casco(p,108,86,132,14,8,21,0xd8c8ae)
    for k in [111,127,143,159,183,199,215,231]:
        ornamento(p,k+3,94,5,bronze,29.3)
    for x,c in [(113,ocre),(230,ocre)]:
        for j in range(10):placa(p,x+1,9+j*6,11,.77,c,22.6)
    luminaria(316,267,124,1.09)
    p,w=parede((493,255),(636,518),348,postura,0,True,(),653)
    vitral(p,70)
    vitral(p,203)
    tapete((205,309),(412,309),(473,482),(138,482))
    salvar('mansao17',640,512)


if __name__=='__main__':
    sala()
