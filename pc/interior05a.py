"""ROOM05A, área 214 • Restaurante da Vila.

As duas salas partilham a câmera e o fundo do disco. A distribuição de
cadeiras acompanha a colisão de cada variante. O espaço de Giromon fica
para o módulo interior05b. Este arquivo pode ser importado sem gravar nada.
"""
from interior_comum import *

tomate=0xc5382c
vermelhao=0xde5233
carmim=0x8d2325
verniz=0x8a3825
bambu=0xe6a946
soja=0x491f1b
louca=0xfff1cf
cortina=0x263f74
musgo=0x64853f
folha=0x92bc41
abobora=0xf38821
salsa=0x348651


def piso(i,j,z=0):
    """Projeção das linhas e colunas do MAP, igual para as áreas 214 e 215."""
    d=16403.76953125-66.2028503418*i-47.7063713074*j
    return ((53675.37890625*i-110217.875*j+5826323)/d,
            (43939.734375*i+31663.365234375*j-1717963.375)/d,z)


def placa_piso(a,b,w,h,z,altura,c):
    tabua([piso(a+i*w,b+j*h)[:2]for i,j in ((0,0),(1,0),(1,1),(0,1))],z,altura,c)


def regua(p,c):
    placa(p,0,0,1,1,0,c)
    placa(p,0,.01,1,.009,.035,tint(c,1.18))
    placa(p,0,.974,1,.026,.048,tint(c,.73))
    placa(p,.033,.044,.925,.012,.046,tint(c,.95))
    for _ in range(17):
        x,y=u(.04,.86),u(.06,.69)
        tri(p(x,y,.057),p(x+u(-.034,.022),y+u(.11,.28),.057),p(x+.044,y+.056,.057),
            tint(c,u(.86,1.13)))
    for x in (.176,.824):
        for y in (.072,.948):roda(p,x,y,.025,.008,.073,terra,6)


def assoalho():
    # A soleira é o único trecho onde as tábuas passam da linha 70.
    placa_piso(34,29.5,31,40.5,-3.2,2.9,0x633e32)
    placa_piso(43.82,69.91,12.41,4.28,-3,2.8,cafe)
    for i in range(14):
        for j in range(7):
            def p(a,b,z):return piso(34+(i+.983*a)*31/14,29.5+(j+.997*b)*40.5/7,z)
            c=pick([0xbd895c,0xc48e61,0xbe926d,0xcc9668,0xc5986b])
            k=1-min(.31,.06*abs(j-4)+.025*abs(i-5))
            regua(p,tint(c,k))
    for i in range(7):
        def p(a,b,z):return piso(43.85+(i+.97*a)*12.35/7,69.98+4.18*b,z)
        regua(p,mel)
    for j,c in [(69.83,terra),(69.99,ouro),(73.67,terra)]:
        placa(piso,43.83,j,12.35,.14,.27,c)
    # Faixas de madeira clara nas duas bordas da soleira.
    for i in (44.14,55.68):
        placa(piso,i,70.17,.17,3.36,.25,ouro)
        for j in range(6):roda(piso,i+.075,70.41+.569*j,.075,.046,.36,ferro,7)
    # Friso de cobre acompanha a volta completa da sala.
    for d,c in [(0,terra),(.11,bambu)]:
        pts=[(34.84+d,46+d),(34.84+d,68.87-d),(64-d,68.87-d),(64-d,46+d)]
        for a,b in zip(pts,pts[1:]):percurso(piso,[a,b],.54,c,.31)
    for j in range(16):
        x,y,z=piso(35.4,47+1.45*j)
        shadow(x,y,.31,15,6,.27)


