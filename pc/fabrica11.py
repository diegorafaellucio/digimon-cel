"""Esgotos da Cidade Fatorial. Gerar com python -B pc/fabrica11.py.

FACT11A (163) e FACT11B (220) usam o mesmo TFS de 896×512, mas grades
diferentes em cada andar. A iluminação de balizamento indica o patamar
ativo. O primeiro fica em z=0 e o segundo em z=-42, unidos pela escada.
"""
from math import sin,cos,tau,pi,hypot
from random import Random
from loja2 import scene, salvar, mix, porca, ferro, aco, estanho, ouro, bronze, mel, aceso
from scene import quad, tri, ball, box, beam, cylinder, ring, tint, shadow

W,H=896,512
rng=Random(163220)
u,pick=rng.uniform,rng.choice
tinta,metal,verdeluz,noite=0x38626b,0x445268,0x73ffed,0x101923
ferrugem=0x99512e
L=-42


def p(x,y,z):return x,y+.8*z,z


def interp(a,b,t):return tuple(x+(y-x)*t for x,y in zip(a,b))


def duto(coords,r,c,aros=True):
    pts=[p(*v) for v in coords]
    for a,b in zip(pts,pts[1:]):beam(a,b,r,c,16)
    for a in pts[1:-1]:ball(*a,r,.6*r,r,c,16,8)
    if not aros:return
    for i,j in [(0,1),(-1,-2)]:
        a,b=pts[i],pts[j]
        d=max(1,hypot(*(x-y for x,y in zip(a,b))))
        for de,ate,t,co in [(0,.61,1.12,noite),(.07,.49,1.21,metal),(.36,.47,1.22,estanho)]:
            beam(interp(a,b,de*r/d),interp(a,b,ate*r/d),t*r,co,14)


def lampada(x,y,z,r,c):
    # Caixa de proteção com grade antiga de latão.
    a,b,h=p(x,y,z)
    ball(a,b,h,r,r*.59,r*1.16,c,16,9)
    ball(a-.23*r,b+r*.41,h+.1*r,r*.49,r*.29,r*.74,0xfffbd3,12,8)
    for d in [-1,1]:
        cylinder(a,b,h+d*1.1*r,.73*r,.17*r,ferro)
    for i in range(6):
        q=tau*i/6
        beam((a+.77*r*cos(q),b+.54*r*sin(q),h-r),(a+.77*r*cos(q),b+.54*r*sin(q),h+1.19*r),.066*r,bronze,5)
    ring(a,b,h,r,.076*r,ferro)


def grade(a,b,c,d,n,m,cor):
    for i in range(n+1):
        f=i/n
        beam(interp(a,b,f),interp(d,c,f),1.85 if i in (0,n) else .71,cor,4)
    for i in range(m+1):
        f=i/m
        beam(interp(a,d,f),interp(b,c,f),1.83 if i in (0,m) else .66,tint(cor,1.26),4)


def tacha(a,b,r,c):
    # Perímetro de risco diagonal.
    dx,dy=b[0]-a[0],b[1]-a[1]
    s=hypot(dx,dy)
    n=max(1,round(s/14))
    def v(i,l):
        x,y,z=interp(a,b,i/n)
        return x+dy*r*l/s,y-dx*r*l/s,z
    for i in range(n):
        quad(v(i,0),v(i+1,0),v(i+1+.43,1),v(i+.43,1),c if i%2 else noite)


