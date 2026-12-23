"""BETL04, academia de Kuwagamon. Gerar com python -B pc/besouro4.py.

As placas 84 e 85 emolduram o espaço de conversa no fundo da sala.
O acesso fica à direita do supino, em direção à entrada do coliseu.
"""
from besouro3 import *


def esteira():
    # A rampa inclina-se até os rolos do painel de velocidade.
    def v(a,b,h):return (441+a-.65*b,101+.32*a+.69*b,h+.083*(90-b))
    shadow(399,135,.48,68,29,.54)
    for d in (-1,1):
        a=d*32
        beam(v(a,0,2),v(a,92,2),8,cinza,8)
        beam(v(a,0,11),v(a,94,11),5,estanho)
        beam(v(a,4,12),v(a,9,74),6.7,ferro)
        beam(v(a,8,69),v(a,59,52),4.42,estanho)
        beam(v(a,38,59),v(a,60,51),5,ferro)
        beam(v(a,54,52),v(a,49,14),4.2,cinza)
        for b in (6,82):
            beam(v(a-6,b,7),v(a+6,b,7),8.12,ferro,11)
            beam(v(a-7,b,7),v(a+7,b,7),3.56,ouro,8)
    for j in range(24):
        l=j*3.91; h=l+3.95
        quad(v(-27,l,11),v(-27,h,11),v(27,h,11),v(27,l,11),
             0x586577 if j%2 else 0x697580)
        if j%4==0:
            beam(v(-26,l,11.6),v(26,l,11.6),.88,ferro)
        if j in (5,11,17):
            for d in (-1,1):
                quad(v(0,l,11.8),v(d*11,l+6,11.8),v(d*11,l+9,11.8),v(0,l+3,11.8),mel)
    beam(v(-36,4,72),v(36,4,72),11,ferro,8)
    quad(v(-22,14,82),v(22,14,82),v(22,14,65),v(-22,14,65),0x193c48)
    for j in range(10):
        a=-19+j*4
        h=68+j%4*2
        quad(v(a,15,67),v(a+2,15,67),v(a+2,15,h),v(a,15,h),0x68f6c1)
    for d in (-1,1):ball(*v(d*28,12,72),3.4,2.1,3.5,rubro)


def martelo():
    # Dois contrapesos, eixo horizontal, batente acolchoado e pistões.
    x,y=147,129
    box(x,y,7,66,28,12,ferro)
    box(x,y,16,36,20,7,bronze)
    for d in (-1,1):
        k=x+25*d
        cylinder(k,y,0,10,22,vinho,10)
        cylinder(k,y,19,7,63,cinza,10)
        cylinder(k,y,76,8,12,bronze,8)
        ring(k,y,71,7,1.41,ouro)
        beam((k,y,89),(k+6,y-4,178),4,ferro)
        porca(k,y+6,84,3.9)
    beam((x-32,y,87),(x+32,y,87),5.82,ferro)
    beam((x,y,88),(x,y+6,43),4,estanho)
    beam((x-16,y+5,45),(x+16,y+5,45),11,bronze,10)
    for d in (-1,1):
        beam((x+14*d,y+5,45),(x+19*d,y+5,45),13,ouro,10)
    box(x,y+6,21,32,16,5,0xb5532e)
    shadow(x,y,.71,51,21,.55)


def armario():
    # Armário de ferramentas aberto com caixa de magnésio e banco baixo.
    x,y=159,365
    box(x,y,22,61,34,43,bronze)
    for j in range(3):
        h=8+j*14
        box(x,y+17,h,55,2,11,0x733b2c)
        box(x,y+19,h,16,2,2,estanho)
    box(x,y,46,65,38,7,cinza)
    box(x,y-15,67,63,7,41,ferro)
    for j in range(5):
        x1=x-22+11*j
        beam((x1,y-11,77),(x1,y-10,55),2,estanho)
        ball(x1,y-10,76,4,2,3.8,ouro if j%2 else prata)
    cylinder(113,324,0,15,38,cinza)
    ring(113,324,38,14,2.5,ferro)
    for d in (-1,1):
        box(156+d*21,404,23,6,31,46,estanho,-.05)
        box(156,404+d*14,23,44,5,46,cinza,-.05)
    for j in range(7):
        k=141+j*4
        beam((k,404,15),(k+u(-6,6),404,u(42,64)),2.73,cedro)
    shadow(x,y,.55,58,43,.55)


def kuwagamon():
    inicio(108)
    q=[(94,57),(282,9),(510,28),(668,168),(670,338),
       (551,454),(379,491),(180,469),(66,397),(57,245)]
    parede=[(69,319,327),(66,192,241),(120,124,193),(254,78,195),
            (413,79,157),(516,128,186),(610,196,253),(653,316,391)]
    interior(q,(304,217),parede,[(533,382),(607,309),(705,470),(739,354)])
    for x,y in [(196,98),(334,90)]:
        beam((x,y,0),(x-4,y,154),4.94,ferro)
        tube=[(x,y+5,64),(x+8,y+4,102),(x+13,y-7,164)]
        tubo(tube,2.5,ouro)
    simbolo(221,102,"escudo",-.12)
    simbolo(321,100,"setas",.08)
    martelo()
    esteira()
    supino(485,230,.84,-.42,1.21)
    armario()
    for x,y,a in [(258,72,.1),(283,73,-.45),(478,182,.12),(548,217,.7)]:
        haltere(x,y,a,.84)
    for x,y in [(142,98),(459,94),(564,159),(371,58)]:cipo(x,y,128,10,.75)
    salvar("besouro4",640,512)


if __name__=="__main__":
    kuwagamon()

