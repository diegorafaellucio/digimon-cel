"""YAKA24 • Biblioteca do alçapão. Gerar com python -B pc/mansao24.py."""
from mansao23 import *


def biblioteca():
    rng.seed(64)
    v=camera(768,512,(2300,-1050,-370),(-350,-50,0),737,(36.8,65.9),(0,-1),(1,0))
    der=local(v,29.21,0,0,pi/2)
    esq=local(v,0,27.47,0,-pi/2)
    assoalho(v,29.21,27.47,1.1,True)
    painel(v,29.21,18,0xb08d67,1.3)
    painel(der,27.47,18,0x94736a,1.3)
    painel(esq,27.47,18,0x90716a,1.3)
    portal(v,21.42,5.28,7.61)
    luminaria(v,21.42,1.38,9.1,True)
    estante(der,13.72,26.8,10.83)
    estante(esq,14.1,25.63,10.63)
    caixa(v,8.44,2.54,.04,12.03,5.16,10.49,nogueira)
    estante(local(v,0,4.64),8.45,11.77,10.56)
    for a in (16.1,26.06):
        cadeira(v,a,2.12,.95,marfim)
    # A boca da passagem ocupa exatamente colunas 44–48 e linhas 51–57.
    for i,c in enumerate([mogno,bronze,nogueira,preto,0x0b0b19]):
        caixa(v,11.48,9.62,.019+.041*i,6.71-.37*i,5.27-.31*i,.04,c)
    for x,y,n in [(3.44,25.53,6),(5.08,24.94,4),(4.44,26.28,2)]:
        for j in range(n):livro(fundo(v,.31),x,y,.12+j*.28,u(-.44,.32))
    salvar("mansao24",768,512)


if __name__=="__main__":
    biblioteca()