def fundo():
    # Parede de reboco sobre lambril escuro, tesouras e marcas de uso.
    for j in range(26):
        w=40.5/26
        r=29.5+w*j
        def p(a,z,t=0):return piso(34.0+t,r+a*w,z)
        placa(p,0,-1,1,136,0,0xd4985c)
        placa(p,0,1,.993,57,.02,tint(pinho,u(.8,.98)))
        placa(p,0,52,1,79,.08,tint(0xf2cf94,u(.95,1.01)))
        for k in range(16):
            a,b=u(.08,.88),u(3,51)
            tri(p(a,b,.04),p(a+.02,b,.04),p(a,b+u(2,14),.04),tint(terra,u(1.02,1.33)))
        for k in range(16):
            a,b=u(.08,.88),u(53,129)
            tri(p(a,b,.12),p(a+.1,b,.12),p(a,b+u(.28,1.44),.12),0xe8bc78)
    for z,r,c in ((3,3,terra),(51,1.62,terra),(55,.93,bambu),(128,4,terra),(135,2,mel)):
        beam(piso(34.23,29.45,z),piso(34.23,70,z),r,c,8)
    for j in (30,44.7,57.6,69.8):
        a,b,z=piso(34.26,j)
        box(a,b,65,7.71,6,139,terra,-.5)
        for v0 in (3,46,124):
            box(a,b,v0,8.31,6.62,5.42,ferro,-.5)
            porca(a+2,b+3,v0,.87,ouro)
    # Rachaduras suaves na parede próxima ao teto.
    def p(x,h,z):return piso(34.17+z,57.9+x,h)
    for a,b in [(1.3,67),(1.57,79),(5.03,52),(10,98),(7.41,118)]:
        percurso(p,[(a,b),(a+.37,b+3),(a+.16,b+7),(a+.49,b+10)],.31,0xb7794e)
        percurso(p,[(a+.16,b+7),(a-.2,b+8),(a-.32,b+12)],.21,0xb7794e)
    # Fundo da cozinha, azulejos vitrificados e porta de serviço.
    for i in range(16):
        def q(x,h,t):return piso(34+2*(i+x),29.54+t,h)
        cor=pick([0x88b3a1,0x9cbca4,0x78aa9c])
        placa(q,0,0,1,129,0,0xd7c698)
        for j in range(5):
            placa(q,.014,j*13,.965,12.54,.06,cor)
            placa(q,.024,j*13+11,.938,.65,.08,0xd6e7b6)
    def porta(x,h,t):return piso(39.94+x*9.1,29.65+t,h)
    for x,h,d,c in [(0,126,.1,terra),(.054,118,.21,verniz),(.116,111,.28,pinho)]:
        placa(porta,x,0,1-2*x,h,d,c)
    for j in range(3):
        placa(porta,.17+.229*j,69,.204,31,.37,0xb2d5bf)
        placa(porta,.17+.229*j,97,.204,1.67,.43,branco)
    x,y,z=porta(.2,47,.4)
    ball(x,y,z,2.82,1.92,2.72,ouro)
    # Embalagens guardadas junto à entrada de serviço.
    for k in (0,1):
        a,b,z=piso(36.68,34.41)
        box(a,b,13+26*k,34,20,26,mel,.81)
        box(a,b,25+26*k,34.6,20.3,1.6,terra,.81)
        box(a,b,26+26*k,5,21,1.3,creme,.81)


def porcelana(x,y,z,r,c=branco):
    cylinder(x,y,z,r*.73,r*.35,c,17,top=r)
    cylinder(x,y,z+r*.35,r,.45,louca,17)
    ring(x,y,z+r*.4,r*.84,.062*r,cortina,17)


def frasco(x,y,z,r,c,rotulo):
    cylinder(x,y,z,r,2.15*r,c,12)
    cylinder(x,y,z+2.15*r,r,.7*r,c,12,top=.42*r)
    cylinder(x,y,z+2.83*r,r*.42,.94*r,cafe,10)
    cylinder(x,y,z+3.71*r,r*.53,.37*r,tomate,10)
    cylinder(x,y,z+.36*r,1.017*r,1.39*r,rotulo,14)
    box(x,y+.59*r,z+r,.56*r,.24,.63*r,c)
    beam((x-.52*r,y+.53*r,z+1.77*r),(x-.52*r,y+.53*r,z+2.4*r),.22,louca)


