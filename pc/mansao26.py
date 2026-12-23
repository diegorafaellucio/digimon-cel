"""YAKA26 • Sala de jantar. Gerar com python -B pc/mansao26.py.

O banquete é visto em rasante na cena de Myotismon. Na área 224 a grade
do passeio se projeta sobre o tampo da mesa. Os detalhes da ceia usam
profundidade reduzida para não ocultar os atores da conversa.
"""
from mansao23 import *


def p(x,y,z):
    return x,y+z*.8,z


def ceia(x,y,z):
    return p(x,y-.78*z,.039*z)


def parede():
    quad(p(0,87,-4),p(384,91,-4),p(384,256,-4),p(0,256,-4),0x30273e)
    for i in range(24):
        x=i*17
        quad(p(x,116,-3),p(x+16.7,116,-3),p(x+67,256,-3),p(x+51,256,-3),tint(0x594653,u(.83,1.08)))
    def esq(x,y,z):
        return p(x*10,118-z*9.6-y*.9,-2+y*.16+z*.64)
    def der(x,y,z):
        return p(205+x*10-y*3,117+x*1.33-z*(9.1+x*.28),-1.71+.42*y+z*.65)
    painel(esq,20.7,16,0x4a638b,1.07)
    painel(der,22,16,0x586d9c,2.1)
    portal(esq,2.96,5.14,6.04,0x3a344a)
    portal(der,4.77,3.96,6.41,0x39344b)
    lareira(esq,10.81)
    for i,c in enumerate([mogno,ouro,bronze,marfim,azul]):
        caixa(esq,10.82,.76+.085*i,5.71+i*.19,5.48-i*.31,.48,6.05-.36*i,c)
    for i in range(14):
        x=8.74+i*.29
        z=7.61+.29*cos(x*3)+.15*sin(x*7)
        caixa(esq,x,1.39,6.56,.31,.11,z-6.4,mix(0x2e5054,0x778757,i/14))
        tri(esq(x-.31,1.52,z),esq(x+.36,1.52,z),esq(x,1.52,z+u(.35,1.73)),pinheiro)
    ponto(esq,10.4,1.66,9.8,4.41,marfim)
    for a in [17.9,2.94]:
        luminaria(esq,a,1.14,7.12,True)
    for a in [8.38,12.37,16.31,20.24]:
        for i in [-1,1]:
            caixa(der,a+i*1.77,.51,3.67,.081,.13,8.44,0xc5d8ed)
            caixa(der,a,.53,7.8+i*4.11,3.62,.12,.11,0xc5d8ed)
            fio(der,[(a,1,4.12),(a+i*1.44,1,5.6),(a+i*.46,1,7.36),
                     (a+i*1.46,1,9.68),(a,1,11.65)],.069,0x9fc3df)
            for j in [4.5,10.8]:
                varao(der,(a,1,j),(a+i*.81,1,j+.51),.13,0xb9daea)


pinheiro=0x244c48


def assento(x,y,s,frente=False):
    v=lambda a,b,z:ceia(x+a*s,y+b*s,z*s)
    h=40 if frente else 54
    for t in [-1,1]:
        for j in [-1,1]:
            varao(v,(12*t,8*j,0),(10*t,7*j,20),1.37,mogno)
    caixa(v,0,0,17,24,17,3,nogueira)
    caixa(v,0,0,20,23,17,3,azul)
    for t in [-1,1]:
        linha(v,[(t*12,0,19),(t*13,0,h-5),(t*10,0,h+4),(0,0,h)],2.13,noite)
        fio(v,[(0,0,24),(t*9,0,36),(t*7,0,h-4),(0,0,h-8)],1.77,bronze)
    varao(v,(0,0,23),(0,0,h),1.44,nogueira)


