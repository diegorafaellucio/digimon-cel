"""YAKA02, central elétrica. Gerar com python -B pc/mansao02.py.
A passarela técnica acompanha a planta do disco. Dois painéis laterais
e uma parede de circuito impresso enquadram a entrada 110.
"""
from canion2 import (inicio,u,pick,pi,tau,sin,cos,hypot,entre,salvar,p,
                      mix,escuro,ferro,aco,estanho,bronze,mel,aceso,
                      tri,quad,beam,cylinder,box,ball,ring,tint,shadow)
from fabrica11 import grade,duto,tacha
from sucata1 import maquina,chapa
import sucata1

azul,seda,noite,pinho,esmeralda=0x244861,0xe7f3dd,0x141825,0x144841,0x277350
oceano,lima,cobre,creme,neon=0x296990,0xbcee59,0xb0673d,0xffefa5,0x53f7ce


def placa(x,y,z,w,h,origem=False):
    # Circuitos em cobre estanhado, processadores, conectores e trilhas.
    def q(a,b,d=0):return p(x+w*a,y+h*(b+.067*a),z+d)
    def caixa(a,b,v,k,d,c):
        quad(q(a,b,d),q(a+v,b,d),q(a+v,b+k,d),q(a,b+k,d),c)
    caixa(-.019,-.015,1.038,1.033,0,ferro)
    caixa(0,0,1,1,1,pinho)
    for j in range(42):
        a,b=u(.02,.79),u(.02,.79)
        c=pick([0x2f9a73,0x649e5a,0x296352,0x477e67])
        k=u(.017,.091)
        for i in range(4):
            d=b+i*.009
            for (r,s),(t,g) in [((a,d),(a+k,d)),((a+k,d),(a+k+.04,d+.05)),((a+k+.04,d+.05),(a+.18,d+.05))]:
                beam(q(r,s,1.56),q(t,g,1.56),.41,c,4)
            ball(*q(a+.18,d+.05,1.84),.71,.49,.67,c,7,4)
    for a,b,v,k in [(.12,.17,.19,.22),(.48,.085,.21,.116),(.48,.33,.11,.15),
                     (.37,.55,.26,.29),(.14,.69,.13,.18),(.74,.41,.173,.22)]:
        caixa(a-.01,b-.01,v+.02,k+.02,2.3,esmeralda)
        caixa(a,b,v,k,3,ferro)
        caixa(a+.014,b+.016,v-.028,k-.032,3.23,noite)
        for i in range(13):
            for d in (0,v):
                g=b+(i+.5)*k/13
                beam(q(a+d-.01,g,3.31),q(a+d+.01,g,3.31),.61,estanho,5)
        for i in range(4):caixa(a+.026,b+.03+i*.011,v*.38,.0042,3.51,aco)
        if v>.21:
            for i in range(7):caixa(a+.02,b+.126+i*.019,v*.82,.008,4,azul)
    for j in range(27):
        caixa(.94,.016+.036*j,.06,.029,2,ocre if j%2 else mel)
        if j%3==1:caixa(.955,.021+.036*j,.05,.016,2.61,prata)
    if origem:
        for j in range(3):
            a=q(.051,.58+j*.108,4)
            b=q(.063,.59+j*.108,17)
            beam(a,b,9.1,aco,17)
            beam(entre(a,b,.92),q(.057,.599+j*.108,22),6.8,oceano,16)
            ball(*q(.055,.586+j*.108,26),3.1,2.37,3.5,neon)


ocre,prata=0xcf8b3e,0xd7ebe7


def iluminacao(x,y,z,s=1):
    # Lâmpadas gigantes no lugar de postes. Vidro leitoso e rosca cerâmica.
    shadow(x,y,.51,18*s,9*s,.38)
    for i,(d,r,h,c,a) in enumerate([(0,13,3,ferro,10),(3,8,12,bronze,7),(15,7,9,aco,8),
                                    (24,8,12,aceso,14)]):
        cylinder(x,y,z+s*d,r*s,h*s,c,17,a*s)
    for j in range(4):ring(x,y,z+(5+2.83*j)*s,7.83*s,1.11*s,estanho,18)
    ball(x,y,z+44*s,17*s,10*s,21*s,0xffe385,23,15)
    ball(x,y+s,z+45*s,16*s,10*s,19*s,0xfff7bd,24,15)
    ball(x-5*s,y+8*s,z+50*s,5*s,2*s,8*s,0xffffef,15,8)