def piso(inferior):
    # Concreto gasto, vazamento e reflexos fragmentados do teto.
    ant=[]
    for y in range(59,547,6):
        atual=[p(x+u(-3,3),y+u(-2,2),L-.36+u(-.2,.22)) for x in range(-18,925,8)]
        for a,b,c,d in zip(ant,ant[1:],atual[1:],atual):
            x=a[0]
            t=.5+.17*sin(.039*x+.084*y)+.15*sin(.082*x-.101*y)+.12*cos(.147*x+.12*y)
            base=mix(0x374558,0x677579,t)
            k=max(0,1-hypot(x-612,(y-339)*1.76)/249)
            cor=mix(base,0xe1d0a8,k*.7 if inferior else k*.34)
            cor=mix(cor,0x262f42,min(1,max(0.,(abs(x-624)-158)/146)))
            tri(a,b,c,tint(cor,u(.954,1.047)))
            tri(a,c,d,tint(cor,u(.947,1.055)))
        ant=atual
    for _ in range(3760):
        x=u(265,898)
        y=u(102,502)
        s=u(.21,3.52)
        co=pick([0x414b58,0x515c63,0x6e7a7b,0x34414e,0x878675])
        tri(p(x-s,y,L+.02),p(x+s*1.3,y+s*.3,L+.02),p(x,y+s*.76,L+.04),co)
    for x,y,rx,ry in [(488,368,64,17),(760,342,58,14),(545,149,39,9),(676,222,61,12),
                      (400,305,45,7),(593,393,41,8),(747,438,55,21),(845,379,34,11)]:
        pts=[]
        for i in range(38):
            a=tau*i/38
            k=u(.78,1.17)
            pts.append(p(x+rx*cos(a)*k,y+ry*sin(a)*k,L+.15))
        for j in range(len(pts)):tri(pts[j-1],pts[j],p(x,y,L+.15),0x365667)
        for i in range(31):
            d=u(-.85,.85)
            r=u(.03,.35)*(1-d*d)**.5*rx
            px=x+u(-.42,.42)*rx
            py=y+d*ry
            tri(p(px-r,py,L+.24),p(px+r,py+.39,L+.24),p(px,py+u(.2,1.45),L+.24),
                pick([0x527579,0x2b3d4c,0x648693,0x9da99c]))
    # Junta em S com água escura no piso inferior.
    ult=[]
    for x in range(232,802,5):
        y=305+.27*(x-244)+5*sin(x*.042)+3*cos(x*.1)
        r=u(5,10)
        linha=[p(x,y+t*r,L+.32) for t in (-1.46,-1,-.77,.81,1.27)]
        if ult:
            for j,co in enumerate((0x455459,0x7a7865,0x224556,0x496665)):
                quad(ult[j],linha[j],linha[j+1],ult[j+1],co)
        ult=linha


def patamar(inferior):
    # O bordo da passarela acompanha a inclinação dos dois segmentos 51.
    sinal=verdeluz if not inferior else ouro
    a,b,c,d=(-19,128,0),(109,78,0),(438,148,0),(330,233,0)
    for j in range(5):
        for i in range(14):
            def pt(l,k,z):
                x,y,_=interp(interp(a,d,l/14),interp(b,c,l/14),k/5)
                return x,y,z
            e=.014
            tom=tint(0x568084 if not inferior else 0x45666e,u(.87,1.13))
            quad(pt(i,j,0),pt(i+1,j,0),pt(i+1,j+1,0),pt(i,j+1,0),ferro)
            quad(pt(i+e,j+e,.23),pt(i+1-e,j+e,.23),pt(i+1-e,j+1-e,.23),pt(i+e,j+1-e,.23),tom)
            for t in (.09,.91):
                cylinder(*pt(i+t,j+.14,.24),.75,.31,metal,6)
    e=(317,288,-42)
    quad(a,d,e,(-25,179,-42),ferro)
    quad(d,c,(438,220,-42),e,0x334252)
    beam(a,d,2,metal)
    tacha((1,131,.42),(330,228,.42),7,mel)
    tacha((22,128,.39),(115,85,.39),4,sinal)
    # Grelha e contrapeso da porta de manutenção.
    grade((218,162,.68),(309,182,.68),(357,145,.68),(273,129,.68),19,11,0x633c29)
    box(350,131,67,62,8,139,noite)
    box(350,136,112,64,5,5,metal)
    for x in range(328,379,9):
        box(x,138,101,5,2,2,ouro if x<350 else ferro)
    for x in [319,380]:
        box(x,131,66,5,7,148,ferro)
        box(x,134,102,2,3,57,aco)
    for x in range(322,376,5):box(x,136,48,2,1.6,69,0x253042)
    box(349,137.5,28,60,1.1,4.2,metal)
    box(349,137.5,62,60,1.1,4.2,metal)
    # Escada metálica com quatro espelhos, degraus e perfis de alumínio.
    for i in range(5):
        def deg(t,j,z):return p(341+t*81+j*13,222-t*54+j*13,z)
        z=-8.4*i
        quad(deg(0,i,z),deg(1,i,z),deg(1,i+.51,z-8.4),deg(0,i+.51,z-8.4),0x2b3545)
        quad(deg(0,i+.51,z-8.4),deg(1,i+.51,z-8.4),deg(1,i+1,z-8.4),deg(0,i+1,z-8.4),
             tint(0x627579,1-.04*i))
        beam(deg(0,i,z),deg(1,i,z),1.11,estanho,5)
        for t in (.07,.84):
            beam(deg(t,i,z+.21),deg(t+.069,i,z+.21),1.34,sinal,5)
    for j in range(4):
        x=351+j*14.8
        y=201-j*10.32
        tri((x-5,y+.1,.86),(x+2,y+7.1,.86),(x+5,y-3,.86),sinal)
    # Segundo passeio e canal escuro entre as plataformas, à esquerda.
    quad(p(-10,197,4),p(254,280,4),p(147,384,4),p(-10,338,4),metal)
    quad(p(-10,328,4),p(147,384,4),p(147,469,-20),p(-10,438,-20),0x26314a)
    tacha(p(-7,201,4.3),p(256,282,4.3),6,mel)
    for i in range(12):
        x=i*25
        v=p(x,201+x*.31,4)
        w=p(x-117,332+x*.31,4)
        beam(v,w,.74,ferro,5)
        beam(p(x,189+x*.31,L+.61),p(x+12,192+x*.31,L+.61),1.43,0x2a6667)
    for x in range(9,219,37):
        shadow(x,163+.31*x+.8*L,L+.1,29,26,.76)
        box(x,146+x*.31,-16,3.2,4,33,0x293c48)
        for z in [-22,-10]:porca(x,149+x*.31,z)
    for j in range(58):
        x=u(-10,98)
        y=u(355,483)
        beam(p(x,y,-12),p(x+u(10,40),y-u(12,41),-12),u(2,4),pick([ferro,metal,noite]),5)


