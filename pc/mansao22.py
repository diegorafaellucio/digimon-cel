"""YAKA22 • Dormitório do conde. python -B pc/mansao22.py."""
from mansao18 import *


def janela(v,x,w=4,h=15):
    caixa(v,x,.51,.06,w+.66,.38,h,mogno)
    caixa(v,x,.77,.24,w,.21,h-.58,0x162742)
    for i in range(4):
        for j in range(8):
            a=x+w*((i+.5)/4-.5)
            b=.28+j*(h-.48)/8
            caixa(v,a,.9,b,w/4-.076,.07,(h-.48)/8-.11,mix(0x112a43,0x4b7391,(j+1)/12))
            if i%2==1:
                tri(v(a-.31,.956,b+.79),v(a+.32,.956,b+1.21),v(a,.956,b+.72),0x496485)
    for i in range(5):
        caixa(v,x+w*(i/4-.5),1.01,.22,.071,.063,h-.4,bronze)
    for j in range(9):
        caixa(v,x,.99,.22+(h-.48)*j/8,w,.09,.083,bronze)
    for d in [-1,1]:
        caixa(v,x+d*(w*.5+.09),1.06,.04,.27,.21,h,madeira)
    for j,c in [(0,mogno),(.22,bronze),(h*.5,madeira),(h-.27,bronze),(h,nogueira)]:
        viga(v,x,1.04,j,w+.85,.25,c)


def luminaria(v,x,y,z,wall=False):
    if not wall:
        tacas(v,x,y,z,[(0,.63,bronze),(.15,.62,ouro),(.42,.2,bronze),
            (.66,.08,ouro),(4.16,.08,bronze),(4.39,.22,ouro),(4.64,.13,ouro)])
        for d in [-1,1]:
            for s in [-1,1]:
                varao(v,(x,y,z+.63),(x+d*.64,y+s*.61,z+.06),.059,bronze)
        z+=4.48
        sombra(v,x,y,18,7)
    else:
        varao(v,(x,y-1,z),(x,y,z),.18,bronze)
    for d in [-1,1]:
        a=x+d*.83
        fio(v,[(x,y,z),(a,y,z-.15),(a+d*.18,y,z+.17),(a,y,z+.66)],.075,ouro)
        cilindro(v,a,y,z+.58,.12,.31,bronze,10,.26)
        ponto(v,a,y,z+1.15,5.5,mel)
        ponto(v,a-.09,y+.11,z+1.23,4.1,branco)


def jarra(v,x,y,z):
    tacas(v,x,y,z,[(0,.54,azul),(.25,.64,ouro),(.34,.58,azul),
          (1.54,1.04,azul),(1.92,1.01,ouro),(2.03,.94,azul),
          (2.47,.43,ouro),(2.61,.38,azul),(2.98,.55,ouro),(3.06,.62,preto)],18)
    cilindro(v,x,y,z+3.061,.478,.01,preto,17)
    for i in range(12):
        a=i*tau/12
        linha(v,[(x+.77*cos(a),y+.77*sin(a),z+.76),(x+1.02*cos(a+.08),y+1.02*sin(a+.08),z+1.4),
                 (x+1.02*cos(a),y+1.02*sin(a),z+1.92)],.038,marfim)
    sombra(v,x,y,17,6)


def lareira(v,x):
    caixa(v,x,1.06,0,8.8,2.74,.27,aco)
    caixa(v,x,.49,.28,6.32,.42,5.11,preto)
    caixa(v,x,1.15,.3,5.85,1.45,.22,noite)
    for d in [-1,1]:
        a=x+3.07*d
        for z,w,h,c in [(.2,1.2,.62,aco),(.82,1,.23,luz),(1,.85,3.31,0x917e71),
                         (4.22,1.04,.29,luz),(4.5,1.32,.34,aco)]:
            caixa(v,a,.95,z,w,1.28,h,c)
        caixa(v,a,1.63,1.01,.43,.11,3.35,0xbaab92)
        for i in range(5):
            caixa(v,a,1.71,1.18+.63*i,.17,.08,.36,ouro)
    caixa(v,x,.89,4.88,7.95,1.72,.53,luz)
    caixa(v,x,.89,5.31,8.32,2.03,.24,marfim)
    sombra(v,x,1.9,74,19)


def cadeira(v,x,y,s=1,c=vinho):
    for d in [-1,1]:
        for i in [-1,1]:
            varao(v,(x+.85*s*d,y+i*.69*s,0),(x+.71*s*d,y+i*.59*s,1.38*s),.086*s,mogno)
        cilindro(v,x+.73*s*d,y-.65*s,1.28*s,.08*s,2.34*s,bronze)
    caixa(v,x,y,1.23*s,1.88*s,1.52*s,.21*s,mogno)
    caixa(v,x,y,1.41*s,1.82*s,1.49*s,.23*s,c)
    caixa(v,x,y-.69*s,1.83*s,1.42*s,.19*s,1.7*s,c)
    for d in [-1,1]:
        linha(v,[(x,y-.53*s,2.09*s),(x+d*.51*s,y-.53*s,3.03*s),
                 (x,y-.54*s,3.43*s)],.056*s,ouro)
    sombra(v,x,y,23*s,9*s)


