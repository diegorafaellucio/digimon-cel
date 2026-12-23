"""FACT08A e FACT08B. Gerar com python -B pc/fabrica8.py.
O console, a tela suspensa, os fios e o corpo do robô mudam de estado.
A estrutura que sustenta a passarela serve às duas cenas do MAP.
"""
from fabrica6 import *


def roldana(x,y,z,r,h,c):
    tubo(x,y,z,r,h,c)
    cylinder(x,y,z+h,r*1.1,r*.16,ferro,26)
    ring(x,y,z+h+r*.16,r*.94,r*.082,zinco,28)
    cylinder(x,y,z+h+r*.16,r*.61,r*.07,tinta,19)
    porca(x,y,z+h+r*.23,r*.39)
    for j in range(9):
        a=j*tau/9
        porca(x+r*.81*cos(a),y+.6*r*.81*sin(a),z+h+r*.16,r*.076)


def motor(x,y,z,r,c):
    box(x,y,z,r*2,r*1.76,r*.87,c,-.13)
    box(x,y,z+r*.423,r*2.1,r*1.89,r*.16,ferro,-.13)
    roldana(x,y,z+r*.45,r*.86,r*.47,zinco)
    for k in (-1,1):
        for h in (-1,1):
            porca(x+r*k*.88,y+r*h*.78,z+r*.5,r*.112)


def porao(w,h):
    # Maquinário inferior. As vigas têm dois perfis de cobre e cremalheira.
    quad((-30,-300,-270),(w+30,-300,-270),(w+30,h,-270),(-30,h,-270),0x14252a)
    for x in range(-31,w+34,66):
        for y in range(10,h,119):
            box(x,y,-241,62,115,37,pick([0x1c303c,0x203237,0x23363b]))
            if rng.random()<.45:motor(x,y,-204,u(19,33),grafite)
    for i in range(9):
        x=i*79+10
        beam((x,-70,-171),(x+126,h,-171),7.7,0x374d57,12)
        for y in range(36,h,89):
            beam((x+126*(y+70)/(h+70),y,-171),
                 (x+126*(y+70)/(h+70)+1.3,y+7,-171),9.1,zinco,10)
    for y in range(40,h+120,174):
        a=(-60,y,-147); b=(w+15,y-153,-147)
        beam(a,b,5.2,0x503737)
        for i in range(100):
            x0,y0,z0=meio(a,b,i*.01)
            box(x0,y0,z0+6,3.11,4,2.51,zinco,-.25)
        for i in range(8):
            x0,y0,z0=meio(a,b,.06+i*.13)
            beam((x0,y0,z0),(x0,y0+121,z0),3.45,cobre,6)


def face(pontos,c,z=0):
    for a,b in zip(pontos[1:],pontos[2:]):
        tri((*pontos[0],z),(*a,z),(*b,z),c)


