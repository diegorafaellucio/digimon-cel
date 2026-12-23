"""Anexo do Expresso de Birdramon, na ala leste de TWNA05.

Malha aditiva comum a TWNA05, 06, 07, 11, 12 e 13. Gerar com
python -B pc/expresso-externa.py. A porta abre para sudoeste e a
escada termina antes das seis células 53 do MAP da vila.
"""
from math import cos,sin,pi,tau
from pathlib import Path
from random import Random
import sys
import struct

PC=Path(__file__).resolve().parent
sys.path.insert(0,str(PC.parent/'src'/'maps'))
from loja2 import scene,salvar,mix
from scene import tri,quad,beam,box,ball,cylinder,ring,tint,shadow

ang=1.097
C,S=cos(ang),sin(ang)
rng=Random(171207)
u,pick=rng.uniform,rng.choice

noite=0x182133
ferro=0x364557
metal=0x607481
zinco=0xa4b5ba
bronze=0xb17036
latao=0xd98a36
ouro=0xffb92c
luz=0xffe558
marfim=0xffefc2
cafe=0x4e2824
terra=0x6f3626
castanho=0x8e4428
carvalho=0xb45d2f
cedro=0xcd773b
mel=0xe39c50
amarelo=0xf2b866
brasa=0xdd2e1b
coral=0xf45521
carmim=0xa32420
vinho=0x732238
menta=0x2e9382


def p(x,d,h):
    return 652+x*C-d*S,454+.6*(x*S+d*C),h


def bloco(x,d,h,w,b,t,c,r=0):
    box(*p(x,d,h),w,b*.6,t,c,ang+r)


def haste(a,b,r,c,n=9,t=None):
    beam(p(*a),p(*b),r,c,n,t)


def curva(q,r,c,n=9):
    for a,b in zip(q,q[1:]):haste(a,b,r,c,n)
    for a in q[1:-1]:ball(*p(*a),r,r*.6,r,c,n,6)


def pino(x,d,z,r=1.42,lado=False):
    def q(t):return (x+t,d,z) if lado else (x,d+t,z)
    haste(q(0),q(.89),r*1.32,cafe,9)
    haste(q(.86),q(2.01),r,zinco,6)
    haste(q(2.01),q(2.36),r*.62,ferro,6)


def chapa(q,x,y,w,h,c,d=.0):
    quad(q(x,y,d),q(x+w,y,d),q(x+w,y+h,d),q(x,y+h,d),c)


def veios(q,c,n=28):
    # A direção dos veios acompanha o corte da tabua.
    chapa(q,0,0,1,1,c)
    chapa(q,.007,.03,.972,.053,tint(c,1.21),.07)
    chapa(q,0,.913,1,.086,tint(c,.71),.083)
    for i in range(n):
        a,b=u(.02,.88),u(.09,.87)
        tri(q(a,b,.21),q(a+u(.04,.112),b+u(-.041,.04),.21),
            q(a,b+u(.016,.052),.21),tint(c,u(.79,1.23)))


def escada():
    # Vigas de sustentação e rodapé de cobre sobre a grama.
    shadow(*p(6,-39,.5),108,66,.47)
    for i in (-60,64):
        x,y,z=p(i,-.6,0)
        cylinder(x,y,.12,17,6.37,cafe,16)
        cylinder(x,y,5.43,18.5,5.8,bronze,16)
        ring(x,y,8.31,18.41,.64,ouro,16)
        cylinder(x,y,10,16.7,8.5,ferro,16)
    bloco(0,-72,10,126,124,18,cafe)
    bloco(0,-72,16,154,180,8.2,terra)
    bloco(0,-72,21,155,181,2.77,carvalho)
    for i in range(15):
        d=18-11.47*i
        def q(a,b,k):return p(153*(a-.5),d-b*11.3,22.44+k)
        veios(q,pick([cedro,carvalho,mel]))
    for t in (-1,1):
        bloco(t*75.41,-65,18,5.93,169,6.44,castanho)
        for d in (9,-10,-56,-99):pino(t*77,d,18,1.33,True)
    for i in range(5):
        d=23+i*10.09
        t=18.4-i*4
        bloco(14,d,t*.5,42,10.16,t,terra)
        bloco(14,d,t-.5,44,11.11,2.8,cedro)
        def q(a,b,k):return p(-8+44*a,d+11*(b-.5),t+.97+k)
        veios(q,amarelo,17)
        bloco(14,d+5.27,t-.5,44,1.17,1.18,mel)
        for x in (-4,32):
            cylinder(*p(x,d,t+1.03),1.35,.37,metal,8)
            pino(x,d+5.01,t-1.21,.83)
        shadow(*p(13,d,.23),18,9.86,.43)
    # Prancha de recepção com faixa pintada e marca de asa.
    for j,c in enumerate([cafe,latao,menta]):
        bloco(10,9,22.91+.26*j,45-3*j,15-j,.27,c)
    for s in (-1,1):
        for j in range(3):
            bloco(10+s*(5+j*3.84),7+j,23.76,3.81,7.42-j,.16,luz,-s*.37)