def tapete(v,x,y,r,c):
    def pt(a,t,z):return v(x+r*cos(a)*t,y+r*sin(a)*t,z)
    for i in range(120):
        a,b=i*tau/120,(i+1)*tau/120
        tri(v(x,y,.024),pt(a,1,.027),pt(b,1,.027),c)
        for j,t,w in [(0,.976,.018),(1,.79,.09),(2,.64,.011),(3,.44,.016),(4,.27,.03)]:
            def d(a):return t+sin(a*10)*.081 if j>=3 else t
            co=mogno if j==1 else ouro
            quad(pt(a,d(a),.037),pt(b,d(b),.037),pt(b,d(b)+w,.037),pt(a,d(a)+w,.037),co)
        if i%3==0:
            quad(pt(a,.795,.052),pt(a+.041,.85,.052),pt(a,.91,.052),pt(a-.041,.85,.052),ouro)
        if i%6==0:
            for lado in (-1,1):
                tri(pt(a,.54,.05),pt(a+lado*.106,.58,.05),pt(a+lado*.053,.52,.05),bronze)


def leito(v):
    # Dossel apoiado em quatro colunas torneadas. Cortinas abertas à frente.
    t=local(v,15.92,7.11)
    for w,d,z,h,c in [(9,13.9,0,.25,mogno),(8.84,13.63,.25,.22,bronze),
                      (8.51,13.31,.46,1.33,nogueira),(8.83,13.6,1.79,.14,ouro),
                      (8.53,13.21,1.94,.22,madeira)]:
        caixa(t,0,0,z,w,d,h,c)
    for i in range(9):
        a=i*.87-3.5
        linha(t,[(a,6.72,.57),(a+.39,6.72,1.21),(a,6.72,1.73),(a-.39,6.72,1.21),(a,6.72,.57)],.061,ouro)
    for d in [-1,1]:
        for j in [-1,1]:
            x,y=d*4.1,6.44*j
            tacas(t,x,y,1.9,[(0,.36,ouro),(.52,.45,madeira),(1.1,.25,bronze),(6.7,.16,madeira),
                  (7.35,.48,ouro),(7.7,.28,nogueira),(8.2,.54,bronze),(8.5,.42,mogno)])
        for i in range(28):
            def pt(k,r):
                s=k/28
                return t(d*(4.04+.16*sin(k*1.42)+.22*sin(r*5)),-6.66+s*(11.53-6*sin(pi*r*.77)),10.4-r*9.29)
            for j in range(10):
                quad(pt(i,j/10),pt(i+1,j/10),pt(i+1,(j+1)/10),pt(i,(j+1)/10),tint(vinho,.77+.23*sin(i*1.42)))
    for z,w,d,c in [(10,9.4,14.2,mogno),(10.28,9.6,14.4,bronze),(10.54,9.36,14,madeira),
                    (10.93,9.37,14.16,ouro),(11.28,9.8,14.67,nogueira)]:
        caixa(t,0,0,z,w,d,.37,c)
    caixa(t,0,0,11.67,8.8,13.58,.12,mogno)
    for x in range(-4,5):caixa(t,x,0,11.81,.045,13.28,.019,bronze)
    cont=[(-1.91,-4.7),(1.91,-4.7),(2.64,-2.25),(1.27,5.59),(-1.27,5.59),(-2.64,-2.25)]
    for i,(z,k,c) in enumerate([(2.24,1.06,ouro),(2.45,1,preto),(3.8,1.06,ouro),(3.97,1,noite),(4.28,.9,preto)]):
        topo=[t(x*k,y*k,z) for x,y in cont]
        for j in range(6):
            tri(t(0,0,z),topo[j-1],topo[j],c)
            if i:quad(ant[j-1],ant[j],topo[j],topo[j-1],preto if i==2 else ouro if i==3 else c)
        ant=topo
    for d in [-1,1]:
        fio(t,[(0,1.7,4.32),(d*1.08,.01,4.32),(d*.7,-.43,4.32),(0,.07,4.32)],.097,ouro)


if __name__=="__main__":
    rng.seed(62)
    v=camera(768,640,(1300,-1500,-2250),(0,0,0),737,(41.7,41.7),(1,0),(0,1))
    esq=local(v,0,30,0,-pi/2)
    assoalho(v,30,30)
    painel(v,30,19,0x76607a,4.69)
    painel(esq,30,19,0x76607a,4.69)
    for x in [5.26,22.5]:janela(esq,x,4.67,14.5)
    lareira(esq,13.4)
    luminaria(esq,13,1,9.1,True)
    jarra(v,2.7,10,0)
    tapete(v,14.5,19.08,8.45,vinho)
    mesa(v,6.4,5,3.24,2.54,4.2,madeira)
    cadeira(v,23.1,2.3,1.13,marfim)
    luminaria(v,26.5,3.44,0)
    leito(v)
    caixa(v,19.71,30.47,0,5.73,1.07,.05,madeira)
    salvar("mansao22",768,640)
