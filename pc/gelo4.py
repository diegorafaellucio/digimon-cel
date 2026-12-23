"""FRZL04 (91). Desfiladeiro do santuário, visto do sul."""
from gelo5 import *


def encosta(perfil,lado):
    # Paredão quebrado, com basalto em planos alternados sob a capa de neve.
    linha=[]
    for a,b in zip(perfil,perfil[1:]):
        n=max(1,ceil(hypot(a[0]-b[0],a[1]-b[1])/14))
        for i in range(n):
            x,y=ponto(a,b,i/n)
            linha.append((x+u(-3,3),y))
    linha.append(perfil[-1])
    topo=[]
    ant=None
    for x,y in linha:
        h=19+.083*y+11*cos(.036*y)
        v=[]
        for i,(w,z) in enumerate([(-.04,-.04),(.12,.48),(.24,.73),(.39,.99),(.34,1.1),(.54,1.28)]):
            v.append(p(x+lado*(w*h+u(-4,3)),y,h*z))
        topo.append(v[-1])
        if ant:
            for i,c in enumerate([0x403445,0x564866,0x665271,0x91c2e6,0xc0daf8]):
                tri(v[i],ant[i],v[i+1],tint(c,u(.77,1.21)))
                tri(ant[i+1],ant[i],v[i+1],tint(c,u(.78,1.18)))
            f=-60 if lado<0 else 560
            quad(v[-1],ant[-1],p(f,ant[-1][1]-.8*ant[-1][2],ant[-1][2]),
                 p(f,y,v[-1][2]),tint(neve,u(.94,1.02)))
        ant=v
    for i,(x,y) in enumerate(linha):
        if i%2:continue
        h=19+.083*y+11*cos(.036*y)
        r=u(16,34)+y*.035
        X=x+lado*r*1.12
        margem=h*1.4 if lado<0 else 0
        pedra(X,y-8+margem,1,r,r*.64,h*1.4,pick(rochas))
        if i%6==0:
            tufo(X+lado*6,y-7+margem,h*1.22,r*1.15,r*.81,h*.37)
            for s in [-1,1]:cristal(X+s*.36*r,y+.22*r+margem,h*1.31,u(8,23),u(2,5))
        if i%4==0:
            shadow(x+lado*7,y,.1,36,15,.4)
            tufo(x+lado*7,y,.14,r*.47,r*.32,r*.23,0xc5dff4)


def indicador():
    # Caixa de inspeção dupla entre os blocos do lado leste.
    x,y=360,461
    a=.66
    def v(i,j,h):return (x+i*cos(a)-j*sin(a),y+.6*(i*sin(a)+j*cos(a)),h+65)
    def placa(i,j,h,w,d,b,c):box(*v(i,j,h),w,d*.6,b,c,a)
    placa(0,0,58,47,9,48,marinho)
    placa(0,5,58,42,3,43,0x697d92)
    placa(0,7,58,34,2,30,0xabcbcb)
    for i in [-7,7]:
        placa(i,9,58,5,2,18,ferro)
        placa(i,10,65,5.4,2,4,celeste)
    for i in (-1,1):
        for j in (-1,1):
            ball(*v(i*17,8,58+17*j),1.61,1,1.47,ouro,8,4)
    for i in range(6):tufo(*v(-21+i*8,1,82),8,4,u(2,4))


def desfiladeiro():
    ceu(512,168)
    templo(236,102,.31,-142)
    placas([(-32,98),(551,98),(551,911),(-38,911)],
           lambda x,y:mix(leito(x,y),0xc2e7e8,.9-y/651),11,1.81)
    oeste=[(-42,72),(54,72),(94,99),(107,155),(114,203),(94,236),
           (68,291),(48,355),(64,393),(101,429),(116,487),(147,509),
           (194,567),(179,622),(168,684),(179,726),(229,779),(242,822),
           (280,871),(322,920)]
    leste=[(561,34),(406,60),(318,89),(291,123),(308,177),(312,232),
           (330,308),(318,356),(365,403),(391,449),(429,481),(549,490)]
    for perfil,lado in [(oeste,-1),(leste,1)]:
        encosta(perfil,lado)
    banco([(-35,58),(32,57),(90,67),(144,88),(117,103),(73,122),
           (54,170),(-34,136)],18)
    banco([(264,92),(340,64),(452,39),(550,9),(551,321),(419,265),
           (386,181),(333,120),(289,114)],22)
    banco([(-44,346),(23,415),(67,489),(160,553),(187,593),(161,674),
           (101,726),(185,813),(274,861),(349,927),(-43,927)],27)
    for x,y,r,d,h in [(100,127,18,4,4),(293,181,15,6,6),(424,462,39,18,22),
                      (455,477,68,17,24),(144,576,44,24,24),(185,580,15,15,12),
                      (56,689,65,62,39),(102,698,62,33,30)]:
        tufo(x,y,8,r,d,h)
    for x,y,s,h in [(169,579,.44,36),(151,678,.68,37),(459,470,.74,8),
                    (389,92,.57,23),(412,54,.72,27),(420,139,.31,25),
                    (67,73,.37,20),(488,195,.76,31)]:
        arvore(*p(x,y,h)[:2],s,.18,h)
    for x,y,s,d in [(321,86,.76,-.16),(374,263,1.41,-.21),(90,77,.52,.17)]:
        agrupamento(x,y,s,28,d)
    rastro([(422,894),(386,777),(382,590),(275,432),(213,264)],.91)
    rastro([(213,264),(196,102)],.42)
    indicador()


if __name__=="__main__":
    iniciar(4)
    desfiladeiro()
    salvar('gelo4',512,896)
