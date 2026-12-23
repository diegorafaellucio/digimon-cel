"""ICSA06, câmara da bênção. Gerar com python -B pc/santuario6.py.

A roseta ao sul é o berço da luz do evento 52. O feixe fica no jogo
para acompanhar a missão. A placa na metade superior é o retorno 51.
"""
from santuario import *


def camara():
    laje(ret(-21,-16,416,530),0x80b5d9,0,0,passo=17)
    # Contornos quebrados do lago e bancos de neve brilhante.
    oeste=[(-26,-19),(215,-19),(215,24),(156,24),(156,49),(103,49),
           (103,108),(126,108),(126,119),(75,119),(75,162),(97,162),
           (97,192),(34,192),(19,266),(102,266),(102,286),(20,286),
           (-3,370),(51,370),(46,450),(82,450),(82,485),(213,485),
           (213,531),(-26,531)]
    leste=[(212,-18),(415,-18),(415,530),(212,530),(212,451),
           (252,451),(252,466),(319,466),(319,426),(366,426),(357,350),
           (371,350),(338,206),(303,206),(303,171),(251,171),
           (251,154),(363,154),(350,98),(318,98),(310,64),
           (267,64),(267,51),(227,51),(227,33),(212,33)]
    for q in [oeste,leste]:
        laje(q,bruma,6,7,passo=12)
        contorno(q,6.63,1.97,prata)
        for g in shp.get_parts(shp.Polygon(q).buffer(-7,join_style=2)):
            contorno(list(g.exterior.coords)[:-1],6.61,2.3,neve)
    with reflexo(0,lago,192):
        for x,y,s in [(84,108,.71),(336,88,.72),(363,205,.83)]:
            coluna(x,y,s,288,6)
        for x,y,s in [(53,88,1.2),(307,52,.71),(58,146,.59),(362,133,.63),
                      (259,32,.74),(134,42,.61),(358,192,.45)]:
            geodo(x,y,6,s)
    for x,y,s in [(26,255,.84),(61,275,.53),(356,392,.61),(40,471,1.04),
                  (22,410,.7),(339,491,1.21),(294,494,.89),(112,510,.55)]:
        geodo(x,y,6,s)
    portal(196.5,151,23)
    floco(205,365,49,bruma,.39,False)
    anel(205,365,.57,19,1.2,mel)
    for i in range(32):
        a=i*tau/32
        brilho(205+53*cos(a),365+32*sin(a),.6,u(.61,1.64))
    faixa((138,234),(184,150),.21,1.3,bruma)
    faixa((221,355),(275,264),.2,1.4,bruma)
    for _ in range(20):
        x,y=u(87,301),u(69,423)
        tri((x,y,.32),(x+u(-12,12),y-32,.32),(x+1.3,y,.32),gelo)
    salvar("santuario6",384,512)


if __name__=="__main__":
    camara()