def ventoinha(x,y,r):
    def pos(a,k,z):return p(x+r*k*cos(a),y+r*k*sin(a),z)
    for i in range(24):
        a=tau*i/24
        b=tau*(i+1)/24
        tri(p(x,y,112),pos(a,1,112),pos(b,1,112),noite)
        quad(pos(a,1,115),pos(b,1,115),pos(b,.87,116),pos(a,.87,116),aco)
    for i in range(8):
        a=i*pi/4
        quad(pos(a,.15,113),pos(a+.17,.88,113),pos(a+.53,.88,113),pos(a+.54,.15,113),metal)
        beam(pos(a,.08,117),pos(a,1,117),1.25,estanho)
    ball(*p(x,y,120),5,3,6,bronze)


def parede(inferior):
    # Parede norte, dutos dobrados e boca do túnel de saída.
    quad(p(-10,-43,-164),p(933,-43,-164),p(933,286,-164),p(-10,286,-164),noite)
    for a,b,c in [((-22,139),(97,81),0x7999a0),((97,81),(435,144),0x344855),
                  ((465,168),(583,76),0x284254),((583,76),(928,126),0x293944)]: 
        for i in range(16):
            x,y=interp(a,b,i/16)
            u1,v=interp(a,b,(i+1)/16)
            for j in range(5):
                z0=-42 if j==0 else 56*j-42
                z1=56*(j+1)-42
                tom=tint(c,u(.85,1.12))
                quad((x,y,z0),(u1,v,z0),(u1,v,z1),(x,y,z1),tom)
                if j>0:beam((x,y,z0),(u1,v,z0),.85,ferro,5)
    for x in (90,129,390,431):
        y0=82 if x<200 else 144
        box(x,y0,97,7,11,210,ferro)
        box(x-2,y0+5.8,97,1.44,1.48,209,aco)
    box(108,80,85,39,5,172,noite)
    for i in range(8):
        beam((96,85,7+i*14),(122,85,7+i*14),1.54,aco)
        beam((393,146,i*26),(428,146,i*26+26),3.59,ferro)
        beam((393,146,i*26+26),(428,146,i*26),3.59,ferro)
    for x in [96,122]:
        cylinder(x,86,0,2.14,163,estanho)
        cylinder(x,86,0,2.44,6,ouro)
    for x in [41,61]:
        duto([(x,107,0),(x,76,34),(x+6,67,44),(x+12,73,37),(x+12,103,0)],3.51,metal)
    ventoinha(27,19,26)
    for j in range(4):
        beam(p(731+j*22,190+j*1.7,27),p(731+j*22,180+j*1.7,39),1.21,estanho)
    beam(p(731,180,39),p(797,185,39),1.38,estanho)
    for i in range(8):
        box(449,159,11+i*23,28,21,21,0x233345)
        beam((439,171,i*23),(459,171,(i+1)*23),2.81,aco,5)
    lampada(159,34,98,11,aceso)
    lampada(682,69,122,10,verdeluz if inferior else aceso)
    for i in range(3):
        x=188+i*29
        duto([(x,-13,154),(x+5,17,130),(x+13,39,113),(x+29,45,109),(x+56,34,105)],11.2,aco)
    for x in [483,552]:
        duto([(x,-35,268),(x-4,32,199),(x,67,154),(x-7,84,140)],17,bronze if x>500 else aco)
    # Tubo de descarga na diagonal. Passa atrás da posição de Nanimon.
    duto([(469,175,-13),(492,158,-7),(531,118,-4),(576,79,-3),
          (632,54,4),(665,54,4),(705,70,12)],16,0x475a65)
    for i in range(3):
        duto([(554,13+14*i,114),(661,21+14*i,109),(817,42+14*i,103)],4,ferro)
    # Reservatório e suporte de chapa sobre a bancada do fundo.
    box(872,171,101,88,96,245,0x2d4254)
    for x in range(832,927,10):box(x,220,81,7,3,193,ferro)
    for z in [7,26,81,159]:
        box(872,224,z,89,8,4,aco)
        for x in range(840,921,17):porca(x,229,z,1.7)
    for x in (844,884):
        duto([(x,311,-7),(x,198,94),(x+4,174,125),(x+29,166,136)],5,ferro)
    a,b,c,d=p(707,204,24),p(815,210,24),p(824,181,24),p(742,174,24)
    grade(a,b,c,d,24,8,0x865432)
    for x,y in [(710,204),(809,213)]:
        beam(p(x,y,24),p(x-6,y+67,L),4.24,metal,6)
    beam(p(710,265,L),p(814,221,21),2.61,ferro)
    beam(p(710,204,20),p(795,263,L),2.61,ferro)
    lampada(725,225,13,8,verdeluz)


