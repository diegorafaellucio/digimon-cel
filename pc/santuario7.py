"""ICSA07, galeria dos espelhos. Gerar com python -B pc/santuario7.py."""
from santuario import *


def espelho(x,y,w,h):
    # Painéis chanfrados com riscos inclinados de luz e moldura de prata.
    box(x,y,h/2,w,7,h,fundo)
    box(x,y+5,h*.5,w-8,4,h-10,placa)
    for i in range(8):
        a=x-w*.5+7; b=x+w*.5-7
        z=7+i*(h-14)/8
        t=7+(i+1)*(h-14)/8
        quad((a,y+8,z),(b,y+8,z),(b,y+8,t),(a,y+8,t),mix(lago,bruma,i/9))
    for j in range(3):
        k=x+(j-1)*w*.21
        quad((k-9,y+9,8),(k-6+j,y+9,8),(k+15+j,y+9,h-8),(k+12,y+9,h-8),neve)
    for d in (-1,1):
        box(x+d*(w/2-3),y+7,h/2,3,4,h,prata)
    for z in (5,h-3):box(x,y+8,z,w,6,4,ouro)
    cristal(x,y+10,h-13,6,21,0,aura)


def galeria():
    abismo(768,640)
    q=[(203,72),(725,72),(743,211),(398,211),(398,407),(706,407),
       (762,620),(-5,620),(49,407),(153,407)]
    via(q,c=0x41628c)
    laje([(-10,-40),(773,-40),(741,82),(185,82),(143,400),(-9,442)],lago,8,540,1.25)
    # Painel norte, abertura no alto à esquerda e poço lateral.
    for j in range(6):
        k=325+64*j
        with reflexo(0,placa,91):espelho(k,61,58,75)
    for x in (275,687):geodo(x,63,8,.74)
    laje([(412,233),(763,233),(782,369),(414,369)],0x43679b,-32,283,.79)
    for x in (446,555,664):
        chip(x,266,-32,55,31,ferro)
        for j in range(5):
            faixa((x-16+j*7,282),(x+j*7,352),-31,1.27,lago)
    for x in (439,715):
        geodo(x,344,-32,1.23)
    for x in (33,94):
        geodo(x,386,8,1.56)
    # Escadaria principal a oeste da galeria.
    for j in range(11):
        z=10+j*8
        x=190-12*j
        box(x,108,z*.5,12,82,z,placa)
        box(x,108,z,12.2,83,1.12,bruma)
        for d in (-1,1):box(x,108+d*34,z+1,12.2,2,1.18,ouro)
    for j in range(4):
        x=157-j*10; y=174+65*j
        if j%2:farol(x,y,.87,8)
        else:geodo(x,y,8,.89)
    for x,y,c in [(680,163,violeta),(650,537,mel)]:portal(x,y,32,c)
    for y,x,r in [(120,217,13),(321,273,44),(528,276,54)]:floco(x,y,r)
    for x in (419,492,565,638):
        faixa((x,189),(x+15,182),.63,2.4,aura)
        faixa((x,175),(x+15,182),.63,2.4,aura)
    salvar("santuario7",768,640)


if __name__=="__main__":
    galeria()

