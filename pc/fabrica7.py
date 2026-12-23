"""FACT07 (158), corredor de patrulha dos Guardromon.
Gerar com python -B pc/fabrica7.py. A abertura em U e as duas portas
seguem as células do MAP. O nível das engrenagens não é transitável.
"""
from fabrica8 import *


def poco():
    porao(640,768)
    # Eixo de transmissão dupla no vão entre as plataformas.
    for x in (248,347):
        beam((x,42,-157),(x-21,581,-157),6.41,ferro)
        for j in range(69):
            box(x-j*.32,42+j*7.75,-148,18,4.46,6,cobre if j%7==0 else zinco)
    for j in range(4):
        x=265+4*j;y=144+71*j
        motor(x,y,-137,37,ferro)
        beam((164,y+56,-99),(379,y+56,-99),4.73,cobre)
        for k in range(8):
            box(219+k*19,y+56,-93,9.87,4.14,3.77,zinco)
    for x in (312,400):
        cabo([(x,102,-92),(x-8,217,-92),(x-8,293,-75),
              (x+18,318,-96),(x+18,511,-96)],8.2,cromo,13)
        for y in (138,225):
            flange((x-5,y,-91),(x-5,y+6,-91),8.34,zinco)
    for x,y in [(41,433),(70,510),(445,438),(507,393),(574,461),(625,519)]:
        roldana(x,y,-209,29,133,cobre)
        tubo(x,y,-189,8,157,zinco)
        for z in (-144,-115,-96,-51):ring(x,y,z,11,2.8,ferro,16)
    for j in range(4):
        x=363+12*j
        box(x,263,-126,9,234,8,menta if j%2 else gelo)
    beam((199,339,-10),(443,344,-10),6.71,0x815138)
    for k in (0,1):
        a=(207+216*k,342,-9)
        b=(261+88*k,348,-88)
        beam(a,b,4.21,cobre)
        flange(a,meio(a,b,.25),4.8,zinco)


def passagens():
    # Frente norte e as duas calhas. Cada perfil corresponde à borda
    # projetada do MAP, com folga para o raio do treinador.
    c=0x48596a
    chapa((0,53),(622,57),(625,220),(39,218),7,2,c)
    chapa((30,218),(225,218),(185,377),(-7,377),3,2,c)
    chapa((-7,377),(185,377),(243,424),(-41,424),3,1,c)
    chapa((-41,424),(243,424),(228,499),(-58,499),3,1,c)
    chapa((109,499),(228,499),(220,554),(87,554),2,1,c)
    chapa((414,220),(650,220),(671,415),(433,415),3,3,c)
    chapa((87,554),(555,554),(594,741),(38,725),6,2,c)
    chapa((181,720),(429,726),(431,792),(174,784),4,1,ferro)
    for a,b in [((225,218),(414,220)),((225,218),(185,377)),
                ((185,377),(243,424)),((243,424),(220,554)),
                ((414,220),(433,415)),((433,415),(661,415)),
                ((220,554),(555,554)),((109,499),(87,554)),
                ((-14,499),(109,499)),((87,554),(38,725)),
                ((555,554),(594,741)),((38,725),(181,729)),((429,736),(594,741))]:
        borda(a,b,grafite,True)
    for a,b in [((221,202),(416,204)),((193,238),(166,361)),((448,240),(461,389)),
                ((216,580),(395,581)),((203,518),(198,547)),((464,397),(604,397))]:
        faixas(a,b)
    # Grelha do elevador pelo gatilho de saída 110.
    def p(x,y,z):
        return x-.09*y,643+y+.031*(x-205),z
    metal(p,204,0,216,75,.73,ferro,3)
    grelha(lambda x,y,z:p(x,y,z+1.8),209,6,206,61,14)
    for x in (216,272,349,404):
        casco(p,x,4,3.72,66,2.28,.71,grafite)
        for y in (9,65):porca(*p(x+2,y,3),1.26)
    for x in (234,370):
        for j in range(5):placa(p,x+4*j,3,2,2.83,lima,2.11)
    for x,y in [(33,481),(530,584),(66,693),(226,431),(455,388)]:
        porca(x,y,.31,5.31)


def moldura(x,y,w,h,n):
    def p(a,b,z):
        return x+a,y+z,h-b/.8
    placa(p,0,0,w,.8*h,tinta)
    for i in range(n):
        r=(w-4)/n
        metal(p,2+i*r,2,r-1,.8*h-7,.23,grafite,2.33)
        grelha(p,5+i*r,7,r-7,16,5)
        placa(p,6+i*r,.8*h-13,r-11,2.2,verde,1.46)
    return p


def portas():
    # Portão norte com duas colunas de vidro fosco, centrado em 406,98.
    p=moldura(110,128,214,218,5)
    mostrador(lambda x,y,z:p(x,y,z+1.42),107,91,44,29)
    teclas(p,119,123,7,4,4.3)
    for x in (132,176,219,282):
        cabo([(x,135,188),(x,134,81),(x+9,137,60),(x+9,137,7)],4.3,ferro)
        for z in (8,17,29,54,95):
            cylinder(x+8,137,z,5.46,2.4,zinco)
    box(403,53,92,146,41,191,breu)
    for x in (329,475):
        box(x,70,83,20,18,176,zinco)
        for j in range(8):
            box(x,80,10+j*21,17,4.69,20.31,0xbef9de)
            box(x,82.6,10+j*21,11,.63,18.29,gelo)
    for x in (353,451):
        box(x,75,43,2,2,82,turquesa)
    box(402,72,88,104,5,3,menta)
    for k in (-1,0,1):
        b=406+10*k
        tri((b-4,91,.42),(b+4,91,.42),(b,86,.42),lima)
    # Porta lateral 81 inclinada, com luzes ao longo do umbral.
    def l(x,y,z):
        return 118-.45*(y-142)-x,y,z
    casco(l,0,101,115,272,-4,180,breu)
    for y in [121,331]:
        casco(l,-4,y,24,18,-1,212,zinco)
        for z in range(1,196,19):
            casco(l,-8,y+14,5.3,6,z,17.62,gelo)
    for y in [164,280]:
        casco(l,-2,y,2.41,4.61,1,139,menta)
    for y in [225,237]:
        casco(l,-3,y,4.51,8.72,1.,69,turquesa)
    # Parede de contenção e eixo redondo no extremo leste.
    p=moldura(495,164,168,232,3)
    for x in (505,567):
        tubo(x,173,0,7.36,227,ferro)
        for z in range(9,215,22):
            ring(x,173,z,7.61,.68,verde,13)
    grelha(lambda x,y,z:p(x,y,z+1.4),68,97,41,35,8)
    tubo(647,255,-81,51,67,zinco)
    for z in (-61,-42,-12,3,7):
        ring(647,255,z,49,3.12,menta if z==-12 else zinco,30)
    roldana(647,255,-16,39,17,grafite)
    for j in range(4):
        a=(633+j*10,180,187);b=(613+j*10,191,74)
        beam(a,b,3.24,cobre)


if __name__=='__main__':
    rng.seed(15807)
    poco()
    passagens()
    portas()
    salvar('fabrica7',640,768)
