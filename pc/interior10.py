"""ROOM10, área 205 • Casa de Jijimon reformada."""
from interior_comum import *


def chao():
    # A prancha mais longa acompanha a fuga para o quarto. A entrada sul
    # se alarga junto à fileira de células 51.
    pts=[(11,133),(326,98),(489,245),(74,351)]
    tabua(pts,-4,3.8,terra)
    p=bilinear(pts)
    for j in range(14):
        for i in range(3):
            def q(a,b,z):return p((i+a)/3,(j+.98*b)/14,z)
            madeira(q,tint(pick([0xe4a960,0xe7ab64,0xdca567]),u(.97,1.03)),45)
    pts=[(214,293),(387,251),(443,319),(266,367)]
    tabua(pts,-4,3.85,terra)
    p=bilinear(pts)
    for j in range(5):
        def q(a,b,z):return p(a,(j+b*.98)/5,z)
        madeira(q,0xd39955,52)
    for a,b in [((73,350),(235,309)),((263,366),(445,318)),((401,268),(489,245))]:
        for j in range(18):
            def p(k,z):
                return a[0]+(b[0]-a[0])*k/18,a[1]+(b[1]-a[1])*k/18,z
            quad(p(j,0),p(j+1,0),p(j+1,-8),p(j,-8),mel)
            tri(p(j,-1),p(j+1,-1),p(j+.5,-8),cafe)
    # Tapete com o aparelho, tecido em vermelho, botões de esmalte e tela de vidro.
    p=bilinear([(184,199),(272,185),(296,211),(205,227)])
    for j,c in enumerate([vinho,luz,laca]):
        b=j*.016
        placa(p,b,b*2,1-2*b,1-4*b,.41+.07*j,c)
    for i in range(33):
        for d in (0,1):placa(p,.02+.029*i,d-.047,.017,.089,.66,creme if i%3 else vinho)
    for i,c in enumerate([cafe,branco,azul,ceano]):
        a=i*.024
        placa(p,.063+a,.14+a,.54-2*a,.72-2*a,.68+i*.064,c)
    for j,row in enumerate(['1100011','0111110','1111111','1011101','1111111','0100010']):
        for i,c in enumerate(row):
            if c=='1':placa(p,.177+.049*i,.282+.076*j,.051,.077,1,noite)
    for y,c in [(.22,luz),(.5,menta),(.78,azul)]:
        for i,m in enumerate([vinho,c,branco]):
            roda(p,.85-.009*i,y-.013*i,.061-.021*i,.127-.044*i,.79+.11*i,m)
    placa(p,.63,.44,.132,.099,.93,branco)
    placa(p,.68,.28,.043,.39,.95,branco)
    # Esteira de junco atrás de Jijimon.
    p=bilinear([(131,156),(221,143),(263,168),(162,185)])
    placa(p,0,0,1,1,.29,pinho)
    for i in range(58):placa(p,i/58,0,.0157,1,.38,tint(creme,u(.69,.87)))
    for t in [0,.97]:placa(p,0,t,1,.027,.45,terra)


