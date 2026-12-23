"""MIST02 · Árvore dos sinos. Gerar com python -B pc/nevoa2.py."""
from nevoa1 import *


def sinos():
    # Portal de peroba: as sapopemas abraçam a cavidade. O pé fica ao
    # sul da rota 110–51, para preservar a travessia atrás da árvore.
    y=554
    toco(213,y+22,91,206,-45)
    for k in (-1,1):
        ramo([(176,576,189),(215+k*51,592,156),(224+k*83,599,128),
              (235+k*98,588,76),(225+k*154,559,19),(235+k*178,581,7)],47,7,0x46574b)
        ramo([(202,577,174),(219+k*56,582,128),(210+k*85,602,91),
              (214+k*112,598,4)],21,12,0x68584a)
    for i in range(6):
        a=pi*i/5.
        pedra(220+114*cos(a),584-27*sin(a),u(22,37),u(27,55))
    # O fundo cai em sombra fria. Borda de casca viva ao redor da abertura.
    ant=[]
    for k in range(6):
        t=k/5
        cur=[]
        for i in range(25):
            a=pi*i/24
            r=1-.93*t
            x=222+94*r*cos(a)
            h=54+95*r*sin(a)
            d=612-14*t+1.7*cos(8*a)
            cur.append((x,d,h))
        if ant:
            for i in range(24):
                cor=tint([0,0x584934,0x254349,0x142331,0x101528,0x0a1124][k],u(.86,1.1))
                quad(ant[i],ant[i+1],cur[i+1],cur[i],cor)
        ant=cur
    for i in range(13):
        a=pi*i/12
        x=222+94*cos(a)
        y0=610+cos(a)*1.5
        z=56+94*sin(a)
        r=u(13,21)
        ball(x,y0,z,r,.51*r,r*.83,pick((0x364644,0x575247,0x305044)),9,5)
        if i%2:folhagem(x,y0,1,False,z+8)
    # Sinos tubulares: sete tubos e uma lingueta central com peso de bronze.
    beam((169,629,127),(272,629,127),3.05,0x78462e,10)
    for i,k in enumerate((37,58,45,65,43,53,35)):
        x=181+i*13
        h=122-k
        beam((x,629,129),(x,629,116),.8,mel,5)
        cylinder(x,629,h,2.41,k-6,0xc6e7e6,10)
        for z in (h,h+k-8):
            cylinder(x,629,z,3.16,2.4,0xb98247,10)
        beam((x-1.3,630,h+4),(x-1.3,630,h+k-10),.45,gelo,5)
        ponto((x,629,h-1),1.9,ouro)
    shadow(212,592,.21,105,31,.65)
    for i in (0,2,5,7):
        folhagem(149+i*21,584,.85,i==5,78)
    copa(184,572,207,87)
    copa(130,584,181,37,True)
    ramo([(193,588,169),(238,572,202),(269,558,234),(324,546,243)],21,4,0x5e5044)
    copa(304,563,231,39)


def velho():
    # Segundo tronco curvo na vertente oposta; sua silhueta se alinha
    # com o carvalho do primeiro plano sem encobrir o caminho transversal.
    toco(184,148,79,281,-37)
    ramo([(188,148,124),(229,163,135),(274,169,181),(291,168,272)],26,8,0x435445)
    ramo([(142,131,102),(99,145,83),(77,150,92),(49,162,176)],19,7,0x475449)
    ramo([(174,161,76),(146,179,44),(162,197,14),(136,224,4)],21,5,0x5b5143)
    for x,y,z in [(163,183,84),(209,194,143),(142,186,128),(168,191,109),(172,174,61)]:
        for i in range(5):
            a=u(0,tau)
            b=z+u(-6,6)
            p=x+12*cos(a);q=y+6*sin(a)
            beam((p,q,b),(p+2,q,b+7),1.04,0xc5b590,6)
            cylinder(p+2,q,b+6,u(3.2,6),2.32,acafrao,9,.87)
    copa(157,185,176,58)
    copa(241,194,196,61,True)


def bosque():
    def luz(x,y):
        k=abs(y-332-.047*x-21*sin(x*.011))
        eixo=abs(x-523+61*sin(y*.016))
        return clareira(x,y,max(saturar((218-k)/131)*.72,saturar((145-eixo)/93)*.67)+.08)
    solo(768,640,luz)
    velho()
    crista([(11,120,67,93),(82,101,74,152),(43,184,52,41),
            (319,76,87,177),(334,152,52,76),(389,58,37,94),
            (715,64,107,144),(673,112,52,93),(728,203,63,64),
            (69,621,93,114),(479,589,65,67),(563,617,67,98),(698,637,124,125)])
    toco(37,71,54,163,-32)
    toco(688,67,67,169,54)
    cano_antigo((320,-14,38),(415,63,31),17.4,4)
    cano_antigo((706,28,76),(624,80,23),27,5)
    cano_antigo((720,55,6),(703,211,7),20,6)
    cano_antigo((4,59,35),(90,176,27),19,4)
    cano_antigo((492,657,7),(444,545,15),32,5)
    borda([(-8,212),(105,217),(189,187),(294,215),(358,198),(402,97),(395,45)])
    borda([(655,34),(617,122),(609,172),(716,248),(780,267)],1.18)
    borda([(43,576),(143,592),(266,611),(447,563),(598,536),(777,560)])
    for x,y,z,r in [(53,101,85,78),(291,80,101,47),(726,161,141,73),
                    (492,695,106,79),(627,649,92,101),(723,632,81,72)]:
        copa(x,y,z,r,True)
    for x,y in [(299,222),(411,88),(636,178),(462,505)]:
        luzinha(x,y,1.06)
    sinos()
    outono(768,640,luz,[(727,227,174),(277,189,217),(163,208,207),(29,171,186),
                        (641,151,199),(374,178,223)])
    salvar("nevoa2",768,640)


if __name__=="__main__":
    bosque()
