"""TUNN07, galeria do túnel de lava. Gerar com python -B pc/tunel7.py.
As estalactites molduram a visita ao nível inferior no mapa 30.
"""
from tunel8 import (
    LAVA, W, rng, pick, u, sin, cos, tau, tri, quad, tint, mix,
    altura, caminho, barranco, parede, magma, rocha, cinza, fagulhas, salvar,
)

rng.seed(300703)

# No corredor o piso se estreita e acompanha a curva do canal. O ramo
# oeste do MAP mantém a passagem 110 e o nordeste abre a 111 para Meramon.
fundo=[(-66,309),(84,258),(173,218),(219,184),(273,199),(335,197),
       (376,185),(454,158),(492,159),(511,144),(535,136),(557,97),
       (585,72),(588,36),(667,24),(719,4),(749,-75),(921,-96)]
borda=[(-44,365),(142,355),(207,332),(246,319),(321,292),(402,281),
       (449,271),(498,249),(592,230),(653,206),(699,179),(721,141),
       (742,114),(766,38),(794,-74),(956,-76)]

magma(borda)
caminho(borda,fundo)
barranco(borda)
parede(fundo)

# A margem oposta forma a moldura da galeria. As pedras mais altas estão
# à frente do lago, junto à lente. Nas bordas a luz vem de baixo.
for x in range(630,965,18):
    y=altura(x,[(610,471),(707,395),(815,295),(858,232),(907,177)])
    r=u(18,43)
    rocha(x,y+32,LAVA,r,r*2.21,0x482234,u(-10,14))
    for j in range(4):
        q=u(7,21)
        cinza(x+u(-10,10),y+u(-9,16),LAVA+1,q,pick([0x9b3b2c,0xc35229,0x7c3235]),q*u(.8,1.5))
for x in range(655,966,26):
    y=altura(x,[(620,598),(697,523),(753,494),(862,397),(898,280)])
    for j in range(3):
        rocha(x,y+42*j,LAVA,u(34,61),u(98,184),0x3d2032,u(-11,30))

for x in range(-42,146,24):
    y=altura(x,[(-50,552),(101,493),(146,374)])
    for i in range(3):
        rocha(x,y-56*i,LAVA,u(43,72),u(323,541),pick([0x4c2935,0x43233a,0x582939]),u(-52,-29))
for i in range(38):
    x=u(859,974)
    y=u(85,362)
    rocha(x,y,LAVA,u(28,47),u(252,524),0x442336,u(-11,6))


def calcita(x,y,z,r,h,c):
    # Cristais descendentes de diâmetro e comprimento assimétricos.
    n=rng.randint(6,9)
    f=u(-.5,.5)
    variacao=[u(.76,1.19) for _ in range(n)]
    d=u(-.26,.16)
    ant=[]
    for t,s,k in ((0,1,.59),(.41,.79,.74),(.66,.43,.92),(.93,.13,1.08),(1.,.01,1.21)):
        linha=[]
        for i in range(n):
            a=f+tau*i/n
            w=r*s*variacao[i]
            linha.append((x+w*cos(a)+t*d*h,y+.64*w*sin(a),z-t*h))
        if ant:
            for i in range(n):
                q=mix(tint(c,k*variacao[i]),0xc74721,max(0,t-.81)*1.41)
                quad(ant[i-1],ant[i],linha[i],linha[i-1],q)
        ant=linha


# A abóbada pendente se afasta da passagem 111 em torno de x=630.
teto=[(-12,236),(137,137),(184,95),(217,119),(283,64),(344,49),
      (499,54),(587,15),(675,14),(745,38),(780,82),(818,99),(901,212)]
for x in range(-42,W+88,22):
    y=275+u(-18,18)
    base=altura(x,teto)+u(-14,6)
    z=(y-base)/.8+19
    c=pick([0x48263b,0x562d39,0x683540,0x492c3b])
    rocha(x,y,z,u(32,56),u(91,171),c,u(-11,16))
    for i in range(rng.randint(1,4)):
        h=u(23,71)
        calcita(x+u(-14,14),y+u(7,23),z+h-45,u(7,23),h,c)

for x in range(243,797,81):
    fagulhas(x,altura(x,borda)+23,LAVA+63,23,10)
for i in range(92):
    x=u(187,810)
    y=u(50,431)
    if y<altura(x,borda)+54:continue
    r=u(2,12)
    cinza(x,y,LAVA+2,r,pick([0x642334,0x853233]),r*u(.45,1.21))

salvar('tunel7')