def prato(x,y,s):
    # Ovals em perspectiva: molho escuro, filetes grelhados e reflexos.
    v=lambda a,b,z:ceia(x+a*s,y+b*s*.32,79+s*z)
    caixa(v,0,0,.03,126,108,.18,0x5e7397)
    for i in [-1,1]:
        caixa(v,0,i*51,.22,121,1,.05,0xeddeae)
        caixa(v,i*60,0,.22,1,102,.05,0xeddeae)
    tacas(v,0,0,0,[(0,39,azul),(1,49,branco),(3,53,marfim),(3.6,49,ouro),(4,46,branco)],36)
    tacas(v,0,0,4.15,[(0,38,vinho),(3,39,0xbd532f),(11,36,0xcd6940),(14,31,0xb54427),
            (14.7,23,0xc85430),(15,15,0xd56d3b)],27)
    for i in range(-2,3):
        k=24-abs(i)*4
        varao(v,(i*11-3,-k,19.6),(i*11+6,k,19.6),1.41,0x712837,7)
    for i in range(6):
        a=i*tau/6
        varao(v,(29*cos(a),28*sin(a),17),(33*cos(a+.06),34*sin(a+.08),15),1.77,0xf39048)
    for i in (-1,1):
        varao(v,(i*57,-26,5),(i*58,33,5),1.51,luz)
        for j in [-1,1]:
            varao(v,(i*57,-20,6),(i*57+j*2,-37,6),.71,branco)


def centro():
    # Prato de frutas, jarros, talos e candelabro no centro da mesa.
    scene.ball(*p(175,110,3.7),36,7,1.5,bronze,22,8)
    for j,y in enumerate([72,78,82]):
        x=149+j*16
        for i in range(23):
            a=u(0,tau)
            r=u(1,14)
            cor=pick([verde,0x77b55d,vinho,0xe84527,mel])
            xx=x+cos(a)*r
            yy=y+sin(a)*r*.54
            # A folhagem e os frutos ficam no plano da decoração.
            scene.ball(*p(xx,yy+24,4.1+.02*i),u(3,6),2.61,4,cor,10,5)
        for sign in [-1,1]:
            tri(p(x,y+23,4.43),p(x+sign*3,y+7,4.4),p(x+sign*16,y+4,4.4),0x3c9159)
    v=lambda i,j,h:p(194+i,105+j-h,.098*h+4)
    tacas(v,0,0,0,[(0,6,bronze),(2,6,ouro),(5,1.51,bronze),(41,1.04,ouro),(46,5,mel)])
    varao(v,(0,0,46),(0,0,57),1.77,marfim)
    varao(v,(0,0,57),(0,0,64),2.09,mel,8,.08)


def banquete():
    rng.seed(224)
    parede()
    for x,y,s in [(45,151,.89),(261,139,.77),(306,155,.94),(353,174,1)]:
        assento(x,y,s)
    def mesa3(x,y,z):
        s,t=x/110,y/90
        return ceia(69+121*s+t*(25+206*s),159+t*(76-23*s),z)
    for x in [5,105]:
        for y in [7,88]:
            caixa(mesa3,x,y,0,5,4,64,mogno)
            for h in [10,40,56]:caixa(mesa3,x,y,h,6,6,3,bronze)
    for z,w,h,c in [(47,109,15,nogueira),(61,113,3,ouro),(64,112,6,mogno),
                    (70,116,3,ouro),(73,114,4,bronze),(77,111,2,marfim)]:
        caixa(mesa3,55,45,z,w,91,h,c)
    for x in [2,108]:
        caixa(mesa3,x,45,79.12,.67,89,.15,ouro)
    for i in range(14):
        a=i*6
        for x in (4,106):
            tri(mesa3(x-1.13,a,79.26),mesa3(x+1.13,a,79.26),mesa3(x,a+4,79.26),bronze)
    prato(117,170,.36)
    prato(133,186,.54)
    prato(229,206,.94)
    centro()
    assento(52,270,1.92,True)
    assento(338,286,2.16,True)
    salvar("mansao26",384,256)


if __name__=="__main__":
    banquete()
