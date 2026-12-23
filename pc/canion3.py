"""GCAN03, área 38: estação intermediária. python -B pc/canion3.py."""
from canion2 import *


def formacao():
    fundo(640,768)
    # A plataforma de cima dá a volta na rocha. A placa 81 fica à esquerda
    # e o painel do elevador 82 no trecho central. Duas passagens de metal.
    mesa([(5,123),(30,79),(103,32),(142,28),(180,62),(222,127),
          (361,180),(423,167),(472,124),(518,139),(532,191),(516,247),
          (468,298),(412,343),(327,354),(296,342),(230,310),(211,256),
          (154,274),(107,246),(71,225),(0,165)],0xeab574,22)
    fundo_parede=[(151,-50),(164,62),(187,139),(218,154),(254,186),
                  (281,209),(338,202),(378,213),(426,224),(451,163),
                  (459,121),(515,35),(554,-26)]
    borda(fundo_parede,382,0xa15032,True)
    for i in range(16):
        x=211+i*14
        y=curva(fundo_parede,x)
        pedra(x,y-25,-3,u(17,31),16,u(165,349),pick(rochas))
        shadow(x,y,.95,23,9,.42)
    for x,y in [(263,191),(298,209),(378,206),(394,221),(413,215),(428,224)]:
        for i in range(11):
            r=u(2,8)
            pedra(x+u(-7,7),y+u(-12,-2),0,r*1.3,r*.75,r*1.21,pick(rochas))
    # Recorte sul que leva à planície e à trilha do despenhadeiro.
    esquerda=[(14,386),(82,391),(147,410),(245,416),(312,418)]
    direita=[(323,430),(325,447),(353,477),(375,497),(431,510),
             (425,572),(391,601),(418,700),(484,725),(505,786)]
    sul=[(117,815),(85,653),(64,568),(76,515),(87,426)]
    mesa([*esquerda,*direita,*sul],0xd3985a,27)
    borda([(-39,397),(16,431),(42,527),(58,689),(94,792),(153,841)],121,0x814335,True)
    borda([(482,713),(451,578),(491,476),(597,392),(675,312)],152,0x8c462e,True)
    for i in range(7):
        y=481+i*34
        pedra(14,y,-1,43,34,98,pick(rochas))
        pedra(536,y,-1,61,26,114,pick(rochas))
    for x,y in [(115,573),(193,622),(319,492),(363,625),(261,726),(78,171),(179,185),
                (471,248),(288,309),(125,136),(482,181)]:
        for i in range(18):
            grass(x+u(-12,12),y+u(-8,8),u(.61,.94),u(.8,1.1),.31)
    ponte((284,326),(374,343),(319,459),(237,435),23,.84)
    ponte((-20,30),(-28,59),(77,88),(104,50),23,.66)


def estacao():
    elevador(338,212,.86,.11)
    for x in [301,310,369,378]:
        y=195+u(2,4)
        beam((x,y,2),(x+2,y,193),3.21,aco,9)
        beam((x+2,y,193),(x+12,y,303),3.16,ferro,9)
        cylinder(x,y,137,4.24,7,bronze)
    for x in [141,147,200]:
        beam((x,217,1),(x+19,221,1),1.32,aco)
    # Placa pintada: pico nevado e seta para a passagem noroeste.
    for x in [106,132]:box(x,39,11,2.87,3,23,bronze)
    box(119,38,26,37,4,14,ferro)
    box(119,41,26,34,2,11,0x338590)
    for x in [122,127]:
        tri((x-6,43,22),(x+6,43,22),(x,43,32),aceso)
    tri((106,43,30),(112,43,30),(106,43,24),mel)
    beam((108,43,28),(115,43,22),1.17,mel,5)
    # Estratos e barras de amarração no acesso sul.
    for a,b in [((103,630),(194,697)),((267,684),(402,576))]:
        for i in range(6):
            x,y=entre(a,b,i/5)
            beam((x-7,y-6,.57),(x+7,y+6,.47),1.61,aco,7)
            cylinder(x-5,y-4,1,1.89,1,ferro,6)


if __name__=="__main__":
    inicio(3)
    formacao()
    estacao()
    salvar("canion3",640,768)