def estrutura():
    # O arco à esquerda dá acesso à área 206. A tesoura de madeira passa
    # por trás do vão, sem encobrir quem vem do quarto.
    a=parede((0,129),(296,97),222,pinho)
    b=parede((296,97),(527,204),316,mel)
    for p in (a,b):
        for i in range(21):
            x=i/21
            c=tint(0xd9944e,u(.91,1.04))
            placa(p,x,0,.047,248,.15,c)
            placa(p,x,0,.004,248,.25,tint(c,1.17))
            for j in range(19):
                z=u(0,208)
                t=x+u(.006,.043)
                tri(p(t,z,.38),p(t+.002,z+.33,.38),p(t,z+u(2,19),.38),tint(c,u(.83,1.26)))
        for z,r,c in [(4,3.8,terra),(11,1.24,mel),(76,5.5,ferro),(80,1.1,prata),(84,1.14,ouro)]:
            beam(p(0,z,2),p(1,z,2),r,c)
        for j in range(12):porca(*p(j/12,75,6),1.62)
    for x,y in [(13,129),(119,124),(296,101),(508,201)]:
        cylinder(x,y,0,6.2,251,aco,8)
        for z in (0,67,90):
            cylinder(x,y,z,7,4,ferro,8)
            ring(x,y,z+4,6.1,.77,ouro)
    p=fachada(18,67,94,57,82,-7)
    quadro(p,.026,[terra,mel,vinho])
    for j in range(2):
        placa(p,.04+.46*j,.062,.45,.92,1.13,0xa4373c)
        for t in (.03,.38):placa(p,.047+.46*j+t,.064,.008,.91,1.3,ouro)
    roda(p,.49,.76,.23,.32,1.55,ouro)
    roda(p,.49,.8,.207,.25,1.75,vinho)
    for i in [-1,1]:placa(p,.49+.048*i,.47,.039,.39,1.94,creme)
    placa(p,.49,.05,.011,.94,2.12,terra)
    placa(p,.033,.91,.945,.086,2.5,cafe)
    # Caibros no alto do sótão e ornamento circular.
    for x,t in [(12,99),(36,146),(319,451)]:
        y=125 if x<160 else 114
        a=(x,y,74)
        b=(t if x<160 else 216,y,226)
        beam(a,b,6.25,terra)
        beam((x,y+4,74),(b[0],y+4,226),2.2,mel)
    p=fachada(243,0,42,40,131,-2)
    for j in range(6):
        t=j*pi/3
        percurso(p,[(.5,.5),(.5+cos(t)*.44,.5+sin(t)*.44)],1.1,ferro,1)
    for j in range(32):
        a=j*tau/32
        b=a+tau/32
        percurso(p,[(.5+.44*cos(a),.5+.44*sin(a)),(.5+.44*cos(b),.5+.44*sin(b))],2.35,ferro,1)
    roda(p,.5,.5,.115,.111,3,ouro)
    # Gaveteiro de roupas e painel luminoso.
    for z in [0,15]:
        box(268,113,z+7,66,15,14,terra,-.18)
        box(268,121,z+7,62,2,12,creme,-.18)
        for i in (-15,15):ball(268+i,123-.114*i,z+7,2,1.51,2.35,cobre)
    box(268,114,31,70,18,3,pinho,-.18)
    p=fachada(234,61,37,28,76,-3)
    quadro(p,.048,[terra,ouro,menta,0x106053])
    placa(p,.19,.25,.49,.53,1.16,ceano)
    for j in [0,1,2]:roda(p,.79,.29+.21*j,.033,.058,1.35,luz)
    # Retrato emoldurado ao lado do fogão.
    p=fachada(326,54,27,42,91,8)
    quadro(p,.038,[cafe,mel,ouro,creme])
    roda(p,.47,.44,.23,.21,1.55,0xb26530)
    roda(p,.45,.38,.19,.16,2,ouro)
    for x in (.39,.54):roda(p,x,.36,.024,.037,2.17,noite)
    placa(p,.24,.741,.55,.032,2.1,terra)


def vitrine():
    # Miniaturas e ferramentas. O topo fica abaixo da guarnição da parede.
    shadow(173,141,.53,52,9,.46)
    box(171,125,25,87,16,50,terra,-.15)
    for x in (132,210):
        y=140-(x-132)*.09
        box(x,y,28,5,9,57,mel,-.15)
        for z in (4,24,51):porca(x,y+5,z,1.6,ouro)
    for x in (151,189):
        y=143-.09*(x-132)
        box(x,y,13,34,2,19,pinho,-.15)
        box(x,y+1,13,29,1,15,mel,-.15)
        ball(x,y+2,14,2.3,1.61,2.38,ouro)
    for z in [25,53]:box(171,134,z,92,20,4,pinho,-.15)
    for j in range(8):
        x=140+j*8.85
        y=143-j*.83
        cor=pick([prata,laca,menta,azul,creme])
        if j%3:
            cylinder(x,y,27,3.18,7.1,cor)
            cylinder(x,y,34,2.41,3,ouro)
            ring(x,y,31,3.1,.41,creme)
        else:
            box(x,y,33,5,5,12,cor)
            box(x,y+3,32,5,.63,1.1,luz)
    for x,c in [(141,laca),(164,ouro),(191,prata)]:
        y=136-.09*(x-140)
        ball(x,y,60,5.5,3.5,5,c)
        ball(x+1,y,66,5.2,3.4,4.44,c)
        for i in (-1,1):
            cylinder(x+i*2.41,y,68,1.94,4,creme,6,top=.22)
            ball(x+i*2.3,y+3,66,.88,.66,1.12,preto)
            ball(x+i*5.5,y+1,61,2.1,1.42,2.46,creme)