def cozinha():
    # Refrigerador de esmalte verde e caixas de saquê.
    x,y,z=piso(51.85,33.28)
    chanfro(x,y,0,38,24,97,3,0x325b54)
    for h,t in [(2,52),(56,39)]:
        chanfro(x,y+12,h,36,4,t,1.9,0x62a575)
        beam((x-12,y+15,h+t*.32),(x-12,y+15,h+t*.71),1,ferro,8)
    for dx,h in [(-3,78),(7,66),(3,37)]:
        box(x+dx,y+14.66,h,8,1,13,creme)
        ball(x+dx,y+15.41,h+5,.96,.62,1.05,tomate)
        for j in range(3):box(x+dx,y+15.3,h+2-j*2.2,5-j,.29,.52,aco)
    box(x,y,104,20,13,14,mel,.83)
    # Fogões do fundo, panelas de ferro e cabos virados para o corredor.
    placa_piso(54.5,30.7,10.8,5.4,0,32,ferro)
    placa_piso(54.38,30.4,11,5.83,32,3.4,prata)
    for i,j,r in [(56.6,34,8),(60.4,33.8,12),(63.31,32.8,9)]:
        x,y,z=piso(i,j,35.48)
        cylinder(x,y,z,1.24*r,1.8,noite,20)
        ring(x,y,z+2,.96*r,.7,azul)
        cylinder(x,y,z+2.6,r*.71,r*.67,ferro,18,top=r)
        ring(x,y,z+2.6+r*.67,r,.9,prata)
        cylinder(x,y,z+2.65+r*.67,.87*r,.32,soja,18)
        for n in range(13):
            a,b=tau*n/13,u(0,r*.64)
            ball(x+b*cos(a),y+.6*b*sin(a),z+3.07+r*.67,1.34,.81,.42,pick([bambu,salsa,tomate]),6,4)
        beam((x-r*.7,y,z+6),(x-r*1.77,y+3,z+13),1.42,terra)
    beam(piso(55,31,124),piso(65,31,124),1.61,ferro)
    for i,c in enumerate((cobre,ferro,aco,prata)):
        x,y,z=piso(55.63+2.41*i,31.07,124)
        tubo([(x,y,z),(x+1,y+2,z+2),(x+1,y+4,z-11),(x+3,y+5,z-29)],.86,terra)
        r=6.3+i*.4
        beam((x+3,y+4,z-33),(x+3,y+7,z-33),r,c,17)
        beam((x+3,y+7,z-33),(x+3,y+7.74,z-33),r*.79,tint(c,.81),17)
    # Cuba e torneira junto à janela e tábua de corte.
    placa_piso(61.19,37,3.96,7.13,0,24,aco)
    placa_piso(61.19,37,3.96,7.13,24,2,prata)
    placa(piso,61.67,39.3,3,3.1,26.07,ferro)
    placa(piso,61.94,39.57,2.45,2.59,26.24,azul)
    p=piso
    tubo([p(61.6,41.6,26),p(61.6,41.6,36),p(62.32,41.46,38),p(63,41.37,37),p(63,41.37,34)],1.03,prata)
    placa_piso(61.62,37.3,3.15,1.87,26,1.85,mel)
    beam(p(62.07,38.2,28),p(63.38,38.2,28),1.35,prata)
    beam(p(63.38,38.2,28),p(64.21,38.2,28),1,terra)
    for j,c in enumerate((salsa,soja,menta)):
        frasco(*piso(54.3+j*.94,35.22,35.6),2.5,c,creme if j!=2 else louca)


# Caligrafia vertical. Os preços e a lista de itens não fazem parte da arte.
tracos={
    'す': [[(.04,.31),(.93,.25)],[(.6,.06),(.61,.55),(.52,.68),(.37,.66),
        (.29,.54),(.34,.43),(.52,.43),(.61,.55),(.56,.81),(.33,.96)]],
    'し': [[(.29,.05),(.23,.68),(.3,.88),(.51,.96),(.73,.86),(.94,.61)]],
    'そ': [[(.22,.08),(.74,.06),(.12,.45),(.94,.38),(.62,.42),
        (.4,.57),(.36,.73),(.48,.87),(.75,.95)]],
    'ば': [[(.19,.09),(.08,.63),(.14,.95),(.24,.67)],[(.34,.34),(.87,.29)],
        [(.63,.1),(.72,.78),(.63,.89),(.46,.91),(.35,.78),(.41,.66),(.65,.66),(.95,.85)],
        [(.73,.03),(.79,.14)],[(.85,.02),(.92,.12)]],
    'め': [[(.18,.16),(.34,.64),(.5,.86)],[(.66,.05),(.5,.55),(.23,.85),(.11,.8),
        (.07,.62),(.24,.42),(.5,.29),(.77,.33),(.93,.51),(.89,.79),(.71,.94)]],
    'に': [[(.19,.09),(.09,.47),(.11,.81),(.19,.94),(.26,.69)],
        [(.39,.25),(.67,.21),(.91,.23)],[(.46,.61),(.4,.72),(.46,.81),(.63,.86),(.94,.83)]],
    'く': [[(.75,.05),(.58,.23),(.23,.49),(.47,.65),(.77,.94)]],
    'さ': [[(.1,.35),(.89,.23)],[(.41,.05),(.72,.59),(.57,.53)],[(.25,.53),(.19,.75),(.32,.91),(.68,.92)]],
    'け': [[(.17,.1),(.09,.61),(.16,.92),(.27,.69)],[(.36,.41),(.94,.34)],
        [(.73,.03),(.74,.66),(.68,.83),(.49,.96)]],
    'う': [[(.33,.02),(.65,.13)],[(.11,.47),(.48,.31),(.72,.32),(.82,.49),(.71,.75),(.38,.94)]],
    'ど': [[(.29,.08),(.41,.47)],[(.79,.29),(.4,.5),(.13,.71),(.21,.91),(.83,.9)],
        [(.7,.03),(.76,.15)],[(.85,.02),(.91,.14)]],
    'ん': [[(.51,.03),(.1,.93),(.3,.53),(.51,.4),(.6,.49),(.55,.83),(.64,.93),(.81,.87),(.98,.63)]]
}
nomes=('すし','そば','めし','にく','さけ','うどん')


