"""KODA02. Barranco das vitórias-régias e máquina de vendas. python -B pc/antigo2.py."""
from antigo0 import *


def maquina():
    # O vão de entrega acompanha o giro da máquina no fundo original.
    # Os centros de interação ficam em x=78..148, y=305..339.
    a=-.39
    def v(x,y,h):return (99+x*cos(a)-y*sin(a)/.6,284+x*.6*sin(a)+y*cos(a),h)
    def bloco(x,y,h,w,d,e,c):box(*v(x,y,h),w,d,e,c,a)
    shadow(105,287,.33,33,18,.48)
    bloco(0,0,3,44,23,6,ferro)
    bloco(0,0,40,42,22,70,0x547976)
    bloco(0,0,76,46,24,4,0xd9e1ce)
    bloco(0,12,42,38,1.6,68,0x264a51)
    bloco(0,13,58,33,1,30,0x273549)
    for j in range(2):
        h=44+14*j
        bloco(0,14,h,35,4,1.2,estanho)
        for i in range(5):
            x=6.31*(i-2)
            c=pick([0xd15452,0xe19d41,0xa4d259,0x67cff5])
            cylinder(*v(x,14,h+1),2.48,7,c,8)
            cylinder(*v(x,14,h+8),1.58,1.12,palha,8)
            bloco(x,15,h+10,4,1.1,1.8,palha)
    bloco(-5,13,32,18,1.7,7,0xf4e2aa)
    bloco(-5,14,32,14,.7,3,menta)
    bloco(11,13,33,7,2,12,estanho)
    bloco(11,14.5,35,3,1,5,escuro)
    bloco(10,14.5,30,4,1,1,0xef9139)
    bloco(0,13,18,26,2,9,0x101d2f)
    bloco(0,14,15,27,4,2,estanho)
    for d in (-1,1):
        bloco(19*d,11,43,1.7,5,72,0x88a49e)
        for h in [10,76]:
            porca(*v(18*d,14.5,h),1.5,latão)
    for j in range(4):bloco(21,0,16+j*3,1,13,1.8,ardosia)


def arvore_caida():
    # O ramo no primeiro plano contorna a última fileira da saída 110.
    c=0x845e43
    base=[(466,684,-12),(514,629,26),(564,612,37),(628,621,36),(707,594,47),
          (711,531,81),(697,482,123),(695,433,197)]
    for i,(a,b) in enumerate(zip(base,base[1:])):
        r=17*.78**i
        beam(p(*a),p(*b),r,tint(c,u(.84,1.11)),9,r*.84)
        ball(*p(*b),r*.81,r*.66,r,c,7,4)
        if i>2:
            q=p(b[0]+12,b[1]-3,b[2]+7)
            t=p(b[0]+32,b[1]-24,b[2]+29)
            beam(p(*b),q,r*.56,c,6,r*.38)
            beam(q,t,r*.38,c,5,.56)
            beam(t,p(b[0]+56,b[1]-21,b[2]+34),.76,c,5,.27)
        if i<5:
            meio=entre(p(*a),p(*b),.35)
            beam(meio,(meio[0]-1.5*r,meio[1],meio[2]+.8*r),r*.74,casca,7,.2*r)
            for j in range(4):
                x,y,h=entre(p(*a),p(*b),u(.16,.86))
                ball(x-r*.32,y+.18*r,h+.7*r,.38*r,.38*r,.27*r,limo,6,3)


def margem():
    lagoa(768,640)
    perfil=[(370,-33),(462,51),(449,71),(499,93),(512,129),(493,154),(469,180),
            (418,199),(393,218),(395,245),(431,264),(479,277),(511,306),
            (548,319),(608,337),(650,346),(670,390),(697,434),(668,477),
            (682,542),(721,607),(751,659)]
    def cor(x,y):
        return mix(argila(x,y),0x7a623b,.43+.13*sin(.047*y-.03*x))
    sedimentos([(-30,-33)]+perfil+[(-30,672)],cor)
    borda(perfil,18,0x845a43)
    for x,y,w in [(484,52,16),(529,68,12),(559,235,11),(531,241,9)]:
        tronco(x,y,w,u(23,37),-6,3,True)
    for x,y,s in [(470,87,.98),(511,95,.75),(526,211,.87),(482,244,.91),
                  (477,291,.69),(631,285,1.17),(662,309,.89),(707,375,1.2),
                  (747,453,.81),(754,522,.66)]:
        juncos(x,y,12,s)
    for x,y in [(545,108),(512,176),(645,199),(582,226),(516,288),
                (543,281),(568,268),(556,256),(665,246),(704,331)]:
        vitoria(x,y,u(.6,1.28))
    for x,y,w in [(8,69,18),(54,46,14),(89,20,13),(354,32,19),
                  (-28,259,17),(-25,279,15),(-22,357,17),(-23,444,19)]:
        tronco(x,y,w,y+u(181,221),0,u(-18,3))
    beirada([(30,76),(79,54),(104,32),(329,49),(368,56),(386,45),
             (12,196),(36,228),(74,237),(48,235),(61,256),(46,271),
             (3,322),(21,358),(26,366),(14,391),(32,409),(9,449),(15,475)])
    for x in [4,39,72,342]:cipo(x,65,140,19)
    for x,y,s in [(7,226,1.24),(28,249,1.16),(36,271,1.11),(23,290,1.13),(35,311,.77),(4,396,1.31),(8,447,1.19)]:
        bush(x,y,s,.77)
    beirada([(29,262),(35,310),(18,334),(13,387),(34,421),(41,478)])
    maquina()
    arvore_caida()


if __name__=="__main__":
    inicio(81)
    margem()
    salvar("antigo2",768,640)