def fogao():
    # Fogão de ferro fundido, forninho de lenha e tubulação.
    a,b=411,182
    for dx in (-24,24):
        for dy in (-11,11):
            beam((a+dx,b+dy,0),(a+dx*.89,b+dy,38),4,ferro,7,top=7)
            cylinder(a+dx,b+dy,0,5.5,3,aco,9)
    chanfro(a,b,12,57,31,43,3.5,ferro)
    chanfro(a,b,53,61,35,6,2.8,aco)
    box(a,b+17,33,45,4,30,noite)
    box(a,b+20.94,33,39,2,24,0x9d2d27)
    for j in range(12):
        x=a+u(-16,16)
        y=b+22.08
        h=u(9,19)
        tri((x-3,y,23),(x+3,y,23),(x+1,y,23+h),pick([laca,ouro,luz]))
    for i in range(7):
        x=a-18+6*i
        beam((x,b+23,22),(x,b+23,46),1.17,aco)
    for z in [22,45]:beam((a-21,b+22,z),(a+21,b+22,z),1.83,prata)
    cylinder(a+3,b-4,58,19,89,ferro,25)
    for z in (58,105,139):
        ring(a+3,b-4,z,19,1.7,aco)
        ring(a+3,b-4,z+2.4,19,.69,ouro)
        for k in range(6):porca(a+3+18*cos(k*pi/6),b-4+11*sin(k*pi/6),z,1.42)
    cylinder(a+3,b-4,143,19,17,aco,19,top=12)
    cylinder(a+3,b-4,159,12,98,ferro,20)
    for dx in [-12,13]:
        cylinder(a+dx,b+12,59,4.3,9,prata)
        cylinder(a+dx,b+12,68,4.3,1.1,creme)
        cylinder(a+dx,b+12,69.2,3.1,.12,cafe)
    # Balcão de chapa dobrada, chaleira e cesta.
    pts=[(387,230),(460,214),(487,237),(405,254)]
    tabua(pts,0,36,ferro)
    tabua(pts,36,5.4,aco)
    for z in (5,31):beam((405,254,z),(487,237,z),1.4,ouro)
    for x in [419,451]:
        y=254-(x-405)*.21
        box(x,y,18,27,2,17,noite,-.34)
        box(x,y+1,18,24,2,14,ferro,-.34)
        beam((x-5,y+4,21),(x+5,y+2,21),.93,prata)
    ball(414,237,48,9,5.4,8.5,menta)
    cylinder(414,237,55,5.3,1.8,prata)
    ball(414,237,58,1.41,1,2,noite)
    tubo([(406,237,47),(401,237,52),(398,237,54)],1.6,aco)
    for j in range(13):
        def q(i):return 414+8*cos(i*pi/13),237,52+10*sin(i*pi/13)
        beam(q(j),q(j+1),.99,ferro)
    for j in range(9):ring(450,229,42+j*1.83,13,.96,mel if j%2 else pinho)
    cylinder(450,229,56,12.2,.78,terra,20)
    for j in range(11):
        a=j*tau/11
        cylinder(450+12*cos(a),229+7.2*sin(a),42,.84,15,terra,6)
    cylinder(439,241,42,3.68,9,prata)
    cylinder(439,241,51.21,2.73,.28,terra)
    # Frigideira, concha e espátula nos ganchos de latão.
    for x in [459,477,497]:
        y=115+.46*(x-296)
        porca(x,y,91,3.3,ouro)
        beam((x,y+2,90),(x-5,y+2,54),1.7,ferro)
        if x==477:
            beam((x-5,y,48),(x-5,y+6,48),11,ferro,18)
            beam((x-5,y+6,48),(x-5,y+7,48),9,aco,17)
        elif x==459:ball(x-5,y+3,52,4,3,6,prata)
        else:box(x-5,y+3,51,10,3,16,aco)
    shadow(411,193,.43,33,13,.45)
    shadow(437,247,.45,52,12,.51)


def terminal():
    # Terminal azul do gatilho 85, abaixo da escada e à esquerda da passagem.
    x,y=64,256
    shadow(x,y,.31,28,12,.51)
    for j in (-16,16):
        cylinder(x+j,y,0,3,28,ferro,9)
        cylinder(x+j,y,1,4,4,aco,9)
    chanfro(x,y,24,48,26,12,4,cobre)
    chanfro(x,y,35,50,26,3,3,ouro)
    chanfro(x,y,37,32,19,2,2,azul)
    box(x,y+3,39,24,9,1.93,ceano)
    box(x,y+3,40,20,6,.71,branco)
    box(x,y-6,39,24,1.7,1.42,preto)
    for j in range(5):box(x+20,y-6+j*3,38,4,2,.98,laca if not j else creme)
    tubo([(x-13,y-9,38),(x-12,y-11,43),(x+5,y-11,43),(x+8,y-9,38)],1.87,ferro)
    # Panela de pressão em primeiro plano, fora da trilha do personagem.
    a,b=114,332
    shadow(a,b,.53,35,14,.56)
    cylinder(a,b,0,22,24,ferro,23,top=27)
    for z,r in [(3,23),(19,26),(24,27)]:ring(a,b,z,r,1.5,aco,23)
    cylinder(a,b,24,26,3.41,prata,23,top=23)
    cylinder(a,b,27,23,3,aco,23,top=15)
    ring(a,b,30,15,1.12,prata)
    for t in (-1,1):
        beam((a+16*t,b,24),(a+37*t,b-1,29),3.73,ferro,8,top=2)
        beam((a+30*t,b-1,28),(a+41*t,b-2,30),3.2,noite,9)
    cylinder(a,b,30,2.3,8,ouro)
    ball(a,b,38,5,3,3.5,ferro)


def montar():
    inicio(205,512,384)
    chao()
    estrutura()
    vitrine()
    fogao()
    terminal()
    salvar("interior10",512,384)


if __name__=='__main__':
    montar()
