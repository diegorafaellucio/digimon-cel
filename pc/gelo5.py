"""FRZL05 (92), pórtico do Santuário de Gelo. python -B pc/gelo5.py.
O desfiladeiro usa a mesma rotunda vista de longe, na escala reduzida.
"""
from gelo3 import *

marmore=0xc4e7ec
gelo_azul=0x4284ab
vidro=0x58ced9
friso=0xb6dbea


def ceu(w,y0):
    for j in range(-6,y0+4,2):
        tom=mix(0x433c72,0xffceb6,(j+5)/(y0+4))
        quad(p(-40,j,-712),p(w+30,j,-712),p(w+30,j+2,-712),p(-40,j+2,-712),tom)
    for i in range(19):
        x,y=u(-16,w+27),u(6,y0-7)
        for j in range(5):
            a,b=x+u(-55,45),y+u(-3,4)
            r=u(16,73)
            cor=mix(0x8e87b2,0xffdfcc,(b+22)/y0)
            s=u(.71,3.8)
            quad(p(a-r,b,-697),p(a,b-s,-697),p(a+r,b-r*.034,-697),
                 p(a,b+1.36*s,-697),tint(cor,u(.96,1.08)))
    for i in range(58):
        x,y=u(-10,w+15),u(1,y0*.66)
        r=u(.3,1.21)
        tri(p(x-r,y,-693),p(x+r,y,-693),p(x,y-r*1.22,-693),0xffefdc)


