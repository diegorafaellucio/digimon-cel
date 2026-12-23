"""GIAS08 · Acesso ao Monte Sucata. Rampa 114 e sanitário 120."""
from savana3 import *


def sanitario():
    # A fachada segue a diagonal do muro. A escrita 公ウンコ é pintada em relevo.
    p=lambda a,b,z:(156+a+z*.26,340+z-a*.18,b)
    casco(p,-73,0,146,3,-78,86,zinco)
    casco(p,-70,0,140,146,-81,8,grafite)
    for i in (-1,1):
        a=i*67
        casco(p,a-5,0,10,137,-78,86,0xced2bf)
        for z in (-61,0):
            casco(p,a-8,0,16,11,z-1,16,ferrugem)
            casco(p,a-7,11,14,3,z-1,16,cobre)
        for b in range(21,134,24):ponto(p(a,b,9),1.5,zinco)
    casco(p,-80,137,160,9,-81,98,0xaa3e38)
    for i in range(-69,72,15):
        casco(p,i,146,14,3,-71,80,ferro)
    metal(p,-67,124,134,39,17,tinta,2.6)
    simbolos=[
      [[(0,10),(5,14),(9,25)],[(16,26),(19,16),(25,11)],[(12,15),(5,2),(22,4)],[(17,10),(24,1)]],
      [[(12,25),(12,20)],[(2,12),(2,19),(23,19),(20,10),(14,5),(6,2)]],
      [[(3,22),(11,17)],[(3,3),(13,5),(20,11),(24,20)]],
      [[(2,22),(23,22),(23,2)],[(1,4),(23,4)]]]
    for j,letra in enumerate(simbolos):
        for linha in letra:
            cabo([p(a+31*j-59,b+130,19) for a,b in linha],1.72,ouro,7)
    for a in (-64,64):
        for b in (127,160):ponto(p(a,b,19),1,zinco)
    # Peças esmaltadas. Tampa oval e caixa de descarga em porcelana.
    casco(p,-31,27,59,56,-68,24,0xcce5d9)
    casco(p,-33,83,63,6,-70,28,0xf9f4d9)
    barra(*p(8,80,-41),*p(24,77,-38),1.92)
    x,y,z=p(0,2,-18)
    shadow(x,y,4,42,18,.55)
    cylinder(x,y,3,19,14,cromo,21,16)
    cylinder(x,y,17,16,19,0xf6fff5,21,31)
    cylinder(x,y,36,31,4,0xc3d5d4,21,31)
    ball(x,y,41,32,19,5,0xfff9db,22,8)
    for i in range(3):box(x+14*i-13,y+12,.9,9,3,.6,ouro)
    for j in range(3):
        boca((85+j*34,284,158),(99+j*31,293,170),11,ferro)


def rampa():
    # Os primeiros 46 px formam a soleira percorrível antes do gatilho.
    def p(a,b,z):
        h=max(0,(b-46)*.51)+z
        return (353+a-b*.44,293-.73*b-a*.25,h)
    for j in range(23):
        b=12*j
        casco(p,-43,b,86,12,-5,6,grafite)
        placa(p,-38,b,76,2,zinco,1.24)
        placa(p,-38,b+2,76,1,ferro,1.41)
        for a in (-42,38):
            placa(p,a,b,4,12,ouro if j%2==0 else ferro,1.44)
            ponto(p(a+1,b+5,1.4),1,zinco)
    for a in (-43,43):
        for i in range(57,270,40):
            beam(p(a,i,0),p(a,i,33),1.7,ferro)
            beam(p(a,i,33),p(a,i+40,33),1.71,bronze)
            beam(p(a,i,16),p(a,i+40,16),.88,tinta)


def sucata_leste():
    w,h=640,768
    trilha=estrada((86,.84,[(501,-13),(549,140),(502,312),(407,422),(216,448),(-19,465)]),
                   (74,.63,[(160,792),(200,609),(275,461),(368,304)]),
                   (57,.62,[(660,612),(512,570),(395,462),(184,366)]))
    # Subsolo sob o gramado irregular, inclusive na margem da grade.
    quad((0,0,-.65),(w,0,-.65),(w,h,-.65),(0,h,-.65),0x91b243)
    relva(w,h,trilha,lambda x,y:True)
    for x,y,r in [(35,107,91),(138,88,86),(247,63,63),(324,78,64),
                  (406,141,48),(56,232,83),(14,337,61),(186,198,54),
                  (234,222,41),(414,206,36)]:
        sucata(x,y,r)
    rampa()
    sanitario()
    for linha in [[(-47,411),(29,390),(89,351)],[(225,320),(289,294)],
                  [(422,250),(454,215),(465,141),(424,93),(360,22)]]:
        for a,b in zip(linha,linha[1:]):tela(a,b)
    talude((8,621,46,42,67),(8,694,59,41,48),(21,571,26,31,35),
           (311,755,19,33,33),(420,788,53,26,56),(684,126,48,74,98),
           (649,234,26,45,46),(653,389,47,38,44))
    for x,y in [(42,721),(35,589),(641,260),(626,390)]:
        cano([(x,y,0),(x-6,y-18,34),(x-26,y-35,23)],3.7)
    for _ in range(36):brita(u(24,280),u(373,408),u(1.21,3.68))
    salvar('savana8',w,h)


if __name__=='__main__':
    sucata_leste()