def letreiro(p,nome,x,y,w,h,esp,d):
    for j,ch in enumerate(nome):
        for trace in tracos[ch]:
            percurso(p,[(x+a*w,y+(j+b)*h/len(nome))for a,b in trace],esp,cafe,d,5)


def cartazes():
    # Quadro de sugestões em papel de arroz preso à parede.
    def p(a,b,d):return piso(34.61+d,56.33-8.53*a,126-60*b)
    for j,c in enumerate((terra,ouro,0xf0d39a,creme)):
        placa(p,.008*j,.011*j,1-.016*j,1-.022*j,.014*j,c)
    for i in range(7):
        x=.064+.129*i
        for j in range(2):
            y=.073+j*.47
            if j==0:letreiro(p,nomes[i%6],x,y,.093,.31,.38,.13)
            else:
                roda(p,x+.046,y+.082,.045,.075,.1,0xc96834)
                roda(p,x+.046,y+.062,.042,.056,.13,branco)
                for k in range(3):roda(p,x+.027+.021*k,y+.056,.013,.021,.17,pick([cobre,folha,salsa]))
                for k in range(4):placa(p,x+.011,y+.184+k*.058,.068-k*.011,.014,.14,terra)
        for y in (.041,.96):roda(p,x+.042,y,.009,.013,.13,ouro)
    # Seis placas estreitas na abertura do balcão.
    for i,nome in enumerate(nomes):
        def r(x,y,t):return piso(46.85+1.83*i+1.4*x,44.96+t,127-y*39)
        placa(r,0,0,1,1,0,0x632b26)
        placa(r,.024,.01,.925,.965,.071,mel)
        placa(r,.092,.031,.82,.918,.119,creme)
        letreiro(r,nome,.18,.078,.65,.78,.51,.22)
        roda(r,.52,.912,.206,.033,.21,carmim)
        roda(r,.52,.043,.046,.015,.22,terra)


