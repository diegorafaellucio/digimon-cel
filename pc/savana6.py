"""Ponta da Savana, GIAS06A e GIAS06B. Executar python -B pc/savana6.py.
A câmera da feira corta 128 px inferiores. O primeiro plano acompanha
a grade de cada versão, sem cobrir a rota para leste.
"""
from math import pi, sin, cos, tau, hypot
from loja2 import (scene, salvar, mix, tubo, porca, escuro, ferro, aco, estanho,
                   ouro, bronze, mel, aceso, menta, tabua, carvalho)
from savana5 import rng, u, pick, pedra, acacia, medidor, cascalho, relva
from scene import tri, quad, beam, box, ball, tint, cylinder, ring, shadow
import arvores
import gramado
from arvores import _tuft, bush

W=640
norte=[(-31,512),(40,320),(58,177),(96,135),(167,114),(264,108),(333,114),
       (392,135),(457,172),(484,177),(542,201),(649,195)]
oeste=[(86,108),(150,67),(176,57),(256,56),(338,52),(376,31),(409,10),(427,-19),(860,-25)]
leste=[(148,552),(222,524),(263,487),(307,508),(348,543),(396,601),
       (440,583),(470,637),(511,680)]


def curva(pts,x):
    for (a,y),(b,v) in zip(pts,pts[1:]):
        if x<=b:return y+(v-y)*max(0,(x-a)/(b-a))
    return pts[-1][1]


def orla(x,y):
    return x>=curva(oeste,y) and (x<57 or y>=curva(norte,x))


def clareira(x,y):
    r=hypot((x-274)*.74,(y-203)*1.6)
    return min(1,max(0,(122-r-3*sin(x*.12)-4*cos(y*.132))/30))*.91


def p(x,y,z):
    return x,y+.8*z,z


def oceano():
    for i in range(206):
        y=i*2-2
        c=mix(0x6db7ed,0xfcf8dc,y/76) if y<76 else mix(0x417bbe,0x1ab6ba,(y-76)/243)
        quad(p(-16,y,-2),p(663,y,-2),p(663,y+2,-2),p(-16,y+2,-2),c)
    for j in range(14):
        cx=u(-19,677)
        cy=u(-6,42)
        for _ in range(16):
            r=u(6,22)
            x=cx+u(-44,44)
            y=cy+u(-1,1)*r
            cor=pick([0xbad7ed,0xe0f4ff,0xe9f2fc])
            for i in range(10):
                def vert(a):return p(x+cos(a)*r,y+sin(a)*r*.59,-1.97)
                tri(vert(i*tau/10),vert((i+1)*tau/10),p(x,y,-1.7),tint(cor,1-.12*sin(i*tau/10)))
    for j in range(3):
        pts=[]
        for x in range(-22,673,9):
            y=75-6*j-7*sin(x*.023+j)*cos(.044*x)-u(1,6)
            if pts:
                quad(pts[0],pts[1],p(x,76,-1.58-.06*j),p(x,y,-1.58-.06*j),[0x89b9ce,0x9ac3d3,0xbdd4e0][j])
            pts=[p(x,y,-1.58-.06*j),p(x,76,-1.58-.06*j)]
    for _ in range(1060):
        x,y=u(-13,652),u(77,414)
        if orla(x,y):continue
        t=u(2,31)
        c=pick([0x6cbdd9,0x4889bf,0x68c5d3,0xa2e4dd,0xe4fff3])
        tri(p(x-t,y,-1.6),p(x+t*.8,y+.18,-1.6),p(x+t*.3,y+u(.25,1.5),-1.6),c)
    for x,y,r in [(4,346,31),(6,321,15),(543,193,15),(575,183,22)]:
        pedra(*p(x,y,0),r,r*.56,r*1.49,0x654639)
    # Linha contínua da costa, mesmo nos extremos dos triângulos de relva.
    for x in range(63,531,3):
        y=curva(norte,x)-4
        t=curva(norte,x+3)-4
        quad((x,y,.09),(x+3,t,.09),(x+3,t+9,.09),(x,y+9,.09),0x8eaf45)