def templo(x0=208,y0=220,s=1,z0=0):
    # Profundidade dada em relação à face da rotunda. Arestas curvas
    # têm ornamentação contínua entre colunas e a água congelada da cúpula.
    def v(x,y,d):
        return p(x0+(x-208)*s,y0+(y-220)*s,z0+((220-y)*1.16+d)*s)
    def placa(x,y,w,h,d,c):
        quad(v(x,y,d),v(x+w,y,d),v(x+w,y+h,d),v(x,y+h,d),c)
    def contorno(x,y,w,h,d,r,c):
        for dx in (0,w-r):placa(x+dx,y,r,h,d,c)
        for dy in (0,h-r):placa(x,y+dy,w,r,d,c)
    def banda(x,y,r,h,d,c,curva=3,n=32):
        # Corte frontal de um anel da cornija.
        def eixo(t,a):return v(x+r*sin(t),y+curva*cos(t)+a,d+cos(t)*7)
        for j in range(n):
            a,b=j*pi/n-pi/2,(j+1)*pi/n-pi/2
            quad(eixo(a,0),eixo(b,0),eixo(b,h),eixo(a,h),
                 tint(c,.93+.093*cos(a+.57)))
    def coluna(x,y,r,h,d):
        banda(x,y,r,h,d,0x6facbf,1,16)
        banda(x-r*.11,y,.74*r,h,d+2,0xc0e4eb,.6,12)
        for j in [-.44,0,.44]:
            placa(x+j*r,y,r*.16,h,d+9.43,0x99cede)
        for b in [y,y+h-7]:
            banda(x,b,r+4,7,d+11,0x427aa0,1,16)
            banda(x,b+1,r+5,3.7,d+13,marmore,.8,16)
            banda(x,b+5,r+3,1.1,d+14,0xefd179,.9,16)
    def gelo_pendurado(x,y,d,r,h):
        q=v(x+u(-.82,.82),y+h,d+3)
        a,b,c=v(x-r,y,d),v(x,y+.6,d+2),v(x+r,y,d)
        tri(a,b,q,0xadf6ff)
        tri(b,c,q,0x66a6cc)
        tri(a,b,ponto(b,q,.64),branco)
    def joia(x,y,d,r):
        topo=v(x,y-1.5*r,d)
        b=v(x,y+1.5*r,d)
        for lado,c in [(-1,0x68fcf7),(1,0x31baca)]:
            pt=v(x+lado*r,y,d)
            tri(topo,pt,v(x,y,d+r),c)
            tri(b,pt,v(x,y,d+r),tint(c,.64))
    # As paredes laterais recuam para a linha de fuga à esquerda.
    for lado in [-1,1]:
        for j in range(5):
            a=210+lado*(78+j*57)
            b=a+lado*57
            y=117+j*3
            f=min(a,b)
            d=-25-j*4
            placa(f,y,57,219-y,d,0x83b6c9)
            for k,c in enumerate([0xc8edf9,0x659abb,0x5893af,0xafdae0]):
                placa(f+5+2*k,y+10+3*k,47-4*k,81-6*k,d+1+k,c)
            for k in range(4):
                x=f+18+7*k
                placa(x,153+3*j,1.3,29,d+6,0x8cbdcc)
            joia(f+29,y+52,d+8,9)
            for k in range(3):
                placa(f,y-5+2*k,57,3,d+6,[branco,geada,gelo_azul][k])
            coluna(a,y-4,5,219-y,d+7)
            for i in range(8):gelo_pendurado(f+7*i,y+1,d+9,u(.72,2.21),u(3,17))
    # Tambor e degraus superiores. A galeria aberta recebe luz do céu.
    banda(221,90,104,112,-10,0x5593ae,6)
    banda(221,88,104,13,1,geada,4)
    banda(221,77,86,11,1,0x7fafc6,5)
    banda(221,75,84,6,3,branco,5)
    for j in range(14):
        t=-1.45+j*2.89/13
        x=221+95*sin(t)
        coluna(x,87,2.2,26,4+5*cos(t))
        if s>.46:
            for i in [-3,4]:
                gelo_pendurado(x+i,93,13,u(1,2.7),u(6,18))
    # Cúpula nervurada e coroa da lanterna.
    def domo(x,y,r,h,d):
        def q(t,b):
            return v(x+r*cos(b)*sin(t),y-h*sin(b)+3*cos(t)*cos(b),d+.67*r*cos(t)*cos(b))
        for i in range(24):
            a,b=-pi*.5+i*pi/24,-pi*.5+(i+1)*pi/24
            for j in range(8):
                c,e=j*pi/16,(j+1)*pi/16
                cor=mix(0x6eadcf,0xe6ffff,.76*sin(c)+.29*cos(a+.91))
                quad(q(a,c),q(b,c),q(b,e),q(a,e),tint(cor,1 if i%2 else .93))
                if i%3==0:beam(q(a,c),q(a,e),.61*s,branco,5)
        banda(x,y,r+3.4,5,d+r*.7,neve)
    domo(223,77,48,38,13)
    banda(223,25,12,20,14,0x8cc3d5,.8)
    for x in range(213,235,4):placa(x,26,1.8,16,28,branco)
    domo(223,25,16,11,25)
    banda(223,18,12,3,39,ouro,1.3)
    joia(223,9,36,5)
    # Portal arredondado e corredor de cristal visível atrás da porta.
    for i,(r,c) in enumerate([(74,0x8cc2cd),(54,0x4f829d),(38,0x27517c),
                               (29,0x397394),(23,0x619fb0),(16,0x89c6ce),(11,0xcffff9)]):
        y=177+i*2
        d=i*2+13
        placa(208-r,y,2*r,220-y,d,c)
        for j in range(24):
            a=j*pi/24
            b=a+pi/24
            def q(t):return v(208+r*cos(t),y-.81*r*sin(t),d)
            tri(q(a),q(b),v(208,y,d),tint(c,.89+.11*sin(a)))
    for x in [138,168,248,279]:coluna(x,128,7 if x in (138,279) else 8.4,91,35)
    for j,(l,h,c) in enumerate([(14,12,gelo_azul),(11,8,geada),(7,5,marmore),(4,3,branco)]):
        banda(208,101+l,82,h,55+j*2,c,3.6)
    for lado in (-1,1):
        for h,r in [(115,3.3),(102,2.6),(134,3)]:
            joia(208+lado*47,h,72,r)
    joia(208,123,69,12)
    for j in range(39):
        x=126+j*4.31
        if abs(x-208)>12:gelo_pendurado(x,127,66,u(.81,3.04),u(7,34))
    for j in range(3):
        placa(146+j*7,221-j*2,124-j*14,1.81,4+j,0x608aaa if j!=1 else neve)


def entrada():
    ceu(384,152)
    # No enquadramento frontal os pontos de chegada ficam a apenas
    # oito pixels da escada. A fachada recua em profundidade para os
    # personagens permanecerem à frente de todo o conjunto de colunas.
    quad(*[p(x,y,-198) for x,y in [(-20,133),(410,133),(410,239),(-20,239)]],0xa5cce5)
    placas([(-15,214),(113,216),(149,223),(265,223),(286,217),(414,215),
            (414,281),(-15,281)],lambda x,y:mix(0x96b8cf,0xcfe7e5,frio(x,y)),12,.21)
    templo(z0=-92)
    for x,y,w in [(12,211,39),(35,210,32),(84,211,22),(318,214,29),
                  (353,215,32),(382,223,16)]:
        tufo(x,y,1,w,11,u(10,18),neve)
    for x,y,s,d in [(19,206,.65,.05),(5,198,.83,-.34),(375,201,1.17,-.32),(392,212,.87,.1)]:
        agrupamento(x,y,s,5,d)
    rastro([(197,281),(212,225)],.62)


if __name__=="__main__":
    iniciar(5)
    entrada()
    salvar('gelo5',384,256)