def placas():
    # Anéis de luz nas chapas, com a malha elétrica mais ao fundo.
    placa(454,38,104,242,188,True)
    for j in range(-1,19):
        for i in range(11):
            x=43*j;y=i*27
            c=tint(mix(0x243146,0x536278,.34+.16*sin(.82*(i+j))),u(.85,1.15))
            quad(p(x,y,-6),p(x+43,y,-6),p(x+43,y+27,-6),p(x,y+27,-6),c)
            beam(p(x,y,-5),p(x+43,y,-5),.51,aco,6)
            for n in range(15):
                a,b=x+u(0,36),y+u(0,23)
                tri(p(a,b,-4),p(a+u(2,6),b,-4),p(a+1,b+u(1,4),-4),tint(c,u(.81,1.18)))
    for i in range(4):
        x=158+i*16
        duto([(x,7,183),(x,134,109),(x+1,218,47),(x+12,230,44),(x+12,251,5)],6,aco if i<2 else oceano)
        for y,z in [(67,151),(183,77),(208,66),(216,56)]:
            beam(p(x,y,z),p(x,y+6,z-4),7.74,estanho,10)
    for x in (109,172,263,378,493,588,703):
        beam(p(x-16,108,176),p(x+53,-3,302),7.4,ferro,5)
        beam(p(x-23,109,175),p(x+48,-3,301),1.82,estanho,5)
    for j in range(19):
        x=85+32.4*j
        y=88+1.8*j
        a=p(x,y,193)
        b=p(x+32.9,y+1.81,193)
        beam(a,b,19,aco,8)
        beam(a,entre(a,b,.11),21,ferro,8)
        beam(a,entre(a,b,.055),21.5,estanho,8)
    duto([(706,121,193),(762,83,188),(780,43,200)],19,aco)
    # Quadro de serviço e gráfico de tensão.
    x=83
    def g(a,b,d):return p(x+a,228+b-.22*a,83+d)
    for j,c in enumerate((ferro,cobre,pinho,azul)):
        w=47-2.7*j
        quad(g(-w,-39+j*2,j),g(w,-39+j*2,j),g(w,39-j*2,j),g(-w,39-j*2,j),c)
    for j in range(7):
        a=-32+j*9
        h=9+j*4
        quad(g(a,19,5),g(a+6,19,5),g(a+6,19-h,5),g(a,19-h,5),[neon,lima,mel][j//3])
    for j in range(5):beam(g(-34,j*11-25,4),g(34,j*11-25,4),.42,estanho)
    for a,b in zip([(-33,-4),(-14,-16),(3,3),(16,-23)],[(-14,-16),(3,3),(16,-23),(34,-16)]):
        beam(g(*a,7),g(*b,7),1.1,seda)
    for x in [61,89]:
        duto([(x,267,45),(x,286,22),(x+12,292,6)],6,aco)
    duto([(3,160,111),(49,167,113),(55,178,111),(103,166,101),(194,150,100)],5,ferro)
    for x in (372,381,390):
        duto([(x,-9,211),(x,185,75),(393,190,61),(420,177,68)],2.2,aco)


def chao():
    quad(*[p(x,y,-66) for x,y in [(-5,-5),(785,-5),(785,658),(-5,658)]],0x12182a)
    for j in range(12):
        for i in range(-4,14):
            def q(a,b,h=0):return p(30+(i+a)*63+(j+b)*22,267+(j+b)*33-(i+a)*5,h)
            x,y,_=q(.5,.5)
            c=mix(0x365163,0xd0c188,max(0,1-hypot(x-314,y-455)/132)*.71)
            c=tint(mix(c,0x8bb1ae,max(0,1-hypot(x-387,y-312)/89)*.49),u(.85,1.1))
            quad(q(0,0),q(1,0),q(1,1),q(0,1),c)
            for a in (0,1):
                def v(k,t,z):return q(t if a else k,k if a else t,z)
                quad(v(0,0,.08),v(.02,0,.08),v(.02,1,.08),v(0,1,.08),ferro)
                quad(v(.02,0,.09),v(.032,0,.09),v(.032,1,.09),v(.02,1,.09),tint(c,1.31))
            for a,b in [(.08,.1),(.9,.89)]:cylinder(*q(a,b,.21),1.16,.37,estanho,8)
            for _ in range(43):
                a,b=u(.05,.83),u(.09,.96)
                tri(q(a,b,.22),q(a+u(.017,.147),b,.22),q(a+.018,b+.034,.22),tint(c,u(.81,1.23)))
    # Junta de canto e degraus recortados do aterro de cabos.
    quad(p(0,440,1),p(522,640,1),p(253,668,1),p(-19,655,1),0x171a2a)
    for canto in [
        [(396,280),(766,283),(777,458),(265,343)],
        [(465,450),(789,490),(796,669),(584,670)]]:
        a,b,c,d=[p(*v,.95)for v in canto]
        quad(a,b,c,d,noite)
        grade(*[p(*v,1.31)for v in canto],41,18,aco)
        for t,h in zip((a,b,c,d),(b,c,d,a)):beam(t,h,1.32,ferro,5)
    chapa((315,390),(452,397),(425,461),(289,431),2.1,0x5e6a6b)
    chapa((495,313),(770,323),(777,464),(476,397),2.5,0x586a71)
    chapa((604,241),(740,249),(689,339),(574,325),1.61,0x596467)
    for l in range(12):
        x=445+l*5.7
        beam(p(x,227,1.5),p(x+6,233,1.5),1.31,mel if l%2 else ferro,5)


def acesso():
    for x,y in [(276,227),(365,217),(378,218)]:
        cylinder(x,y,1,2.28,31,aco,10)
    for x,y,a,b in [(276,227,365,217),(365,217,378,218)]:
        beam((x,y,30),(a,b,30),2.54,ferro)
        beam((x,y,31),(a,b,31),1.37,estanho)
    box(*p(345,172,96),49,5,19,ferro)
    box(*p(345,172,98),44,5,16,esmeralda)
    tri(p(330,168,104),p(360,168,104),p(345,178,104),neon)
    # Soleira e led de segurança junto à saída.
    for j in range(13):
        a=380+4.96*j
        quad(p(a,236,.85),p(a+4.5,236.35,.85),p(a+6,240.9,.85),p(a+1.5,240.6,.85),mel if j%2 else noite)
    for k in range(3):
        x=658+17*k
        y=586-16*k
        cylinder(x,y,1.16,6.73,1.33,escuro,12)
        cylinder(x,y,2.5,4.9,1.1,neon,12)
    # Grelha de manutenção e perímetro amarelo do vão.
    for a,b in [((294,338),(457,369)),((391,292),(491,304))]:
        tacha(p(*a,1.48),p(*b,1.48),8,mel)
    for i in range(4):
        x,y=308+30*i,360-14*i
        cylinder(x,y,2,1.91,17,aco,8)
        beam((x,y,19),(x+30,y-14,19),2,estanho,8)


def central():
    inicio(51)
    sucata1.rng.seed(51)
    chao()
    placas()
    acesso()
    # Circuitos em pé no canto esquerdo, fora da faixa dos dois atores.
    for j in range(4):
        x,y=-87+18*j,356+15*j
        placa(x,y,47+2*j,108,36)
    for x,y,s in [(17,287,.77),(437,344,.73),(606,418,.85)]:
        iluminacao(x,y,2,s)
    for x,y,s in [(393,434,1),(438,417,.8)]:
        cylinder(x,y,2,28*s,6,ferro,15)
        for k in range(9):
            t=tau*k/9
            cylinder(x+22*cos(t),y+13.2*sin(t),7,2.4,1.9,estanho,7)
        duto([(x,y,7),(x+2,y-35,51),(x+19,y-59,71),(x+77,y-54,65),
              (x+111,y-7,23),(586,439,14)],14*s,cobre)
    maquina(534,338,37,71,45,azul,False)
    # Ventoinha de piso, motor e fios em alças, com casquilhos dourados.
    x,y=623,359
    for r,h,c in [(49,4,ferro),(43,5,noite),(36,6,azul)]:
        cylinder(x,y,h,r,1,c,36)
    for j in range(7):
        def v(a,r,z):return p(x+r*cos(a+tau*j/7),y+.6*r*sin(a+tau*j/7),z)
        quad(v(0,8,8),v(.3,38,8),v(.8,37,8),v(.64,7,8),aco)
    for r in (9,29,43):ring(x,y,10,r,1.14,estanho,32)
    for j in range(4):beam(v(j*pi/2,0,11),v(j*pi/2,43,11),1.2,estanho)
    for x,y in [(674,298),(648,436)]:
        cylinder(x,y,0,13,19,ferro,15)
        duto([(x,y,13),(x,y-91,111),(x+19,y-177,205),(x+13,-20,364)],4.71,escuro)
    duto([(580,428,19),(605,448,14),(647,433,17)],6,cobre)
    for i in range(6):
        x,y=386+i*21,492+i*8
        quad(p(x,y,1.32),p(x+14,y+5,1.32),p(x+9,y+9,1.32),p(x-4,y+4,1.32),mel)
    for j in range(3):
        r=97-j*16
        pts=[(573+r*cos(i*pi/17),87+r*1.32*sin(i*pi/17),224-68*sin(i*pi/17)+2*j)for i in range(35)]
        duto(pts,4.36,ferro if j!=2 else cobre,False)
    salvar('mansao02',768,640)


if __name__=='__main__':
    central()
