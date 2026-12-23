"""YAKA25 • Sala da estátua. Gerar com python -B pc/mansao25.py."""
from mansao23 import *


def estatueta(v,x,y):
    t=local(v,x,y,0,-.32)
    caixa(t,0,0,0,2.4,2.4,.38,mogno)
    caixa(t,0,0,.39,2.05,2.05,.18,bronze)
    cilindro(t,0,0,.57,1.04,.21,ouro,8,.79)
    tacas(t,0,0,.73,[(0,.81,bronze),(.27,.61,ouro),(1.2,.38,bronze),
           (1.87,.17,ouro),(2.77,.39,bronze),(3.12,.22,ouro),(3.49,.16,bronze)])
    ponto(t,0,0,4.57,12.62,ouro)
    ponto(t,.09,.21,4.61,8.7,bronze)
    for d in [-1,1]:
        varao(t,(d*.16,.09,4.75),(d*.28,.12,5.26),.15,mel,9,.026)
        fio(t,[(d*.12,.09,3.71),(d*.47,.07,3.55),(d*.87,.16,3.94),(d*1,.19,4.38)],.12,ouro)
        ponto(t,d, .2,4.39,4,mel)
        for i in range(7):
            k=i/7
            a=(d*.22,-.07,2.56+k)
            b=(d*(.95+.68*k),-.23,2.73+.47*k)
            c=(d*(1.52+.23*k),-.53,1.78+1.59*k)
            q=(d*(1.35+.63*k),-.46,2.54+1.1*k)
            quad(t(*a),t(*b),t(*c),t(*q),tint(bronze,1+.24*k))
            varao(t,a,q,.06,ouro,6,.025)
            varao(t,q,c,.056,ouro,6,.021)
    sombra(t,0,0,49,18,.52)


if __name__=="__main__":
    rng.seed(65)
    v=camera(640,512,(-580,-950,-1150),(70,50,0),686,(38.35,40.02),(1,0),(0,1))
    w=local(v,22.9,0,0,pi/2)
    assoalho(v,22.9,22,.99)
    painel(v,22.9,15,0x9a8d7e,4.35)
    painel(w,22,15,0xa69488,4.35)
    for a in (8.47,16.31):janela(w,a,4.93,14.27)
    lareira(v,11.23)
    luminaria(v,11.2,1.1,8.17,True)
    caixa(v,22.06,.84,0,2.15,1.73,14.51,nogueira)
    viga(v,22,1.77,4.3,2.42,.39,bronze)
    caixa(v,-.55,6.04,0,1.16,4.49,.04,nogueira)
    estatueta(fundo(v,.054),2.42,20.19)
    salvar("mansao25",640,512)