def borda(a,b,cor=zinco,luz=False):
    # Alma, nervura superior e frisos no perfil do passadiço.
    quad((*a,-31),(*b,-31),(*b,-.31),(*a,-.31),ferro)
    beam((*a,-1.36),(*b,-1.36),2.48,cor,7)
    beam((*a,-26),(*b,-26),3.36,tinta,8)
    d=hypot(a[0]-b[0],a[1]-b[1]); n=int(d//28)
    for j in range(n):
        p=meio(a,b,(j+.3)/n);q=meio(a,b,(j+.69)/n)
        porca(*p,.57,1.78)
        if luz:beam((*p,-9),(*q,-9),1.92,menta,6)
    if luz:
        for j in range(0,n,4):
            p=meio(a,b,(j+.62)/n)
            tubo(*p,-173,8,145,grafite)
            for z in (-156,-111,-44):ring(*p,z,8.51,1.24,cobre,12)


def chapa(a,b,c,d,n,m,tom=0x536378):
    # Grade bilinear, bordas rebatidas, pontos de solda e riscos de uso.
    def p(x,y,z):
        return (*meio(meio(a,b,x/n),meio(d,c,x/n),y/m),z)
    quad((*a,-1.7),(*b,-1.7),(*c,-1.7),(*d,-1.7),tinta)
    for j in range(m):
        for i in range(n):
            x,y,_=p(i+.5,j+.5,0)
            k=.91+.092*cos(.018*x-.012*y)+.058*sin(.011*y)+u(-.039,.042)
            k+=.28*max(0,1-hypot(x-301,y-272)/169)
            t=tint(tom,k)
            metal(p,i+.004,j+.004,.992,.992,-.06,t,.018)
            for dx in (.062,.938):
                for dy in (.068,.932):
                    q=p(i+dx,j+dy,.16)
                    cylinder(*q,1.21,.21,tinta,8)
                    cylinder(*q,.91,.39,zinco,6)
            for _ in range(31):
                dx=i+u(.16,.83);dy=j+u(.1,.91)
                tri(p(dx-.091,dy,.08),p(dx+.072,dy,.08),p(dx,dy+.009,.08),tint(t,u(.77,1.2)))


def faixas(a,b,w=5):
    d=hypot(a[0]-b[0],a[1]-b[1])
    nx=(a[1]-b[1])*w/d;ny=(b[0]-a[0])*w/d
    def p(k,t,z):
        x,y=meio(a,b,k/d)
        return (x+nx*t,y+ny*t,z)
    quad(p(0,0,.37),p(d,0,.37),p(d,1,.37),p(0,1,.37),tinta)
    for i in range(0,int(d)-9,12):
        quad(p(i,0,.45),p(i+6,0,.45),p(i+9,1,.45),p(i+3,1,.45),0xcf9041)


def passarela():
    porao(640,768)
    for i in range(4):
        motor(33+i*92,481+i*15,-112,46,grafite)
    for x in (572,603,634):
        cabo([(x,180,-177),(x,278,-74),(x,331,-48),(x,412,-69),
              (x,476,-109),(x-91,565,-171)],11.2,cromo,16)
    for z in (-89,-39):
        ring(611,353,z,69,7.28,zinco,34)
        ring(611,353,z-3,69,3.28,menta,34)
    # Ponte em T e rampa inferior. A célula 110 fica na última placa.
    A=(0,143);B=(515,-19);C=(663,223);D=(105,312)
    E=(508,294);F=(466,445);G=(531,512);J=(282,611)
    chapa(A,B,C,D,6,4)
    face([D,C,E],0x4b6179,-.17)
    beam((*D,-.16),(*E,-.16),1.11,ferro,7)
    faixas((300,280),(450,256),3.7)
    chapa(D,E,F,(156,439),4,2)
    chapa((169,439),F,G,J,4,2)
    chapa(J,G,(776,811),(394,811),4,4)
    # Junção central no canto externo da esteira.
    face([D,(119,330),(169,439)],0x566674,-1.4)

    for a,b in ((A,D),(D,J),(J,(411,811)),(C,E),(E,F),(F,G),(G,(776,811))):
        borda(a,b,grafite,True)
    for a,b in [((113,318),(284,582)),((470,470),(515,506)),
                ((311,615),(393,754)),((540,544),(614,629))]:
        faixas(a,b)
    beam((*J,.21),(*G,.21),1.89,tinta,9)
    # Caixa de junção junto ao recorte na lateral.
    beam((97,386,1),(157,362,-11),5.36,zinco,8)
    def p(x,y,z):return 79+x+.32*y,384-.4*x+y,z
    casco(p,0,0,43,16,-8,15,ferro)
    metal(p,0,0,43,16,7,zinco)
    for i in range(3):
        cabo([p(29+i*4,7,8),p(24+i*4,8,16),p(11+i*4,8,21),
              p(-4+i*4,9,19),(93+i*5,401,-41),(154+i*5,445,-107)],1.64,tinta)
    for i in range(3):ponto(p(5,4+i*4,9),1.46,mel)
    # Válvulas de emergência, sob o flange direito.
    for i in range(3):
        x=520+i*21
        y=279-i*8
        beam((x,y,-25),(x+6,y+20,-20),7.91,zinco,16)
        beam((x+6,y+20,-20),(x+7,y+23,-20),6.72,fogo,14)
        box(x+7,y+24,-20,7.32,1.66,1.61,mel)
    roldana(499,329,-114,24,57,cobre)

def terminal(quebrado):
    # Painel inclinado, passageiro e chicote de cabos do terminal esquerdo.
    def p(x,y,z):
        return x+.08*(y-140),209-.307*(x-45)+y-140,z
    casco(p,39,60,178,46,-7,132,ferro)
    for k in range(3):
        casco(p,43+57*k,104,55,5,4,83,grafite)
        metal(p,43+57*k,69,55,37,125,zinco,3)
        for i in (0,1):ponto(p(49+57*k+i*41,137,12),1.23,cromo)
    def m(x,y,z):return p(x,124+z,105-y/.8)
    placa(m,43,-14,172,82,ferro,-.1)
    grelha(m,48,7,155,20,7)
    for x in (48,109,181):
        for i in range(3):ponto(m(x+i*4,34,1.4),1.31,mel if quebrado else verde)
    if not quebrado:
        mostrador(m,118,19,63,34)
    else:
        metal(m,118,19,63,34,1,tinta)
        for i in range(5):
            beam(m(149,36,2),m(149+u(-21,21),36+u(-12,12),2),.41,zinco)
    def q(x,y,z):return p(x,122+y,43-y*.52+z)
    casco(q,42,-7,174,27,-32,31,ferro)
    metal(q,42,-7,174,27,0,zinco,1.8)
    for x in (55,70,86,198):chave(q,x,6,4.41)
    teclas(q,156,-1,6,4,4.12)
    for j,color in enumerate([0x9c2229,0xf25336,0x143483,0x3690b8,tinta]):
        x=117+j*4
        pts=[p(x,130,78),p(x,136,63),p(x+6,141,50)]
        if not quebrado:pts+=[p(x+9,141,47),p(x+9,138,40)]
        else:pts+=[(140+j*4,194,48),(146+j*4,198+j*1.4,43)]
        cabo(pts,1.09,color)
        if quebrado:ponto(pts[-1],1.25,mel)
    # Armação solta, parafusos e chapa com ícone de perigo.
    if quebrado:
        a=(64,226,6);b=(224,172,25)
        beam(a,b,6.32,zinco,6)
        beam((64,225,10),(224,171,29),2.15,ferro)
        for i in range(10):
            a=tau*i/10
            beam((154,204,45),(154+u(6,12)*cos(a),204,45+u(6,12)*sin(a)),.37,menta if i%2 else gelo,5)
        box(164,203,1.51,34,12,2.47,zinco,.8)
        box(209,196,2.37,24,14,3.84,mel,-.36)
        for j in (-1,1):box(208+5*j,196,4.51,3.19,8.71,.38,tinta,-.43)
        for j in range(32):
            x,y=u(89,281),u(161,221)
            porca(x,y,.51,u(.71,2.09))
    # Tela principal e computador azul do lado esquerdo de Giromon.
    box(282,104,61,65,49,127,0x425279)
    box(254,117,48,57,25,105,ferro)
    def tela(x,y,z):return x,130+z,97-y/.8
    metal(tela,229,0,50,42,.52,zinco,3.1)
    placa(tela,234,4,40,33,breu,2)
    if quebrado:
        for i in range(7):
            beam(tela(252,21,2.14),tela(u(236,271),u(7,35),2.14),.37,grafite)
    else:
        mostrador(tela,233,4,42,33)
        for i in range(18):
            placa(tela,237,8+i*1.42,u(3,23),.46,verde,2.14)
    chave(tela,252,47,4.86)
    box(256,137,12,45,16,23,ferro)
    box(256,137,23.3,39,14,2.4,zinco)
    teclas(lambda x,y,z:(x,y,z+24.7),238,131,10,3,3.42)
    for j in range(8):box(303,128.5,9+j*4,19,1.4,2,breu)


def braco(quebrado):
    # Mesa articulada. O êmbolo íntegro deixa a passagem pela direita.
    if quebrado:
        roldana(416,127,0,49,42,zinco)
        tubo(416,116,23,22,169,cromo)
        a,b=(556,13,137),(507,185,36)
        beam(a,b,49,grafite,23)
        flange(a,meio(a,b,.15),48,zinco)
        flange(meio(a,b,.86),b,48,zinco)
        beam(b,(504,200,34),41,breu,24)
        for i in (-1,1):
            beam((503+i*44,183,27),(509+i*62,198,19),12,cobre)
        p1,p2,p3=(468,91,129),(436,146,96),(412,173,81)
        ang=.62
        kx,ky,h=414,164,42
        for i in range(4):
            cabo([(612+i*12,41,180),(610+i*12,102,100),
                  (587+i*9,135,47),(560+i*7,160,30)],4.61,tinta)
    else:
        # O topo da grade chega a y76. O cabeçote suspenso fica atrás dela.
        roldana(506,47,-1,43,52,zinco)
        tubo(506,44,37,26,141,cromo)
        for j in (16,30,53,80,97):ring(506,44,j,35,4.16,ferro,24)
        p1,p2,p3=(489,47,87),(413,54,70),(362,66,63)
        ang=.11
        kx,ky,h=367,69,20
    for a,b in [(p1,p2),(p2,p3)]:
        beam(a,b,5.83,zinco,9)
        for p in (a,b):
            ponto(p,9.77,grafite)
            x,y,z=p
            beam((x,y,z),(x,y+6,z),5.2,cromo)
            ponto((x,y+6.3,z),2.51,cobre)
    def susp(x,y,z):
        return kx+x*cos(ang)-y*sin(ang),ky+z,h+25-(x*sin(ang)+y*cos(ang))/.8
    casco(susp,-38,-21,76,42,-12,12.5,tinta)
    metal(susp,-38,-21,76,42,.7,zinco,2.51)
    placa(susp,-34,-18,68,36,tinta,2.1)
    if not quebrado:
        for j in range(7):
            placa(susp,-31,-14+j*4,u(6,53),.71,menta,2.31)
    else:
        for j in range(4):
            beam(susp(3,2,2.32),susp(u(-26,31),u(-15,17),2.43),.53,grafite)


def maquinas(quebrado):
    box(326,-55,69,763,93,157,0x25343d)
    for j in range(10):
        x=j*71
        box(x,13,101,69,41,229,pick([grafite,ferro,zinco]))
        for h in (28,57,112):box(x,34,h,53,2.4,2,tinta)
        box(x,36,41,27,2,2.91,verde if not quebrado else cobre)
    for i in range(4):
        x=551+i*23
        tubo(x,64+i*10,0,9.56,195,grafite if i%2 else zinco)
        ring(x,64+i*10,25,10,2.9,cobre)
    terminal(quebrado)
    braco(quebrado)


if __name__=='__main__':
    passarela()
    n,m=len(scene._faces),len(scene._shadows)
    for nome,quebrado in [('fabrica8',False),('fabrica8b',True)]:
        rng.seed(15908)
        del scene._faces[n:]
        del scene._shadows[m:]
        maquinas(quebrado)
        salvar(nome,640,768)
