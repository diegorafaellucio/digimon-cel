"""ICSA01, átrio de Angemon. Gerar com python -B pc/santuario1.py.

A estátua é o ator 142 em (418,140). O pedestal baixo deixa os eventos
51 e 52 acessíveis em todos os estados da missão.
"""
from santuario import *


def abside():
    # Vidraça radial no ponto onde a luz incide no espelho de gelo.
    for j in range(72):
        x0=10*j-38
        luz=max(0,1-abs(x0-444)/314)
        c=mix(0x375282,0xdafdfb,luz**1.37)
        def v(x,t):return x+(x-440)*t*.5,59,164*t
        quad(v(x0,0),v(x0+10,0),v(x0+10,1),v(x0,1),tint(c,u(.95,1.05)))
        if j%3==0:
            beam(v(x0,0),v(x0,1),.8,mix(placa,neve,luz))
    for r in (59,67,89,94):
        for j in range(20):
            def v(i):return 423+r*cos(i*pi/20),63,5+r*sin(i*pi/20)
            beam(v(j),v(j+1),1.8 if r%2 else .85,mel if r==67 else bruma)
    for d in (-1,1):
        x=423+123*d
        for i in range(5):
            y=69+4*i
            cristal(x+d*i*9,y,4,9,143-18*i,d*(9+i*9),pick([aura,bruma,gelo]))
    for j in range(4):
        z=3+4*j
        laje([(329+5*j,64),(543-7*j,64),(510-6*j,116-6*j),(342+6*j,116-6*j)],
             gelo if j%2 else bruma,z,5,passo=16)


def atrio():
    laje(ret(-17,-18,668,401),lago,0,0,borda=False,passo=19)
    abside()
    for d in (-1,1):
        for i in range(3):
            z=6*(i+1)
            if d<0:
                q=[(-22,34),(309-7*i,34),(257-6*i,111-4*i),(251-8*i,127-4*i),
                   (243-7*i,144-4*i),(184-3*i,151-4*i),(8,209-6*i),(-25,212-6*i)]
            else:
                q=[(535+7*i,49),(686,49),(673,196-4*i),(609+4*i,193-4*i),
                   (613+4*i,143-3*i),(593+7*i,121-5*i),(587+6*i,103-3*i)]
            laje(q,bruma if i%2 else gelo,z,7,passo=17)
    for x,y in [(5,109),(58,137),(81,91),(130,73),(177,110),(226,73),
                (241,76),(269,53),(632,147),(608,77),(574,56)]:
        with reflexo(0,lago,135):
            coluna(x,y,.54+.002*(y-63),217,18)
    # Seis nichos de luz em duas fileiras, no nível do piso.
    for i in range(3):
        v=1+i*.16
        for x in [352-41*i,479-36*i]:
            y=138+26*i
            q=[(x-24*v,y-6*v),(x+21*v,y-5*v),(x+9*v,y+7*v),(x-39*v,y+6*v)]
            for w,c in [(1,placa),(.91,gelo),(.83,aura),(.74,bruma)]:
                a=[entre((x,y),p,w) for p in q]
                quad(*[(*pt,1.7-w) for pt in a],c)
            contorno(q,1.28,1.5,neve)
            for j in range(4):
                x0=x+u(-22,12)*v
                z=u(1,7)
                tri((x0,y,.1),(x0+2,y,.1),(x0-2,y+u(16,44),.11),gelo)
    for r,w,c in [(29,4,prata),(26,2,ouro),(21,1.5,aura)]:
        anel(418,139,1.6,r,w,c,.38)
    disco(418,139,1.42,22,9,bruma)
    for j in range(2):
        laje([(273+j*12,409),(383+10*j,306+j*5),(461+8*j,305+4*j),
              (466+8*j,276+6*j),(673,286+5*j),(680,415)],bruma if j else gelo,7+j*6,8,passo=16)
    coluna(568,338,1.43,458,13)
    for x,y in [(39,97),(199,90),(615,109),(501,328),(625,344)]:
        geodo(x,y,18 if y<140 else 13,.84 if y<140 else 1.34)
    for _ in range(54):
        x,y=u(35,537),u(139,378)
        brilho(x,y,1.1,u(.56,1.77))
    salvar("santuario1",640,384)


if __name__=="__main__":
    atrio()

