"""OMOC05 · Salão das três portas. Gerar com python -B pc/brinquedo5.py."""
from brinquedo4 import *


def corredor():
    vazio(384,256)
    # Nas três saídas as cores azuis vêm dos degraus, sem inserir bloqueios
    # sobre os ladrilhos do evento 81, 82 e 83.
    def p(i,j):
        q=j/24
        x=200-q*71+(i-18)*(8.05+4.4*q)
        y=98+q*(87+66*q)+(x-180)*.118
        return x,y
    for j in range(0,24,3):
        for i in range(-2,38,4):
            if j>=21 and i not in (10,14,18,22):continue
            if j>=18 and i>29: continue
            c=folha if i<1 or i>=34 else rubi
            if 6<=i<=26 and j<21:
                c=sol if ((i-6)//4+j//3)%2 else rubi
            ladrilho(p,i,j,c)
    y=lambda x:99+.118*(x-171)
    arcos=[(80,146),(164,236),(253,328)]
    pilares=[(63,80),(146,164),(236,253),(328,348)]
    for i,(a,b) in enumerate(arcos):
        if i==1:
            escada((a,y(a)-2),(b,y(b)-2),3,7,False)
            quad((168,80,0),(242,90,0),(243,90,140),(168,80,140),0x08142d)
        else:
            escada((a,y(a)-4),(b,y(b)-4),6,7,True)
    for a,b in pilares:
        painel((a,y(a)),(b,y(b)),161,padrao=True)
    painel((63,y(63)),(348,y(348)),177,98,True)
    # Grampos cromados no topo das molduras, barras de ligação no cabeçalho.
    for a,b in arcos:
        p1=(a,y(a),98)
        p2=(b,y(b),98)
        beam(p1,p2,1.37,0x183a77)
        for k in (a+3,b-3):ponto((k,y(k)+1,104),1.27,zinco)
    painel((-25,181),(63,y(63)),256,padrao=True)
    painel((348,y(348)),(390,270),321,padrao=True)
    for a,b in arcos:
        shadow((a+b)*.5,y((a+b)*.5),.52,36,12,.3)
    salvar("brinquedo5",384,256)


if __name__=="__main__":
    corredor()