def divisoria():
    # O passa-pratos fica aberto sobre a soleira. A TV não invade a
    # área do balcão, delimitada por células 81 no piso.
    def s(x,z,d):return piso(x,44.17+d,z)
    placa(s,34.37,93,29.9,42,0,0xe6c389)
    for x,w in [(34.37,11.44),(58,6.27)]:placa(s,x,0,w,93,0,0xebc998)
    for z,r,c in [(93,2.6,terra),(132,3.3,terra),(136,1.1,mel)]:
        beam(s(34.1,z,.4),s(64.3,z,.4),r,c,6)
    for i in [35.1,45.88,58.35,63.73]:
        x,y,z=s(i,0,.2)
        box(x,y,66,9,6.7,138,terra,.82)
        for h in (2,92,128):box(x,y,h,10,7,4.1,ferro,.82)
    # Cortina de linho com barra estampada em ondas.
    for j in range(4):
        def q(a,b,d):return piso(35.44+(j+a)*2.36,44.58+.17*sin(a*pi)+d,89-b*72)
        for i in range(8):placa(q,i/8,0,.125,1,0,mix(0xc8b38c,branco,sin((i+.5)*pi/8)))
        for t in (.82,.94):placa(q,0,t,1,.022,.05,cortina)
        for i in range(5):
            v=.092+.204*i
            for k in range(3):
                placa(q,v,.063+.024*k,.09,.012,.032,0xafa082)
        for i in range(4):
            pts=[(.124+i*.25+.12*cos(pi*k/7),.91-.051*sin(pi*k/7))for k in range(8)]
            percurso(q,pts,.68,cortina,.088)
    # Baldinho esmaltado junto ao batente, na parte recuada da cozinha.
    x,y,z=s(37.11,0,-.18)
    cylinder(x,y,0,4.17,7,prata,11,top=5.43)
    ring(x,y,7,5.5,.64,aco)
    # Tampo, bandejas, pilha de tigelas e caixinha de caixa.
    placa_piso(46.13,41.35,11.91,3.55,0,9.63,0xcea46c)
    for i in range(14):
        placa(s,46.22+.842*i,.08,.79,9.44,.84,pick([pinho,mel,terra]))
    for z in (.88,8.55):beam(s(46.21,z,.84),s(57.92,z,.84),.69,terra)
    placa_piso(46.09,41.18,11.97,3.9,9.6,3.1,mel)
    beam(s(46.04,12,1),s(58.18,12,1),.85,luz)
    for j in range(3):
        placa_piso(47.16+j*2.3,42.37,2.11,1.86,12.7,.62,verniz)
        placa(piso,47.24+j*2.3,42.49,1.97,1.61,13.36,terra)
    for i in range(4):
        x,y,z=piso(55.07,43.22,12.86+i*1.64)
        porcelana(x,y,z,5.53)
    x,y,z=piso(57.1,42.86,13)
    chanfro(x,y,z,14,11,8,1.4,0x99a89c)
    box(x+1,y-2,z+10,12,6,8,creme)
    for i in range(5):box(x+1,y-2,z+14.5+i*.5,11,5.78,.4,louca)
    cartazes()


def biblioteca():
    # Estante no canto com caixas de chá, livros e televisor a válvulas.
    placa_piso(59.4,42.3,4.51,3.93,0,70,terra)
    for z in (2,19,40,69):placa_piso(59.17,42.1,4.86,4.44,z,2.7,mel)
    for j in range(2):
        for i in range(11):
            x=59.41+i*.392
            z=21.8+j*21
            def p(a,b,d):return piso(x+a*.37,46.36+d,z+b)
            h=u(11,18)
            c=pick([menta,azul,tomate,ouro,louca,vinho,mel])
            placa(p,0,0,1,h,0,c)
            for k in [2,h-3,h-2]:placa(p,0,k,1,.52,.077,luz if c!=ouro else tomate)
    for x in (60.45,62.68):
        x0,y0,_=piso(x,46.5)
        ball(x0,y0,11,1.41,.92,1.42,ouro)
    placa_piso(59.55,43.21,4,2.68,71.74,2.17,ferro)
    placa_piso(59.43,42.92,4.29,3.32,73.91,28.64,noite)
    def p(a,b,d):return piso(59.43+3.31*a,46.24+.13*d,101.83-27.34*b)
    quadro(p,.048,[ferro,preto,aco,azul])
    placa(p,.17,.18,.66,.64,1.14,ceano)
    for j in range(6):placa(p,.18,.21+j*.11,.64,.029,1.29,0xa9e6ca)
    for k in (-1,1):
        beam(piso(61.81,44.54,103),piso(61.81+k*1.91,44.54,121),.47,prata,5)
    x,y,z=piso(61.81,44.54,103)
    ball(x,y,z,3.86,2.19,2.74,ferro)
    for j in range(7):placa(p,1.042,.043+j*.056,.184,.025,1,aco)
    for j in (0,1):
        for k,c in enumerate((aco,preto,ouro)):roda(p,1.137,.578+.219*j,.071-.011*k,.091-.014*k,1+.4*k,c,12)
    for k in range(5):
        placa(piso,59.84+k*.48,43.39,.171,1.02,102.59,ferro)


def banco(i,j):
    x,y,z=piso(i,j)
    shadow(x,y,.25,7,3.8,.43)
    for k in range(3):
        a=k*tau/3-.47
        beam((x+5.72*cos(a),y+3.43*sin(a),0),(x+3.73*cos(a),y+2.24*sin(a),10),.75,ferro,6)
    ring(x,y,3,5.1,.47,aco,12)
    for h,r,c in [(9.5,5.85,cafe),(10.8,6.1,carmim),(12,5.87,vermelhao)]:
        cylinder(x,y,h,r,1.28,c,14)
    ring(x,y,13.29,4.35,.26,bambu,14)
    cylinder(x,y,13.31,.84,.14,vinho,9)


