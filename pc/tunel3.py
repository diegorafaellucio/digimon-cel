"""TUNN03 e TUNN03_2, galerias em escavação e abertas.

python -B pc/tunel3.py grava as duas malhas do mesmo ponto de vista.
Na área 26 o Drimogemon ocupa (476.22,536.07). Na área 126 a passagem
continua até o sul, nas duas células 111. A entrada oeste é comum.
"""
from math import sin, cos, tau, hypot
from tunel1 import (scene, salvar, poeira, falha, tubo, bracadeira, grade, luz, fio,
                    ACO, INOX, COBRE, FERRO, PRETO, rocha, rocha_alta, veio, curva,
                    ponto, mix, entre, rng, pick, u)
from scene import box, tri, quad, beam, ball, shadow, tint, cylinder, ring

W,H=896,640
norte=[(-32,243),(73,248),(146,221),(216,198),(267,176),(318,124),
       (369,93),(436,89),(534,91),(585,103),(672,177),(948,291)]
leste=[(-28,575),(90,601),(176,653),(221,663),(271,631),(317,617),(386,602),
       (423,580),(467,551),(517,528),(563,520),(680,502)]
# Limites da ilha de pedra separando os braços do túnel. O cume fica
# entre o corredor que vem de oeste e o poço de escavação, sem cobri-los.
borda_o=[(231,393),(247,366),(271,338),(295,308),(315,270),(335,211),
         (348,146),(359,66),(365,-29),(695,-29)]
borda_l=[(231,396),(243,428),(266,433),(319,422),(328,417),(349,397),
         (371,380),(413,365),(471,375),(517,369),(550,355),(690,342)]
fecho=[(213,546),(360,539),(420,572),(474,570),(543,538),(688,518)]


def veios_piso(x,y):
    d=min(y-curva(norte,x),curva(leste,y)-x)
    if y>236:d=min(d,max(x-curva(borda_l,y),curva(borda_o,y)-x,236-y))
    base=.51+.17*sin(x*.069+y*.023)+.14*sin(x*.013-y*.063)+.12*cos(.074*y-.14*x)
    c=mix(0x925635,0xcb8857,base)
    c=tint(c,.68+.31*min(1,max(0,d/56)))
    c=mix(c,0x56353a,.42*max(0,1-hypot(x-456,y-349)/139))
    return mix(c,0xfec36d,.69*max(0,1-hypot(x-592,y-385)/116))


def escadaria():
    # Degraus de lajes irregulares subindo em direção ao salão a oeste.
    for i in range(10):
        x=116-i*13.2
        y=291-i*.87
        w=58+i*2.49
        n=4+i%2
        for j in range(n):
            a=y-w*.5+j*w/n
            b=a+w/n-.69
            z=u(1.44,2.42)
            c=tint(0x887d6c,u(.83,1.22))
            def p(dx,s,h):return x+dx-(s-y)*.21,s,h
            quad(p(-11,a,z),p(-11,b,z),p(0,b,z),p(0,a,z),c)
            quad(p(0,a,z),p(0,b,z),p(2.35,b,.32),p(2.35,a,.32),tint(c,.58))


def divisoria():
    # Rochedo no centro. A seção cresce a partir da ponta da formação e
    # torna-se uma massa contínua no primeiro plano da cena.
    anterior=[]
    perfil=[u(.76,1.23) for _ in range(22)]
    for y in range(234,699,12):
        a=curva(borda_o,y)
        b=curva(borda_l,y)
        linha=[]
        for i in range(22):
            t=i/21
            r=min(1,(y-232)/97)
            h=(12+sin(t*2.78)*51+min(124,(y-229)*.48))*r
            x=a+(b-a)*(t+u(-.015,.015))
            linha.append(ponto(x,y+u(-3,3),h*perfil[i]+u(-3,4)))
        if anterior:
            for i in range(21):
                p,q,s,v=anterior[i],anterior[i+1],linha[i+1],linha[i]
                c=mix(0x704035,0x231c29,(y-260)/233)
                tri(p,q,s,tint(c,u(.72,1.17)))
                tri(s,v,p,tint(c,u(.76,1.13)))
        anterior=linha
    for y in range(262,709,29):
        a=curva(borda_o,y)
        b=curva(borda_l,y)
        if b-a<72:continue
        for x in range(int(a)+38,int(b)-20,34):
            z=min(182,(y-214)*.84)
            r=min(1,(y-225)/116)
            cor=mix(0x713f32,0x251c2b,min(1,(y-253)/256))
            xx=x+u(-7,7)
            yy=y+17+max(0,1-abs(x-172)/97)*26
            xx=min(xx,curva(borda_l,yy)-51)
            rocha(*ponto(xx,yy,z*.81),u(31,46)*r,u(13,24)*r,u(33,66)*r,tint(cor,u(.77,1.12)),9)


def caverna():
    poeira(W,H,veios_piso)
    escadaria()
    falha(norte,332,0x251d2c,0x905336)
    falha(leste,483,0x171728,0x583635,True,True)
    for x in range(-12,709,20):
        y=curva(norte,x)
        rocha_alta(x,y-13,-1,u(16,29),u(9,16),u(153,333),pick([0x583638,0x764232,0x884636]),12)
        shadow(x,y,1,27,11,.68)
        for _ in range(9):
            r=u(.7,6)
            rocha(x+u(-9,10),y+u(-5,8),0,r*1.41,r*.85,r*.86,pick([0x744434,0x965735,0x643534]))
    for j in range(8):
        for y in range(117,784,37):
            x=curva(leste,y)+83+44*j
            c=mix(0x693930,0x1b1928,.18+j*.16)
            rocha_alta(x+u(-8,9),y,0,u(33,47),u(16,28),u(39,98),tint(c,u(.78,1.12)))
    divisoria()
    for _ in range(269):
        y=u(246,662)
        x=curva(leste,y)+u(-9,4) if rng.random()<.5 else curva(borda_l,y)+u(-3,9)
        r=u(.6,5)
        rocha(x,y,0,r*1.39,r*.77,r*.82,pick([0x5d332b,0x744235,0x894530]))
    for x,y in [(171,216),(277,165),(386,97),(546,93),(638,251),(575,412),(373,407),(333,297)]:
        veio(x,y,0,u(.64,1.21))


