"""FACT10 (162). Gerar com python -B pc/fabrica10.py.
Ponte de inspeção, silos, terminal suspenso e esteira no lado direito.
"""
from fabrica8 import *


def fundo():
    porao(640,512)
    for x,y in [(178,312),(494,220),(535,317),(127,372),(482,261)]:
        motor(x,y,-128,39,grafite)
    for j in range(3):
        a=(440+57*j,456,-121)
        b=(681+36*j,75,-105)
        beam(a,b,18.76,zinco,18)
        for k in range(3):
            flange(meio(a,b,.19+.35*k),meio(a,b,.25+.35*k),19,cromo)
            q=meio(a,b,.33+.31*k)
            ponto(q,5.65,menta)
    for j in range(3):
        x=45+65*j
        cabo([(x,222,-42),(x+21,249,-49),(x+37,296,-78),
              (x+37,339,-104),(x+40,419,-113)],8.9,zinco)
    for j in range(3):
        x=484+j*48
        box(x,12,-108,18,105,22,menta)
    box(261,-97,11,501,152,40,ferro)
    for x in range(54,470,48):
        box(x,-9,20,45,22,89,tinta)
        box(x,-2,10,31,10,20,zinco)
        box(x,4,5,21,3,3,lima)
        for a in (-14,14):
            ponto((x+a,4,4),1.42,cobre)


def plataforma():
    # Célula jogável mais a oeste em (26,207). A quina de 45 graus
    # termina em (295,332), de onde o caminho volta até a borda sul.
    A,B,C,D=(102,0),(472,29),(464,159),(29,133)
    E,F,G,K=(460,240),(201,227.46),(5,218),(451,402)
    I,J=(281,340),(268,390)
    chapa(A,B,C,D,5,2)
    chapa(D,C,E,G,6,1)
    chapa(F,E,(455,349),I,3,2)
    chapa(I,(455,349),K,J,3,1)
    chapa(J,K,(440,542),(252,524),3,2)
    for a,b in [(A,B),(D,A),(G,D),(G,F),(F,I),(I,J),(J,(252,524)),
                (B,C),(C,E),(E,K),(K,(440,542))]:
        borda(a,b,grafite,True)
    for a,b in [((53,209),(177,216)),((220,226),(291,316)),
                ((447,178),(437,356)),((284,421),(269,499))]:
        faixas(a,b)
    for x,y in [(192,212),(431,254),(98,109),(362,61)]:
        porca(x,y,.58,5.37)
    for i in range(3):
        x=296+i*44
        tri((x,498,.57),(x+11,499,.57),(x+5,505,.57),0x82e5bb)
    # Caixa de serviço sob o chanfro, com tubulação curvada na quina.
    box(164,224,-35,64,12,54,grafite)
    for i in range(6):
        x=142+i*8
        box(x,231,-28,6.41,2.11,22,tinta)
        box(x,233,-21,4.62,1,1.4,mel if i in (1,4) else menta)
    cabo([(168,237,-9),(168,247,-11),(176,253,-11),(201,253,-11),
          (210,257,-11),(270,331,-11),(273,388,-11)],4.31,zinco)
    for k in (.19,.64):
        a=(210,257,-11);b=(270,331,-11)
        flange(meio(a,b,k),meio(a,b,k+.08),4.76,cobre)


def trilhos():
    # Esteira de manutenção. Travessas apoiadas nos recortes entre
    # as duas rodas dentadas da viga superior.
    def p(x,y,z):
        return 477+x+.56*y,y,z
    for j in range(4):
        y=j*71
        casco(p,-8,y-12,103,23,-80,94,cobre)
        casco(p,-10,y-9,107,17,-66,69,0x8c4731)
        for x in (0,84):
            a,b=p(x-10,y,14),p(x+10,y,14)
            beam(a,b,19,ferro,18)
            flange(a,b,17,zinco)
        for x in (18,36,55):
            porca(*p(x,y,16),4.63)
    for x in (0,84):
        casco(p,x-7,-30,14,385,16,8,tinta)
        casco(p,x-4,-30,8,385,23,7.41,cobre)
        for j in range(51):
            casco(p,x-6,j*6,12,3.81,30.43,3.72,zinco if j%4 else cromo)
    for j in range(5):
        y=j*60+26
        casco(p,0,y,84,7,6,7,cobre)
        beam(p(0,y,12),p(84,y+60,12),2.29,0x744433)


def silo():
    # Caldeira em primeiro plano. A borda de segurança fica abaixo
    # da curva da grade do MAP, sem ocultar a fileira de patrulheiros.
    x,y=-35,409
    tubo(x,y,-141,113,211,grafite)
    for i in range(9):
        a=i*tau/9
        x0,y0=x+103*cos(a),y+63*sin(a)
        tubo(x0,y0,-149,14,182,zinco)
    for z in (-113,-48,14,53,79):
        cylinder(x,y,z,145,16,grafite,48)
        ring(x,y,z,146,4.31,zinco,48)
    cylinder(x,y,91,152,29,ferro,58)
    cylinder(x,y,120,162,14,zinco,57,147)
    cylinder(x,y,134,142,6,tinta,56)
    cylinder(x,y,140,129,10,grafite,54,118)
    ring(x,y,150,111,4.72,cobre,51)
    ring(x,y,150,108,1.65,menta,51)
    for i in range(28):
        a=tau*i/28
        porca(x+134*cos(a),y+80*sin(a),140,5)
    for i in range(9):
        a=tau*i/9
        beam((x+45*cos(a),y+27*sin(a),151),
             (x+91*cos(a),y+54*sin(a),151),3.29,ferro)
    roldana(x,y,150,39,14,zinco)


def painel():
    # Monitor suspenso à esquerda da plataforma.
    def p(x,y,z):
        return x+y*.057,142-.89*x+z,88-y/.8
    casco(p,41,0,48,54,-11,11,breu)
    metal(p,41,0,48,54,.3,grafite,2.4)
    mostrador(lambda x,y,z:p(x,y,z+1.51),44,4,41,36,verde)
    for i in range(4):
        ponto(p(48+8*i,46,1.47),1.48,mel if i==0 else lima)
    for x in (44,83):
        beam(p(x,0,-4),p(x,-91,-4),2.98,zinco)
        ponto(p(x,0,-4),4.58,cobre)
    for i in range(5):
        x=9+i*11
        tubo(x,128-x*1.4,-35,4.82,179,ferro if i%2 else grafite)
        for z in (7,33,68,82):
            ring(x,128-x*1.4,z,4.9,.63,cobre,10)


if __name__=='__main__':
    rng.seed(16210)
    fundo()
    plataforma()
    trilhos()
    silo()
    painel()
    salvar('fabrica10',640,512)