def talheres(p,x,y):
    # Hashi em par com apoio de porcelana e uma pequena faixa vermelha.
    a,b,z=p(x,y,17.71)
    box(a,b,z+.42,2.17,4,.79,louca,.8)
    for j in (-.012,.012):
        beam(p(x-.098,y+j,18.76),p(x+.26,y+j,18.27),.38,bambu,7,top=.63)
        beam(p(x+.2,y+j,18.37),p(x+.233,y+j,18.33),.65,tomate,7)


def temperos(p,x,y):
    # Pote de shoyu, pimenta e caixa de palitos sobre a bandeja.
    a,b,z=p(x,y,17.78)
    chanfro(a,b,z,15.61,6.8,1.07,1.52,soja)
    box(a,b,z+1.07,14,5.83,.19,pinho)
    frasco(a,b,z+1.14,2.49,soja,luz)
    frasco(a-5,b,z+1.14,1.75,tomate,creme)
    cylinder(a+5,b,z+1.14,1.96,5.24,menta,10)
    ring(a+5,b,z+5.34,1.96,.31,luz,12)
    for j in range(7):
        dx,dy=u(-1.04,1.04),u(-.74,.74)
        beam((a+5+dx,b+dy,z+6.27),(a+5+dx*1.61,b+dy*1.6,z+u(8,12)),.26,creme,5)


def lamen(x,y,z):
    cylinder(x,y,z,3.8,1.22,cortina,18)
    cylinder(x,y,z+1,4.42,4.15,louca,18,top=8.34)
    ring(x,y,z+4.05,7.37,.44,cortina,18)
    ring(x,y,z+5.14,8.31,.43,branco,18)
    cylinder(x,y,z+5.21,7.65,.25,0xca6b1f,18)
    for j in range(4):
        tubo([(x-4+j+.45*sin(i*2),y-2+.6*i,z+5.68)for i in range(8)],.31,luz)
    ball(x+3,y+.74,z+5.62,3.2,1.52,.84,branco)
    ball(x+3.52,y+.86,z+6.24,1.27,.84,.61,abobora)
    for j in range(7):
        box(x+u(-1,3),y+u(-3.51,-1.75),z+5.89,1.36,.82,.58,pick([salsa,folha]),u(0,pi))


def mesa(i,j,w,h,prato=0):
    pts=[piso(i+w*a,j+h*b)[:2]for a,b in [(0,0),(1,0),(1,1),(0,1)]]
    p=bilinear(pts)
    placa(p,.02,.02,.98,.98,.27,0x694537)
    for a in (.11,.89):
        for b in (.09,.91):
            x,y,_=p(a,b,0)
            cylinder(x,y,0,1.75,14.5,terra,8,top=2.38)
            cylinder(x,y,0,1.93,2.25,ferro,8)
            cylinder(x,y,2.21,1.81,.91,ouro,8)
    for a in (.11,.89):beam(p(a,.09,5.4),p(a,.91,5.4),1.04,terra)
    tabua(pts,13.95,1.98,cafe)
    tabua(pts,15.93,1.46,pinho)
    placa(p,0,0,1,1,17.41,vermelhao)
    placa(p,.021,.021,.958,.958,17.45,tomate)
    placa(p,.044,.044,.912,.912,17.49,bambu)
    placa(p,.051,.051,.898,.898,17.53,tomate)
    for _ in range(28):
        a,b=u(.06,.91),u(.08,.92)
        tri(p(a,b,17.58),p(a+.033,b,17.58),p(a,b+.024,17.58),tint(tomate,u(.77,1.14)))
    for a in (.094,.906):
        for b in (.094,.906):
            roda(p,a,b,.019,.014,17.61,bambu,8)
    if prato in (0,2):temperos(p,.66,.39)
    if prato in (1,3):
        lamen(*p(.57,.51,17.71))
        talheres(p,.35,.74)
    if prato in (2,4):
        porcelana(*p(.31,.69,17.71),4.45)
        talheres(p,.34,.41)