def casa():
    # Tábuas de cedro sobre um vão recuado. A linha de cumeeira
    # segue em direção ao lago, já fora do quadro da vila.
    bloco(0,-95,69,139,121,95,terra)
    bloco(3,-34,65,72,3,86,noite)
    for j in range(8):
        bloco(3,-32.31,27.5+j*9.5,69,.61,9.31,mix(noite,0x592f24,.71*(j/7)**2))
    for j in range(5):bloco(3,-28+j*6,23,64,5.86,.76,tint(terra,.46+j*.104))
    bloco(1,-77,109.5,139,154,17,castanho)
    for t in (-1,1):
        bloco(3+t*52,-18,64,34,35,84,cafe)
        for j in range(7):
            z=24+j*11.74
            def q(a,b,d):return p(3+t*(35+33*a),.62+d,z+11.46*b)
            veios(q,pick([carvalho,castanho,cedro]),15)
        for x in (3+t*35,t*66):
            bloco(x,1,71,7.91,9,99,terra)
            for h in (26,101,114):
                bloco(x,1,h,8.45,9.49,5.4,ferro)
                pino(x,5.69,h,1.37)
        for j in range(6):
            x=3+t*31
            bloco(x,-33+j*5.53,63,5.9,5.26,81,tint(cafe,.69+.101*j))
        for z in (24,93,100):
            bloco(3+t*30.42,-14,z,7,29.31,2.17,castanho)
        # Treliças nas laterais altas do chalé.
        bloco(t*69,-75,69,8,151,97,cafe)
        for j in range(9):
            d=-j*16.04
            def q(a,b,k):return p(t*(73.07+k),d-15.76*b,23+94*a)
            veios(q,pick([castanho,carvalho,cedro]),22)
        for d in (0,-93,-142):
            bloco(t*73,d,68,8.83,7.1,94,terra)
            for z in (27,85,106):pino(t*77,d,z,1.93,True)
    for z in (30,79,110):
        bloco(73.6,-73,z,3.24,146,5.87,terra)
    bloco(0,3,115,144,8.1,13,terra)
    bloco(0,7,120,146,2.88,5.1,cedro)
    for i in range(8):
        z=125+10.31*i
        w=141-i*17.62
        a,b=w/2,max(.02,w/2-8.81)
        cor=pick([castanho,cedro,carvalho])
        quad(p(-a,.26,z),p(a,.26,z),p(b,.26,z+10.33),p(-b,.26,z+10.33),cor)
        haste((-a,.6,z),(a,.6,z),.72,terra,6)
    # Orifício de ventilação oval nas ripas do oitão.
    for d,r,c in ((1,19,terra),(3,17,latao),(5,14.6,noite)):
        haste((0,d,163),(0,d+2,163),r,c,24)
    for z,w in [(154,21),(160,27),(166,27),(172,21)]:bloco(0,7.63,z,w,3.5,2.43,carvalho)


def telhado():
    # Duas águas de largas tabuas de madeira com testeiras espessas,
    # fechos de metal oxidado e vigas projetadas além da fachada.
    for t in (-1,1):
        def q(a,b,d):return p(86*a*t,16-b*177,211-108*a+d)
        chapa(q,0,0,1,1,cafe,-9)
        for x in (0,1):
            quad(q(x,0,0),q(x,1,0),q(x,1,-9),q(x,0,-9),terra)
        def grampo(x,v,d,r):
            def ponto(tam):return (x*t+tam*t*.785,v,211-108*x/86+d+tam*.62)
            haste(ponto(-.41),ponto(.57),r,ferro,10)
            haste(ponto(.57),ponto(1.4),r*.73,metal,6)
            haste(ponto(1.39),ponto(1.6),r*.56,zinco,6)
        for i in range(12):
            def tabua(a,b,d):return q(a,(i+.982*b)/12,d)
            veios(tabua,pick([mel,cedro,carvalho,0xcf843e]),41)
            for z in (0,.982):
                quad(tabua(0,z,0),tabua(1,z,0),tabua(1,z,-9.14),tabua(0,z,-9.14),castanho)
            for x in (.115,.557,.946):
                grampo(x*86,16-177*(i+.42)/12,.16,1.53)
        for i in (1,6,10):
            for k in range(16):
                a,b=k/16,(k+1)/16
                quad(q(a,i/12,.46),q(a,i/12+.027,.46),q(b,i/12+.027,.46),q(b,i/12,.46),ferro)
                if k%3==1:
                    grampo((a+b)*43,16-177*(i/12+.014),.74,2.05)
        haste((0,16,206),(t*88.1,16,95),6.82,terra,8)
        haste((0,20,209),(t*88.1,20,98),3.16,mel,8)
        for d in (11,-18,-78,-139):
            bloco(t*75,d,99,15,11,14,castanho)
            pino(t*82,d,99,2.58,True)
    for i in range(12):
        d=18-14.72*i
        bloco(0,d-7.16,208,16,14.29,9.14,carvalho)
        bloco(0,d-7.1,213,15.6,14.22,2.41,mel)
        bloco(0,d-7.15,214.79,6.21,14.22,1.46,amarelo)
    pino(0,19,209,3.16)