def roda(x,y,z,r,c):
    # Engrenagens recortadas, com cubo, raios e dentes individuais.
    def v(a,k,h):return p(x+r*k*cos(a),y+r*k*sin(a),z+h)
    for j in range(20):
        a,b=tau*j/20,tau*(j+1)/20
        quad(v(a,.67,0),v(b,.67,0),v(b,.91,2),v(a,.91,2),c)
        quad(v(a,.91,2),v(b,.91,2),v(b,.91,-6),v(a,.91,-6),tint(c,.73))
        quad(v(a,.88,2),v(a+.17,.88,2),v(a+.14,1.07,1),v(a-.01,1.07,1),tint(c,1.18))
        if j%4==0:
            beam(v(a,.12,.5),v(a,.75,.5),r*.069,c,5)
            ball(*v(a,.78,2.3),1.6,1.5,1.6,estanho)
    beam(p(x,y,z),p(x,y-1,z+5),r*.29,metal,13)
    beam(p(x,y-1,z+5),p(x,y-1,z+7),r*.19,bronze,8)


def lixo():
    for i in range(110):
        t=i/110
        x=240-64*t+u(-64,49)
        y=243+289*t+u(-27,27)
        c=pick([0x81442a,0x58423c,0x464453,0x223444,0x865639])
        if i%3==0:
            v=p(x,y,53)
            w=p(x+u(-40,44),y+u(12,44),66)
            beam(v,w,u(3,13),c,6)
        else:
            box(*p(x,y,47),u(11,51),u(11,39),u(8,24),c,u(-1.2,.9))
    for i,(x,y,r) in enumerate([(247,245,31),(278,270,21),(207,357,29),(265,368,32),
                                (238,418,34),(310,427,21),(343,462,28),(165,471,22),(301,509,25)]):
        roda(x,y,88,r,pick([ferrugem,aco,0x705544]))
    for i,(x,y) in enumerate([(146,282),(179,288),(193,269),(161,253)]):
        z=94 if i==3 else 60
        a,b,h=p(x,y,z)
        cylinder(a,b,h,15,36,tinta if i!=2 else bronze,17)
        for k in (1,11,27,35):
            ring(a,b,h+k,15,1.04,ferro,14)
            ring(a,b,h+k+.86,15,.53,estanho,14)
        cylinder(a,b,h+36,13,1,ferro,15)
        cylinder(a+5,b+3,h+37,3,.7,metal,9)
    for x,y in [(142,279),(184,292),(199,265)]:
        shadow(x,y,4.51,23,10,.54)
    for j in range(3):
        beam(p(219+10*j,289+j*4,101),p(303+j*5,301-j*9,109),1.83,aco)
    duto([(256,312,112),(274,354,121),(318,405,126),(389,485,124)],13,bronze)
    for i in range(7):
        x=279+12*i
        y=354+15*i
        beam(p(x-9,y-4,135),p(x+2,y+4,135),16,ferro,8)
    # Tubos em primeiro plano e válvula de segurança em cima do coletor.
    duto([(419,567,76),(475,527,81),(524,509,91),(575,509,103),
          (622,523,116),(714,569,119)],39,0x6e5849)
    duto([(338,523,110),(402,468,109),(434,464,119)],14,aco)
    a,b,h=p(606,522,143)
    cylinder(a,b,h,10,45,bronze)
    ring(a,b,h+44,31,4.24,0xba4827,24)
    for j in range(4):
        q=tau*j/4
        e=(a+31*cos(q),b+18.6*sin(q),h+44)
        beam((a,b,h+44),e,3.73,ferro)
        ball(*e,6.6,3.96,6.6,metal)
    cylinder(a,b,h+44,8,5,ouro)


def gerar(inferior):
    rng.seed(163220)
    scene._faces.clear()
    scene._shadows.clear()
    piso(inferior)
    parede(inferior)
    patamar(inferior)
    lixo()
    salvar("fabrica11b" if inferior else "fabrica11",W,H)


if __name__=="__main__":
    gerar(False)
    gerar(True)