def tomada(x,y,z,r,vertical=False):
    cylinder(x,y,z,r,r*.28,escuro,24,r*.94)
    cylinder(x,y,z+r*.28,r*.92,r*.18,ferro,24,r*.95)
    ring(x,y,z+r*.47,r*.92,r*.065,aco,24)
    cylinder(x,y,z+r*.47,r*.74,.33,0xe4af5b,18)
    for j in (-1,1):
        box(x+j*r*.29,y,z+.51*r,r*.13,r*.52,1.16,escuro,.32)
        if vertical:
            box(x+j*r*.29,y,z+.92*r,r*.127,r*.45,.81*r,0x716452,.25)
            porca(x+j*r*.29,y+.16*r,z+1.14*r,2,ouro)


def bordas():
    # Paredão sobre a água e recorte estreito ao lado do remanso.
    for y in range(175,418,9):
        x=curva(oeste,y)
        pedra(*p(x-6,y+40,-46),u(9,17),12,58,pick(cascalho))
    for i in range(5):
        for y in range(239,483,24):
            x=curva(leste,y)+29+39*i+max(0,1-abs(y-264)/66)*32
            pedra(x,y,0,u(24,31),u(14,19),u(79,121),pick(cascalho))
    for _ in range(60):
        x=u(529,684)
        y=184+.53*(x-520)+u(0,28)
        _tuft(x,y+71,95,26,16,7,pick([0x85ae38,0x92ba3f,0x93bb41]),.85,True)
    acacia(633,194,1,0)
    tubo([(493,292,0),(498,292,43),(511,292,66),(552,292,69)],5,ferro)
    tubo([(594,442,1),(600,444,27),(619,445,40),(656,441,47)],6,ferro)
    tubo([(616,354,6),(616,354,83),(633,358,107),(676,351,122)],6,ferro)
    for x,y,z in [(530,287,49),(591,352,83),(623,429,37)]:
        box(x,y,z,20,10,27,aco)
        for s in (-1,1):porca(x+s*7,y+5.42,z+9)
    for x,y,r in [(163,130,4.7),(261,409,4),(16,432,3.8),(533,356,3.1)]:
        pedra(x,y,.01,r*1.37,r,r*.73,pick(cascalho))
    tomada(206,427,0,16)
    for x in [193,201,208]:
        beam((x,429,1.13),(x-4,437,1.2),2.1,aco)


def sucata():
    # A faixa superior de sucata é baixa onde a grade ainda permite
    # circulação. O conjunto vertical começa abaixo do último apoio.
    for i in range(5):
        for x in range(-28,482,36):
            y=608+38*i+.12*x
            pedra(x,y+17,.01,u(31,54),u(19,26),u(27,44),pick(cascalho))
    for _ in range(76):
        x=u(-5,454)
        y=u(548,632)+.063*x
        pedra(x,y,-.4,u(8,25),u(6,15),u(2.4,4.1),pick(cascalho))
    # Tomada e o antigo plugue de alimentação na crista do penhasco.
    tomada(352,678,45,36,True)
    tubo([(227,669,8),(227,669,53),(208,667,72),(143,662,65)],13,0x643f2b)
    cylinder(227,669,42,18,9,ferro)
    tubo([(-17,633,33),(29,625,32),(71,613,24)],11,ferro)
    beam((53,620,26),(94,609,26),18,escuro,14)
    for i in [60,69,78]:
        beam((i,619-(i-60)*.27,26),(i+3,618-(i-60)*.27,26),18.5,aco,16)
    for y in [595,617]:
        box(107,y,12,29,8,6,ouro,-.39)
    for i in range(8):
        x=u(15,401)
        y=u(673,737)
        if i%2==0:
            box(x,y,56,15,9,63,ferro,u(-.55,.51))
            box(x,y,89,18,11,4,aco)
        else:
            tubo([(x,y,12),(x,y,48),(x+13,y,63),(x+13,y,74)],2,bronze)
    for y in range(682,828,27):
        for x in range(460,715,29):
            bush(x,y,u(1.1,1.79),u(.78,1.17))


