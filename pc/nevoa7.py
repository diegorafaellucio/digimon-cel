"""MIST07 • Trilha da Terra Gelada. Gerar com python -B pc/nevoa7.py.

Os dois corredores à esquerda dão em MIST03 e MIST05. A trilha à
direita desemboca em FRZL08. As raízes acompanham as curvas do MAP.
"""
from nevoa4 import *
from nevoa5 import orla, galho


def rampa(x,y,r,d):
    # Encaixes de raízes secundárias distribuídos em diferentes alturas.
    soquete(x,y,r,r*1.42)
    raiz([(x,y,r),(x+d*r*.52,y,r*2.56),(x+d*r*1.4,y,r*3.51),
          (x+d*r*2.03,y-3,r*4.64)], [r*.68,r*.81,r*1.09,r*1.45])


def ferragens():
    # Placas de apoio abandonadas nos dois extremos do vale.
    for x,y,d,s in [(388,104,1,.72),(437,683,1,.94),(27,403,-1,.61)]:
        box(x,y,11*s,87*s,32*s,22*s,grafite,.41*d)
        a=(x-33*d*s,y+5*s,23*s)
        b=(x+38*d*s,y+20*s,43*s)
        beam(a,b,17*s,ferro,14)
        for t in (.12,.61,.89):
            flange(meio(a,b,t),meio(a,b,t+.12),17*s,zinco)
        for j in range(4):
            v=meio(a,b,.31+j*.058)
            beam(v,meio(a,b,.37+j*.058),17.38*s,cobre if j!=2 else 0x6cddd9,14)
        shadow(x,y,1,42*s,23*s,.55)


def folhas_altas(x,y,s):
    for i in range(4):
        raiz([(x,y,1),(x+u(-9,9),y,17*s),(x+u(-13,13),y,25*s)],
             [3.61*s,2.61*s,.74*s])
        folhagem(x+u(-12,12),y+u(-5,5),u(.36,.76)*s,i%2==0,22*s)
    folhico(x,y,49*s,92,s)


def trilha():
    rng.seed(121)
    def luz(x,y):
        trilha=221+40*cos(y*.014)
        margem= abs(x-trilha)/214
        a=1.0-abs(y-142)/97
        b=1.0-abs(y-714)/115
        c=.89-abs(y-248)/119
        return sat(max(.78-margem,a*.77,b*.84,c*.8)+sol(x,y))
    def cor(x,y,c):
        # A brisa da região gelada clareia o chão em direção à saída 112.
        t=sat((x-350)/166)*sat(1-abs(y-242)/132)
        return mix(c,0xa6c6cb,t*.62)
    solo(512,896,luz,cor)
    # Limite norte: parte superior da floresta atravessada pelos viajantes.
    for x,y,r,h,k in [(15,24,23,154,-13),(96,19,24,163,-15),(183,17,34,149,8),
                   (293,48,29,153,20),(363,69,32,188,-18),(458,102,39,204,5),
                   (509,113,26,174,-11)]:
        arvore(x,y,r,h,k)
    for v in [(14,34,10,-1),(178,39,17,-1),(300,63,14,1),(434,140,20,1)]:
        rampa(*v)
    # Primeira curva, entre duas árvores gigantes à esquerda.
    for x,y,r,h,k in [(8,357,34,142,-34),(27,407,29,131,-14),
                  (-3,542,29,227,-16),(39,589,27,116,-23),
                  (-9,580,37,293,-44),(444,591,39,205,24),
                  (499,559,44,194,19),(494,666,42,231,-20),
                  (459,734,38,303,0),(476,775,43,211,-27)]:
        arvore(x,y,r,h,k)
    for x,y,r,d in [(66,311,16,-1),(88,552,10,-1),(70,602,18,-1),
                  (378,519,14,1),(366,600,15,1),(407,659,19,1)]:
        rampa(x,y,r,d)
    # No primeiro plano as copas ultrapassam a borda da cena. Os caules
    # se curvam para leste para não fechar o retorno pelo sudoeste.
    for x,y,r,h,dx in [(113,942,27,121,12),(205,944,29,125,58),
                      (357,923,36,122,26),(439,929,42,231,51),(531,892,43,231,32)]:
        arvore(x,y,r,h,dx)
    raiz([(145,916,0),(153,898,39),(175,900,61),(171,907,102)],
        [23,18,13,8])
    galho(481,525,44,.92,-1)
    galho(-32,553,57,.7,1)
    ferragens()
    # Pequenos focos luminosos de bronze, folhas secas e samambaias.
    for i,(x,y,s) in enumerate([(52,31,.51),(103,27,.6),(231,28,.5),
             (321,89,.54),(394,142,.55),(485,146,.53),(52,302,.81),
             (49,412,.71),(115,543,.78),(61,617,.69),(482,374,.8),
             (406,420,.74),(391,539,.93),(371,593,.8),(389,660,.9),
             (385,740,.69),(292,812,1.23),(181,852,1.08),(93,828,.86)]):
        orla(x,y,i%3==0,s)
        if i%4==0:
            luzinha(x+7,y,s)
            poeira(x,y,59,19)
    for x,y,s in [(252,25,.68),(422,142,.73),(71,321,.79),
                  (40,582,1.04),(375,554,.97),(372,810,1.24),
                  (242,846,1.16),(56,861,1.02)]:
        folhas_altas(x,y,s)
    for x,y,r in [(46,249,26),(484,377,31),(307,816,31),(239,827,24),
                  (98,558,26),(383,500,21),(381,670,23)]:
        pedra(x,y,r,r*1.01)
    for x,y,r in [(116,132,71),(248,278,77),(429,224,44),
                  (251,471,148),(87,733,43),(309,742,66)]:
        folhico(x,y,r,46,.64)
        poeira(x,y,r,10)
    enevoar(-20,186,.29)
    salvar("nevoa7",512,896)


if __name__=="__main__":
    trilha()
