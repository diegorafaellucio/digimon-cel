"""KODA03 (82), a garganta de Tyrannomon. python -B pc/antigo3.py.
A mudança de ritmo do tempo ocorre na passagem para KODA04. Os dois
guardas e o roteiro da zona 51 são entidades do jogo, fora da malha.
"""
from antigo0 import *


def garganta():
    # O arenito da área seguinte aparece no leito da brecha. As duas
    # paredes de ardósia se abrem para o sul, acima dos atores.
    def cor(x,y):
        faixa=abs(x-219+6*sin(y*.04))
        borda=min(1,(x-40+.22*y)/88,(394+.076*y-x)/73)
        t=.11*sin(.083*x+.04*y)+.26*cos(.033*y+.028*x)
        mancha=sin(.078*x-.19*y)*5+sin(.084*y+.062*x)*13
        base=mix(0x735937,mix(0xc98845,0xffcc70,t+.44),borda)
        frio=mix(arenito,0xfce4aa,.63+.26*cos(.054*x-.03*y))
        return mix(base,frio,min(1,(133-y+mancha)/93,(91+.48*y-faixa)/34))
    sedimentos([(-29,-22),(558,-22),(558,561),(-29,561)],cor)
    oeste=[(-34,154),(48,111),(76,78),(121,61),(139,43),(154,-26)]
    leste=[(282,-23),(277,26),(298,54),(338,68),(371,77),(415,132),(544,141)]
    for linha in [oeste,leste]:
        borda(linha,254,ardosia,True,10)
        for a,b in zip(linha,linha[1:]):
            for i in range(6):
                x,y=entre(a,b,i/6)
                r=u(5,14)
                pedra(x,y-12,0,r*1.42,r*.68,u(38,94),tint(ardosia,u(.76,1.25)))
                if i%3==1:pedra(x,y-9,15,r*.82,r*.58,19,tint(limo,u(.77,1.03)))
    for x,y in [(68,73),(107,43),(337,46),(360,56),(394,87)]:
        cipo(x,y,147,19)
        bush(x,y,.78,.82)
    for x,y,r in [(18,124,27),(448,109,32),(480,174,29),(462,267,19),
                  (512,298,31),(433,353,24),(502,447,39),(460,496,21)]:
        tronco(x,y,r,y+u(159,212),0,u(-18,44))
    for j in range(14):
        y=155+j*27
        x=456+25*sin(.027*y)
        for i in range(3):
            a=x+i*30+u(-15,15)
            bush(a,y+u(-9,7),u(1.01,1.67),u(.57,.91))
    for j in range(9):
        x,y=[(31,81),(31,135),(26,168),(12,189),(14,256),
             (17,293),(2,331),(0,376),(-24,463)][j]
        bush(x,y,1.53,.72)
    for x,y in [(33,125),(82,89),(41,169),(62,155),(63,183),
                (25,217),(36,267),(51,277),(28,320),(25,351),
                (2,377),(4,413),(1,433),(-2,463),(7,494),
                (363,76),(388,94),(412,146),(399,176),(403,202),
                (389,222),(424,253),(411,277),(403,308),(417,331),(391,343),
                (388,362),(371,388),(391,421),(404,447),(387,469),(377,499)]:
        folhas_largas(x,y,u(.85,1.24))
        samambaia(x+u(-6,7),y+u(-6,8),u(.61,.92))
        for j in range(22):
            grass(x+u(-13,13),y+u(-7,7),u(.82,1.86),u(.72,.99))
    for x,y in [(42,138),(34,261),(20,302),(9,481),(409,150),(392,188),
                (411,288),(417,329),(368,389),(396,461)]:
        for i in range(12):
            flowers(x+u(-8,8),y+u(-7,7),u(1.22,2.12),pick([0xff7753,0xffb34c,0xe6593d]))
    # Cipós e epífitas suspensos na face do tronco mais próximo.
    for x,y,t in [(428,179,1.1),(466,190,1.4),(486,220,1.2),(500,236,1.12),
                  (448,262,1.1),(479,288,1.1),(442,332,1.61),(475,322,1.29),
                  (459,360,1.3),(429,377,1.22),(498,416,1.27),(439,441,1.34),
                  (484,478,.97),(449,488,1.47),(390,524,1.09),(488,534,1.17)]:
        z=83+max(0,370-y)
        bush(x,y+.8*z,t,u(.64,.95),z)
        samambaia(x-7,y+.8*z+9,.91,z)
    for x,h,n in [(426,520,38),(443,555,44),(456,522,36),(483,544,42),(511,513,28)]:
        cipo(x,439,h,n)
    # Sedimentos entre os blocos de ardósia, vistos também no mapa vizinho.
    for i in range(44):
        x=u(160,281)
        y=u(-1,66)
        r=u(1.56,5)
        pedra(x,y,.03,r,r*.61,u(.62,1.67),tint(arenito,u(.73,1.26)))
    for x,y in [(98,77),(116,54),(132,42),(314,49),(340,59),(379,83)]:
        for i in range(6):
            r=u(3,8)
            pedra(x+u(-5,5),y+u(-6,1),0,r*1.33,r*.67,r*.87,tint(ardosia,u(.8,1.46)))


if __name__=="__main__":
    inicio(82)
    garganta()
    salvar("antigo3",512,512)