letras={
    "A":"25755","B":"65656","C":"34443","D":"65556","E":"74647","F":"74644",
    "G":"34553","H":"55755","I":"72227","L":"44447","N":"57775","O":"25552",
    "P":"65644","R":"65655","S":"34216","Y":"55222","&":"24253"," ":"00000",
}
# O letreiro bilíngue é parte da fachada no TFS. Cada traço do título
# tem extremidades próprias, mantendo as letras legíveis mesmo de perto.
kanji=(
    ("0090990900","3363663633"),                # 回
    ("020635","3039","41917659","436798"),   # 収
    ("0090","19139399","5057","1595","0797"), # 再
    ("2104","1292","5059","2585","0999"),     # 生
    ("2070742420","0545490905","6595996965"), # 品
    ("98552513316072551709294794","9375"),
    ("03938869","50543509"),                  # カ
    ("0595",),
    ("2029","2486","5062","8092"),            # ド
    ("5052","0292","18149498","5259"),         # 市
)


def texto(frase,x,y,z,t,c):
    for i,ch in enumerate(frase):
        for j,dig in enumerate(letras[ch]):
            for k in range(3):
                if int(dig)&(4>>k):
                    box(x+(4*i+k)*t,y,z-1.25*j*t,t*1.02,.47,t*1.27,c)


def letreiro():
    box(269,195,170,167,7,56,ferro)
    box(269,199,170,163,2,52,0xffdfac)
    for i,g in enumerate(kanji):
        for linha in g:
            pts=[(193+15.54*i+int(x)*1.38,201,189-int(z)*2.88)
                 for x,z in zip(linha[::2],linha[1::2])]
            for a,b in zip(pts,pts[1:]):beam(a,b,1.04,0xc63822,6)
    texto("RECYCLING & CARD SHOP",202,201,158.5,1.56,ferro)
    for x in [190,348]:
        for z in [147,192]:porca(x,200,z,.94)
    # Lista de preços ao lado da luminária.
    box(346,178,86,109,5,83,escuro)
    box(346,181,86,106,2,80,0xe6c092)
    box(304,183,86,17,1,76,0xb93420)
    for i,l in enumerate("SALE"):
        texto(l,300,184,120-18.7*i,2.89,aceso)
    for j in range(10):
        h=50+j*7.32
        box(356,182.34,h,84,.72,.64,carvalho)
        for k in range(7):
            x=317+k*11.28
            box(x,182.68,h+3.4,1.6,1,3.55,ferro)
            box(x+4.9,182.68,h+3.4,u(2,5),1,2.81,ferro)


def caixa(x,y,z,w,h):
    box(x,y,z+h*.5,w,15,h,0xa86736)
    box(x,y,z+h,w+2.2,16,2,0xd19751)
    box(x,y+7.81,z+h*.72,w,1,2,0x804229)
    box(x,y+8,z+h*.39,w*.64,.81,h*.37,0xe9bf74)
    for i in range(4):
        box(x+w*(-.2+.14*i),y+8.7,z+h*.38,w*.07,.76,h*.21,0x994623)
    for s in [-1,1]:box(x+s*w*.39,y+8,z+h*.5,1.21,.79,h,bronze)


def carta(x,y,z,c):
    # Cartas apoiadas no expositor inclinado.
    box(x,y,z,8.3,6,.52,0xffeeac)
    box(x,y,z+.35,7.35,5.24,.46,c)
    box(x,y-.52,z+.68,4.74,3,.29,0x263b52)
    ball(x,y-.68,z+1.03,1.66,.94,.59,0xeec676,7,3)
    box(x,y+1.73,z+.89,5.46,.59,.31,0xfbefca)