def madeira(x,y,h):
    box(x,y,h*.5,14,11,h,0x985125)
    for j in range(5):
        xx=x+u(-6,6)
        tri((xx,y+5.7,3),(xx+1.17,y+5.7,2),(xx+u(-2,2),y+5.7,h*u(.61,1)),0x713b28)
    for z in (9,h-8):
        box(x,y,z,15.5,12,6,FERRO)
        for j in [-1,1]:
            ball(x+3.7*j,y+6.4,z,1.28,.74,1.28,COBRE)
    shadow(x,y,.73,19,8,.67)


def escavacao():
    falha(fecho,166,0x221b29,0x673a35,True)
    for x in range(301,635,31):
        y=curva(fecho,x)
        rocha_alta(x,y+54,-2,u(31,48),19,u(22,43),pick([0x542d30,0x6d4032,0x653931]),6)
    # ATC 158 fica em frente ao último lote depositado junto à rocha.
    for _ in range(138):
        x=u(373,555)
        y=curva(fecho,x)+u(-7,14)
        r=u(1,7)
        rocha(x,y,0,r*1.2,r*.79,r*.91,pick([0x854231,0x985328,0x79402c]))
    for x,y,h in [(426,316,66),(343,409,77),(656,291,124),(601,404,95),(562,511,58)]:
        madeira(x,y,h)
    # As escoras curtas ficam nas bordas do vão, preservando o caminho.
    for a,b in [((343,409,63),(309,402,99)),((426,316,62),(375,305,88)),
                ((562,511,54),(606,511,103)),((656,291,118),(737,275,175))]:
        beam(a,b,10,0x9e582a,4)
        bracadeira(a,b,9,COBRE)
    # Trave inclinada no arco de entrada da escavação.
    viga_a,viga_b=ponto(294,331,169),ponto(392,281,152)
    beam(viga_a,viga_b,8.7,0x794129,4)
    for t in (.11,.77):
        bracadeira(entre(viga_a,viga_b,t),viga_b,8.2,FERRO)
    # Luminária de obra com lâmpada quente, aleta inclinada e gaiola.
    beam((601,404,28),(600,405,24),6,FERRO,10)
    beam((600,405,24),(589,407,16),6.15,0xffd554,14)
    ball(589,407,16,5.84,3.74,5.46,0xfff9b6)
    for i in (-1,1):
        beam((600+i*4,409,25-i*5),(586+i*4,411,16-i*5),.65,FERRO)
    for j in range(3):
        x=589+5*j
        z=17+3*j
        beam((x-4,411,z+5),(x+4,411,z-5),.52,FERRO)
    fio((601,404,33),(656,291,94),24,1.15,PRETO)


def flange(x,y,z,r):
    cylinder(x,y,z,r,4,FERRO,18)
    cylinder(x,y,z+4,r*.97,1.5,ACO,18)
    for i in range(8):
        a=i*tau/8
        cylinder(x+cos(a)*r*.78,y+sin(a)*r*.49,z+5,r*.084,1.81,INOX,6)


def concluida():
    grade(231,195,0,22,305)
    grade(643,170,0,19,245)
    tubo([(353,108,-1),(355,108,96),(380,108,257)],10,ACO)
    # A tubulação assenta sobre o paredão central. O trecho que cruzava
    # o jogador no original passa pela borda para deixar a escada visível.
    pts=[(-44,641,216),(103,564,213),(213,519,203),(268,481,188),
         (316,455,180),(372,394,152),(411,363,123)]
    tubo(pts,16,0x849599)
    for i in range(1,6):
        bracadeira(pts[i],pts[i+1],16,FERRO if i%2 else ACO)
    tubo([(339,593,135),(345,589,169),(329,586,202),(314,576,228)],24,FERRO)
    flange(314,576,228,32)
    flange(345,589,169,24)
    cylinder(739,383,-2,61,263,FERRO,24,55)
    for z in (7,43,179,245):
        ring(739,383,z,60-z*.02,4.1,ACO,24)
    flange(739,383,262,59)
    tubo([(757,370,265),(755,370,430),(755,370,526)],20,ACO)
    tubo([(742,386,271),(708,378,332),(678,325,355),(653,302,381),(643,295,445)],14,ACO)
    tubo([(668,237,-1),(676,239,94),(692,261,176),(710,304,218)],19,0x737e87)
    tubo([(791,758,191),(725,614,213),(656,517,229),(668,431,238),
          (676,371,239),(705,345,219)],21,0x677880)
    for x,y,z in [(725,614,213),(656,517,229),(668,431,238)]:
        bracadeira((x,y,z),(x-6,y-22,z+4),21,FERRO)
    luz(741,416,258,1.6)
    luz(314,576,234,1.4)


def gerar(aberto):
    scene._faces.clear()
    scene._shadows.clear()
    rng.seed(2603126)
    caverna()
    if aberto:concluida()
    else:escavacao()
    salvar("3b" if aberto else 3,W,H)


if __name__=="__main__":
    gerar(False)
    gerar(True)