def emblema():
    # Emblema de duas asas em camadas, com as penas rebatidas para
    # fora e a cabeça da ave sobre o fecho central.
    for x in (-31,31):
        bloco(x,11,107,7.1,15,11.5,terra)
        pino(x,18,107,2.58)
    bloco(0,15,108,79,8,8.61,cafe)
    for t in (-1,1):
        def pena(x,z,tam,h,y,c1,c2,k):
            # Cada lâmina tem rachis em relevo, barba de cor mais escura
            # e raiz presa pelo friso frontal da asa.
            a,b=cos(k),sin(k)
            def f(q,h,d):return p(t*(x+q*a-h*b),y+d,z+q*b+h*a)
            m=f(0,0,0)
            r=f(tam*.38,h,.4)
            s=f(tam*.58,-h*.81,.6)
            l=f(tam,0,.06)
            n=f(tam*.42,.4,2.11)
            for a1,b1,c in [(m,r,c1),(r,l,tint(c1,1.16)),(l,s,c2),(s,m,tint(c2,.89))]:
                tri(a1,b1,n,c)
            for a1,b1 in ((m,r),(r,l),(l,s),(s,m)):
                beam(a1,b1,.51,tint(c2,.77),5)
            beam(m,n,.58,tint(c1,1.13),5)
        for i in range(6):
            pena(4+i*5.14,104+i*.96,22+i*.35,5.14,19+i*.37,coral,carmim,-.97+i*.107)
        for i in range(5):
            pena(4+i*5.41,107+i*1.52,28.6-i*.62,5.48,22+i*.42,ouro,brasa,-.58+i*.19)
        for i in range(4):
            pena(5+i*6.24,112+i*2.23,26.34-i,4.72,25+i*.71,luz,coral,.09+i*.14)
    haste((0,21,108),(0,29,108),13,carmim,24)
    haste((0,28,108),(0,30,108),10.6,brasa,24)
    ball(*p(0,31,110),9.83,5.21,9.24,coral,12,7)
    haste((0,36,110),(0,45,106),5.95,ouro,8,.71)
    for t in (-1,1):
        ball(*p(t*5,36,113),1.98,1.18,2.41,noite)
        ball(*p(t*5,37.28,113.79),.73,.48,.71,marfim)
        haste((t*2,37,115),(t*8,36,118),1.36,luz)
    for t in (-1,0,1):haste((0,30,116),(t*7,29,131-abs(t)*4),3.37,ouro,6,.41)


def lampiao():
    # Haste curva do lampião, presa ao estrado pela placa de bronze.
    for x,d in [(-59,15),(-53,15)]:pino(x,d,17,1.81)
    bloco(-56,17,16,12,7,11,cafe)
    curva([(-56,16,17),(-56,26,16),(-56,31,25),(-56,37,33),
           (-56,44,35),(-56,48,32),(-56,48,28)],1.83,castanho)
    curva([(-56,32,23),(-56,42,23),(-56,44,26),(-56,41,28)],.76,ouro,7)
    x,y,z=p(-56,48,21)
    cylinder(x,y,14,5.31,2.17,cafe,8)
    cylinder(x,y,16,5.41,6,ouro,8,6.43)
    cylinder(x,y,17,5.78,4.06,luz,8,6.42)
    cylinder(x,y,22,8.53,5.13,bronze,8,2.86)
    cylinder(x,y,26.32,3.34,3.64,ouro,9)
    for i in range(8):
        a=i*tau/8
        beam((x+5.74*cos(a),y+3.45*sin(a),15),(x+6.96*cos(a),y+4.2*sin(a),22),.68,cafe,6)
    ring(x,y,22,7.6,.71,ouro)
    ring(x,y,15,5.66,.71,bronze)
    ball(x,y,12.7,1.87,1.17,2.66,ouro)
    shadow(x,y,.46,8.43,5.77,.39)