def banca():
    # Balcões baixos entre o NPC e a célula de compra. Na frente de cada
    # vendedor a bancada baixa ainda mais para não cobrir seus pés.
    for x,w,ator in [(187,104,210),(337,104,342)]:
        shadow(x,217,.46,w*.68,8,.52)
        for sinal in (-1,1):
            xx=x+sinal*(w*.5-2)
            box(xx,217,10,4,9,20,ferro)
            box(xx,217,1.7,7,10,3,aco)
        box(x,221,1.8,w,4,3,ferro)
        box(x,221,3.7,w,4,.72,ouro)
        for i in (-1,1):
            a,b=(x-w*.5,ator-13) if i<0 else (ator+13,x+w*.5)
            box((a+b)*.5,215,14,b-a,11,6,aco)
            box((a+b)*.5,215,18,b-a,11,2,0xe2bd81)
    for i in range(5):
        for j in range(2):
            carta(143+i*10,212+j*5.58,19.51,pick([0x227e97,0xcb4529,0x64b250,0xd38738]))
    for x in [229,238]:
        carta(x,214,19.48,0xca5d32)
    for i in range(6):
        carta(142+i*9.53,221,4.21,0x398e9b)
    for x,c in [(296,menta),(312,mel),(367,0xff7141),(382,estanho)]:
        cylinder(x,215,19,4.6,2,ferro)
        cylinder(x,215,21,3.86,5.76,c,10,2.7)
        cylinder(x,215,27,2.53,2,aco)
        ring(x,215,23,3.31,.78,aceso)


def mercado():
    # Galpão de chapa, depósito, caixas e coberturas de duas inclinações.
    box(286,158,74,290,36,144,carvalho)
    for x in range(146,431,9):
        box(x,176,76,8.67,1.01,149,tint(tabua,u(.68,1.06)))
    for x in [141,243,399,429]:
        box(x,178,74,6,7,147,ferro)
        for z in range(12,149,25):porca(x,182,z)
    for h in (9,53,92,139):
        box(284,179,h,287,4.91,3.7,escuro)
        box(284,181,h+1.4,288,2,.83,aco)
    for x in [155,183,252,278,318,377,404]:
        for i in range(1 if x in (318,377) else rng.randint(1,3)):
            caixa(x,185,22*i,25,21)
    for j in range(3):caixa(104,192,21*j,33,20)
    tubo([(421,156,22),(446,160,89),(457,167,96),(464,173,78),(464,175,12)],6,0x973522)
    cylinder(464,177,1,18,29,ferro,14,11)
    cylinder(464,177,26,12,8,escuro,14,7)
    for s in [0,1]:
        tubo([(66,232,0),(66,207+s*9,12),(73,192+s*9,21),(124,185+s*9,17)],2.8,0xb63223)
    for x in (135,243):
        box(x,211,70,4,5.1,137,ferro)
        box(x,211,9,5,6,16,aco)
        beam((x,212,104),(x,182,141),2.17,bronze)
    for a,b,y,Y,z,Z in [(135,437,153,196,155,150),(126,254,177,222,122,112)]:
        quad((a,y,z),(b,y,z),(b,Y,Z),(a,Y,Z),0x9b402b)
        for x in range(a,b,4):
            beam((x,y,z),(x,Y,Z),1.45,tint(0xd16a35,u(.78,1.14)),6)
        beam((a,Y,Z),(b,Y,Z),3.14,bronze,7)
        beam((a,Y,Z-3),(b,Y,Z-3),1.51,ouro,6)
    box(193,165,170,48,17,33,aco)
    box(193,174,173,43,2,28,ferro)
    for i in range(6):
        box(193,176,161+i*4,41,2,1.46,estanho)
    tubo([(349,199,192),(363,193,189),(389,190,164),(373,190,131),(397,192,109)],1.36,ferro)
    beam((280,187,151),(280,187,104),1.21,escuro)
    ball(280,187,93,5.79,3.78,7.91,aceso,12,7)
    cylinder(280,187,101,10,6,ferro,14,4)
    ring(280,187,101,10,.66,mel)
    banca()
    letreiro()

if __name__=="__main__":
    oceano()
    relva(640,768,clareira,orla)
    bordas()
    sucata()
    salvar("savana6",640,768)
    mercado()
    salvar("savana6b",640,640)