def lanterna():
    # Luz em gradações na parede e lampião de papel sanfonado.
    def parede(a,b,d):return piso(34.14+d,65.92-a*.101,97+b)
    for k in range(18):
        r=1-k/18
        roda(parede,0,0,28*r,28*r,.004*k,mix(0xf2cf94,0xffcf65,(1-r)**.79),32)
    x,y,h=piso(35.48,66.13,97)
    beam(piso(34.13,66.13,126),(x,y,126),.95,terra)
    beam((x,y,h+15.23),(x,y,126),.51,ferro)
    for t in (-1,1):
        beam((x,y,h+21),(x+4*t,y,h+15),.43,aco)
    def r(z):return 10.21*(1-abs(z/17.34)**3)**.62
    for k in range(18):
        z=-14.4+k*1.6
        c=mix(tomate,0xfc6424,1-abs((z+.8)/15))
        cylinder(x,y,h+z,r(z),1.61,c,22,top=r(z+1.6))
        ring(x,y,h+z,r(z),.21,carmim,22)
    for z in (-16.2,14.22):
        cylinder(x,y,h+z,6.78,2.18,cafe,18)
        ring(x,y,h+z+.86,6.74,.42,ouro,18)
    # Emblema da casa, tigela fumegante em tinta marfim.
    def p(t,z,d=0):
        return (x+(r(z)+d)*sin(t),y+.6*(r(z)+d)*cos(t),h+z)
    for k in range(14):
        a,b=k/7-1,(k+1)/7-1
        quad(p(.63*a,-.67,.57),p(.63*b,-.67,.57),p(.33*b,-5.62,.57),p(.33*a,-5.62,.57),branco)
    placa(p,-.24,-7.12,.48,.91,.89,branco)
    for t in (-.37,0,.37):
        percurso(p,[(t+.062*sin(i*.74),.91+.47*i)for i in range(14)],.41,creme,.74)
    for z in (9.61,-10.73):
        ring(x,y,h+z,r(z),.51,bambu,22)


def leque():
    # Varetas de bambu e motivos de montanha em dobras de papel.
    def p(t,r,d=0):
        return piso(34.39+d,61.26-.101*r*sin(t),71+r*cos(t))
    for i in range(22):
        a,b=-1.1+.1*i,-1+.1*i
        s,t=.17*(i%2),.17*(1-i%2)
        for r,h,c in ((7.23,20,creme),(18.42,20.02,laca),(16.93,17.56,tomate)):
            d=.027*(r>8)
            quad(p(a,r,s+d),p(b,r,t+d),p(b,h,t+d),p(a,h,s+d),tint(c,(1,.93)[i%2]))
        k=11.62+2.74*sin(7*a)+.84*sin(14*a)
        j=11.62+2.74*sin(7*b)+.84*sin(14*b)
        quad(p(a,7.32,s+.047),p(b,7.32,t+.047),p(b,j,t+.047),p(a,k,s+.047),menta)
        beam(p(a,.3),p(a,8.87,s+.048),.24,terra,4)
    beam(p(1.1,.3),p(1.1,8.82,.054),.24,terra,4)
    ball(*p(0,0),1.21,.8,1.22,ouro)


def sala():
    inicio(214,512,384)
    assoalho()
    fundo()
    cozinha()
    divisoria()
    biblioteca()
    lanterna()
    leque()
    for i,j in ((35.6,49.32),(35.46,59.54)):
        x,y,z=piso(i,j)
        vaso(x,y,z,4.61)
        folhagem(x,y,z+5.38,7.04)
    for i,j in [(37.2,51.93),(37.14,58.63),
                (57.79,49.37),(61.11,49.57),(63.95,53.57),(58.92,56.52),(62.36,56.32),
                (60.74,68.93),(64.04,65.42),(64.04,61.62)]:
        banco(i,j)
    mesa(35.58,52.94,3.74,4.45)
    mesa(39.48,52.94,3.74,4.45,4)
    mesa(57.05,51.02,2.95,4.32)
    mesa(60.16,51.02,2.95,4.32,1)
    mesa(59.13,58.63,4.18,4.31,4)
    mesa(59.13,63.13,4.18,4.31)


def montar():
    sala()
    for i,j in [(35.58,63.27),(35.58,66.73),(38.73,68.45),(40.54,60.87),(42.46,64.22)]:
        banco(i,j)
    mesa(36.89,62.09,4.41,5.14,2)
    salvar("interior05a",512,384)


if __name__=='__main__':montar()