def maquinas():
    # Curvas de ventilação, abraçadeiras e tomada de ar do maquinário.
    bloco(75.21,-47,42,6.41,49,22,terra)
    bloco(78.4,-47,42,2.8,46,17,noite)
    for i,c in enumerate((metal,zinco,ouro)):
        d=-33-i*14
        haste((77,d,42),(81,d,42),6.61,bronze,10)
        haste((81,d,42),(83,d,42),5.84,ferro,10)
        x=91+i*3.74
        curva([(81,d,42),(x,d,42),(x+5,d,39),(x+6,d,34),
               (x+6,d,14),(x+8,d,9),(x+13,d,6),(x+35,d,6)],4.13,c,10)
        for z in (16,32):
            cylinder(*p(x+6,d,z),4.93,2.24,ferro,12)
        haste((x+18,d,6),(x+21,d,6),5.82,bronze,8)
    # Tela lateral, frisos de latão e faixa esmaltada.
    bloco(74.5,-56,79,4.72,47,29,terra)
    bloco(77,-56,79,2.37,42,25,cafe)
    for j in range(6):
        bloco(78,-56,69+j*3.77,4.84,39.22,1.52,metal)
        bloco(80,-56,69.47+j*3.77,1.67,38.73,.62,zinco)
    for d in (-77,-35):
        bloco(78,d,79,4,3.42,26.91,latao)
        for z in (68,90):pino(80,d,z,1.13,True)
    bloco(75,-12,71,5.17,12.6,49,cafe)
    bloco(78,-12,71,1.81,12,48,latao)
    bloco(79,-12,71,1.81,10.3,46,menta)
    for z in (53,89):pino(80,-12,z,1.47,True)
    for j in range(3):
        z=59+j*7.74
        for t in (-1,1):haste((80,-12+t*3.81,z),(80,-12,z+4),.98,luz,6)


def pedras():
    # Pedra de apoio no próprio eixo da entrada e ervas junto ao estrado.
    for x,y,r in ((589,486,10),(580,497,12),(567,507,10),(595,507,11),(582,516,9),(554,501,7)):
        sombra=0x976447
        topo=pick([0xd7a66b,0xdfb980,0xe3c58b])
        shadow(x,y,.11,r*1.32,r*.85,.36)
        plano=[]
        for i in range(8):
            t=i*tau/8+u(-.19,.19)
            raio=r*u(.89,1.12)
            plano.append((raio*cos(t),raio*.56*sin(t)))
        def q(i,z=0,esc=1):
            a,b=plano[i]
            return x+a*esc,y+b*esc,z
        for i in range(8):
            quad(q(i-1),q(i),q(i,1.16),q(i-1,1.16),tint(sombra,u(.83,1.22)))
            quad(q(i-1,1.16),q(i,1.16),q(i,1.94,.86),q(i-1,1.94,.86),tint(topo,1.08))
            tri(q(i,1.94,.86),q(i-1,1.94,.86),(x-.61,y+.16,1.94),tint(topo,u(.97,1.04)))
        for k in range(3):
            i,d=u(-.46,.46),u(-.25,.25)
            tri((x+r*i,y+r*d,2),(x+r*i+2.46,y+r*d,2),(x+r*i+.93,y+r*d+.7,2),amarelo)
    for x,y in ((605,420),(609,423),(646,499),(653,501),(698,502),(701,499),(711,506)):
        for k in range(13):
            a=tau*k/13
            r=u(3,7)
            h=u(2.6,6.5)
            tri((x+1.43*cos(a),y+.94*sin(a),.1),(x-1.43*cos(a),y-.94*sin(a),.1),
                (x+r*sin(a),y-r*.6*cos(a),h),pick([0x8fc63d,0x4d9237,0x6ea82c]))
        for k in range(3):
            a=k*2.3
            ball(x+2*sin(a),y+1.31*cos(a),4.58,1.44,.93,1.62,pick([marfim,ouro,coral]),7,4)


def inclinacao():
    # Comprimir a água mais distante na projeção da câmera da vila.
    # Na borda direita, a ponta da cauda de Whamon atinge y=270.
    # A inclinação só afeta a parte alta da construção. Mantém
    # as emendas de madeira, pregos e testeiras no mesmo plano.
    f=scene._faces
    for i in range(0,len(f),40):
        for k in (i,i+12,i+24):
            x,y,z=struct.unpack_from('<3f',f,k)
            if z>44:
                fator=min(1,(z-44)/46)
                h=z-.205*max(0,z-90)-.162*fator*(x-650)
                struct.pack_into('<f',f,k+8,h)


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    rng.seed(171207)
    escada()
    casa()
    telhado()
    emblema()
    lampiao()
    maquinas()
    pedras()
    inclinacao()
    salvar('expresso-externa',768,640)


if __name__=='__main__':montar()

