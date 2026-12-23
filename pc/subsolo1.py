"""CHKA01, cripta da mansão. Gerar com python -B pc/subsolo1.py.
Os sarcófagos ocupam as duas margens do corredor central. A figura de
pedra faz parte da decoração, Myotismon é um ator independente.
"""
from mansao11a import (inicio,salvar,p,entre,quad,tri,ball,beam,cylinder,shadow,
                        u,cos,sin,tau,pi,hypot,medalhao,mel,sombra,
                        ouro,marfim,aceso,mix,tint)
from fabrica11 import duto
from scene import ring

basalto=0x3a3848
cinza=0x938f80
cal=0xd7c9a8
tumba=0x202234
bronzevelho=0x987149
borda=0xc59153
esmalte=0x30514e
jade=0x41e6ac
vitral=0x65d5ee
pedregulho=0x777673
violeta=0x594475
musgo=0x68944b


def brilho(x,y,z,r,c=marfim):
    for j in range(8):
        def v(k):
            a=k*pi/4
            return p(x+r*cos(a)*(1 if k%2==0 else .15),y+r*sin(a)*(1.5 if k%2==0 else .15),z)
        tri(v(j),v(j+1),p(x,y,z+1.5),c)


def piso():
    # Pedra assentada em perspectiva. Uma trilha mais luminosa desce
    # até a soleira, em toda a largura da célula de saída.
    def q(a,b,z):
        x=-84+72*a+11*b
        y=206+16*b+2.9*a+.56*b*b
        return p(x,y,z)
    quad(*[p(x,y,-42) for x,y in [(-7,-7),(647,-7),(647,520),(-7,520)]],0x121524)
    for i in range(-5,11):
        for j in range(15):
            a=i+.5*(j%2)
            x,y,_=q(a+.5,j+.5,0)
            k=max(0,1-hypot((x-293)/325,(y-358)/212))
            co=mix(0x4e5161,0xc9b994,k*.96+.11*sin(.023*x+.013*y))
            co=tint(co,u(.87,1.11))
            def pt(l,b,z=0):return q(a+l,j+b,z)
            quad(pt(0,0),pt(1,0),pt(1,1),pt(0,1),co)
            quad(pt(0,0,.05),pt(1,0,.05),pt(1,.042,.05),pt(0,.042,.05),tint(co,.58))
            quad(pt(0,0,.07),pt(.012,0,.07),pt(.012,1,.07),pt(0,1,.07),tint(co,.57))
            quad(pt(.01,.042,.09),pt(.95,.042,.09),pt(.95,.072,.09),pt(.01,.072,.09),tint(co,1.37))
            for k in range(54):
                l,b=u(.024,.91),u(.072,.95)
                tri(pt(l,b,.15),pt(l+.057,b+.019,.15),pt(l+.034,b+.096,.15),tint(co,u(.73,1.26)))
    for j in range(9):
        a,b=j/9,(j+1)/9
        def v(k,d,z):return p(129+167*k-4*d,397+39*k+d*31,z)
        quad(v(a,0,.37),v(b,0,.37),v(b,1,.37),v(a,1,.37),tint(esmalte,u(.78,1.11)))
        beam(v(a,0,.44),v(a,1,.44),.51,bronzevelho)
    for a,b,d,e in [((-9,366),(127,413),(127,516),(-9,516)),((127,435),(277,474),(277,520),(127,520)),((277,454),(590,516),(590,547),(277,547))]:
        quad((*a,.52),(*b,.52),(*d,.52),(*e,.52),0x161723)
        beam((*a,.62),(*b,.62),.92,bronzevelho)


def selo():
    # Rosácea de pedra e filigrana de latão ao redor do lugar de Myotismon.
    def v(a,r,z):return p(301+r*cos(a)-.17*r*sin(a),307+.48*r*sin(a)+.04*r*cos(a),z)
    for j in range(112):
        a,b=tau*j/112,tau*(j+1)/112
        for k,(r,t,c) in enumerate([(149,146,basalto),(146,145,cal),(145,116,cinza),
                   (116,113,basalto),(113,111,cal),(111,84,0x778a80),(84,81,basalto),
                   (81,69,esmalte),(69,67,ouro),(67,61,tumba),(61,58,cal),(58,0,bronzevelho)]):
            quad(v(a,r,.63),v(b,r,.63),v(b,t,.63),v(a,t,.63),tint(c,u(.92,1.12)))
        if j%4==0:
            for l,m in ((116,146),(83,112)):beam(v(a,l,1.01),v(a,m,1.01),.71,basalto,5)
            for t in (126,136):
                beam(v(a+.045,t-3,1.18),v(a+.112,t+3,1.18),.83,cal,4)
                beam(v(a+.112,t+3,1.18),v(a+.157,t-3,1.18),.83,basalto,4)
        if j%7==0:
            quad(v(a,72,1),v(a+.13,77,1),v(a+.21,72,1),v(a+.13,70,1),jade)
    for k in range(6):
        a=k*tau/6
        for d in (-1,1):
            for j in range(20):
                def q(t):return v(a+d*.54*sin(t*pi/20),t*2.6,1.36)
                beam(q(j),q(j+1),1.06,mel,6)
        for j in range(16):
            def w(t):return v(a+.19*sin(t*pi/8),37+9*cos(t*pi/8),1.57)
            beam(w(j),w(j+1),.84,aceso,6)
    brilho(301,307,1.77,8.8,jade)


def janela(x,y,w,h):
    for n,(f,c) in enumerate([(1,tumba),(.91,bronzevelho),(.84,sombra),(.72,0x284c61),(.53,vitral)]):
        def t(i,j,k):return p(x+i*w*f,y-h*j*(.86+.14*f),h*j+6+n*2+k)
        quad(t(-1,0,0),t(1,0,0),t(1,.82,0),t(-1,.82,0),c)
        for j in range(24):
            def pt(i):
                a=i/12-1
                return t(a,.82+.18*(1-abs(a)**1.4)**.69,0)
            tri(t(0,.82,0),pt(j),pt(j+1),c)
    for i in (-1,0,1):
        def q(a,b):return p(x+w*a,y-h*b,h*b+19)
        beam(q(.38*i,0),q(.38*i,.84),1.33,basalto,8)
        for j in range(8):
            for d in (-1,1):
                beam(q(.38*i,j*.104),q(.38*i+d*.18,j*.104+.054),.71,esmalte,5)
                beam(q(.38*i+d*.18,j*.104+.054),q(.38*i,(j+1)*.104),.71,esmalte,5)
    for d in (-1,1):
        beam(p(x+d*w,y,6),p(x+d*w,y-h*.81,h),3,basalto,9)
    brilho(x,y-h*.71,h,6,aceso)


def fundo():
    for j in range(21):
        for i in range(-2,17):
            x=43*i-17*(j%2); y=229-j*14
            c=mix(0x202033,0x456276,.6+.3*sin(.025*x+cos(.035*y)))
            co=tint(c,u(.79,1.09))
            def v(a,b):return p(x+43*a,y-14*b,1+j*14+14*b)
            quad(v(0,0),v(1,0),v(1,1),v(0,1),co)
            beam(v(0,0),v(1,0),.52,basalto,5)
            for k in range(14):
                a,b=u(.032,.82),u(.1,.94)
                tri(v(a,b),v(a+.13,b),v(a+.06,b+.07),tint(co,u(.83,1.24)))
    janela(283,218,20,141)
    janela(474,224,23,157)
    janela(372,218,51,166)
    for i,x in enumerate((26,129,226,329,435,522,610)):
        y=216 if i<4 else 226
        r=10 if 1<i<5 else 17
        cylinder(x,y,0,r,301,0x3c424c,11,r*.73)
        for j in range(5):
            z=44*j
            cylinder(x,y,z,r*1.09,5,0x535b68,16)
            ring(x,y,z+4,r*1.05,1.64,bronzevelho)
        for k in (-1,1):beam((x+k*r*.6,y+r*.39,3),(x+k*r*.52,y+r*.39,286),1,0x778181,6)
    for i in range(8):
        x=25+i*77-(24 if i==4 else 0)
        for j in range(9):
            w=sin(j*pi/14)
            a=(x+8*w,183-j*23,62+25*j)
            b=(x+8*sin((j+1)*pi/14),160-j*23,87+25*j)
            beam(p(*a),p(*b),6,0x242239,12)
            beam(p(*a),p(*entre(a,b,.23)),9,0x5e5f69,11)
    for x in (189,563):
        s=-1 if x<400 else 1
        duto([(x,196,23),(x+5*s,131,97),(x+27*s,102,153),(x+75*s,57,194)],7.46,bronzevelho)
        for k in range(11):
            a=x+s*(46-23*sin(k*.41))
            y=168-k*18
            ball(*p(a,y,79+16*k),13,8,15,basalto,13,8)
            ring(*p(a,y,88+16*k),12,1.61,bronzevelho,14)
        for z,r,c in [(0,17,tumba),(7,16,bronzevelho),(10,10,esmalte),(36,17,ouro),(49,19,bronzevelho)]:
            cylinder(x,269,z+72,r,11,c,16)
        ball(*p(x,151,173),13,8,21,0xc5f690,17,9)
        ball(*p(x-2,149,186),7.3,4,18,0xffffcb,14,8)
        for j in range(7):
            a=tau*j/7
            beam(p(x+13*cos(a),174+7*sin(a),142),p(x+16*cos(a),136+9*sin(a),184),1.41,bronzevelho,6)
        ring(*p(x,131,185),16,2.3,bronzevelho,18)
        ring(*p(x,173,144),16,2.7,ouro,18)
        brilho(x,149,214,8,aceso)
    for x,y,r in ((28,348,25),(623,450,39)):
        cylinder(x,y,-4,r,553,0x252839,17,r*.68)
        for j in [0,1,8,10]:
            z=j*18
            cylinder(x,y,z,r*1.26,11,basalto,18,r*1.11)
            ring(x,y,z+9,r*1.14,2.4,bronzevelho,21)
        for j in range(5):
            dx=r*(j-2)*.35
            beam((x+dx,y+.54*r,31),(x+.8*dx,y+.54*r,306),2.26,0x354551,7)


def tumulo(x,y,w,d,h,dir):
    # Atenção à inclinação das tampas e à diferença de escala entre
    # os dois lados da cripta, segundo a câmera original.
    def pt(t,k,z):
        a=t*w
        b=k*d*(1-.13*t)
        return (x+dir*a,y+b+dir*a*.083,z*h)
    contorno=[(0,-.54),(.19,-1),(.87,-.86),(1,-.56),(1,.56),(.87,.86),(.19,1),(0,.54)]
    def faixa(r,z):
        return [pt(.5+r*(t-.5),r*k,z) for t,k in contorno]
    for j,(a,b,r,s,c) in enumerate([(0,.21,.95,1,tumba),(.21,.31,1,1,bronzevelho),(.31,.68,1,1,basalto),
                       (.68,.78,1,1.02,esmalte),(.78,.83,1.02,1.03,borda),(.83,.94,1.03,1.03,tumba),
                       (.94,1.18,1.03,.81,0x56534e)]):
        q,t=faixa(r,a),faixa(s,b)
        for i in range(8):
            quad(q[i-1],q[i],t[i],t[i-1],tint(c,1+.07*(i%3)))
        if j==5:
            for i in range(0,8,2):beam(q[i-1],q[i],.87,jade,6)
    for j,(k,c) in enumerate([(.82,tumba),(.77,bronzevelho),(.72,esmalte)]):
        q=faixa(k,1.18+.008*j)
        for i in range(8):tri(q[i-1],q[i],pt(.5,0,1.18+.008*j),c)
    for i in range(2):
        a=.23+.54*i
        for lado in (-1,1):
            beam(pt(a,0,1.21),pt(a,lado*.83,1.21),1.69,borda,7)
            beam(pt(a,.83*lado,1.21),pt(a,.94*lado,.79),1.54,bronzevelho,6)
            ball(*pt(a,.81*lado,1.24),1.9,1.3,1.9,mel)
    for i in range(2):
        beam(pt(.37,-.43+i*.86,1.236),pt(.63,.43-i*.86,1.236),.83,0x85d188,6)
        beam(pt(.31,-.49+i*.98,1.228),pt(.69,-.49+i*.98,1.221),.61,mel,6)
    ball(*pt(.5,0,1.243),4,3,2.31,jade)
    shadow(*pt(.5,0,.01),w*.58,28,.66)


def gargula():
    # Escultura fixa no pedestal da parede, cinzelada em pedra azulada.
    x=368
    def v(a,b,d=0):
        return p(x+a,b,42+(221-b)*.89+d)
    for h,r,c in [(0,42,basalto),(9,38,bronzevelho),(12,33,cinza)]:
        cylinder(x,216,h,r,10,c,15,r-2)
    ball(*v(0,206,9),23,12,17,basalto,18,11)
    for d in (-1,1):
        # Asas em gomos com esporões articulados.
        pts=[(27,121),(43,107),(78,115),(103,151),(111,175)]
        for j in range(4):
            a,b=pts[j],pts[j+1]
            beam(v(a[0]*d,a[1]),v(b[0]*d,b[1]),3.38,0x879886,9,2.61)
        for j,(a,b) in enumerate([(110,175),(84,166),(72,183),(54,168),(32,174)]):
            m,n=[(43,107),(53,109),(66,113),(56,108),(43,107)][j]
            if j:
                tri(v(d*m,n),v(d*a,b),v(d*ax,bx),tint(0x38586b,.87+j*.085))
                tri(v(d*m,n),v(d*ax,bx),v(d*ma,mb),0x416473)
            beam(v(d*m,n,2),v(d*a,b,2),1.48,0x91a49a,7)
            ax,bx,ma,mb=a,b,m,n
        # Jarretes dobrados e mãos espalmadas.
        beam(v(d*14,178,9),v(d*26,196,15),12,pedregulho,13,14)
        beam(v(d*26,196,14),v(d*17,212,11),10,cinza,10,7)
        ball(*v(d*22,212,22),14,7,7,pedregulho,13,8)
        for k in range(3):
            beam(v(d*(14+7*k),213,29),v(d*(15+8*k),218,35),3,cal,9,.15)
    ball(*v(0,171,23),31,18,31,pedregulho,21,14)
    ball(*v(0,188,37),20,9,15,cinza,15,9)
    for d in (-1,1):
        ball(*v(d*17,159,39),20,13,16,cinza,16,9)
        ball(*v(d*35,153,28),16,11,16,0x847b63,16,9)
        beam(v(d*34,156,22),v(d*45,178,24),13,pedregulho,11,10)
        ball(*v(d*47,180,37),11,7,13,cinza,14,8)
        beam(v(d*46,181,29),v(d*56,193,32),10,pedregulho,13,7)
        ball(*v(d*57,194,35),9,6,10,0x867e64,15,9)
        for j in range(3):
            beam(v(d*(51+5*j),196,38),v(d*(52+6*j),206-j,42),2.83,cal,8,.23)
        for j in range(3):
            a=30+j*6
            beam(v(d*a,143+j*4,30),v(d*(a+15),123+j*5,39),5.1,cinza,9,.25)
    # Máscara, dentes, cornos e coleira incrustada.
    ball(*v(0,140,55),19,14,19,cinza,23,15)
    ball(*v(0,151,67),17,11,11,pedregulho,18,12)
    ball(*v(0,155,77),14,6,6,tumba,16,9)
    for d in (-1,1):
        ball(*v(d*8,137,68),6,3.72,5,tumba,14,8)
        ball(*v(d*8,138,76),3.56,2.61,2.52,jade,13,8)
        beam(v(d*3,136,76),v(d*17,131,68),3,cal,9,2.1)
        ball(*v(d*5,147,79),3,1.81,1.9,sombra)
        for j in range(3):
            beam(v(d*(2+4*j),152,84),v(d*(2+4*j),157+2*j,84),2.22,cal,8,.24)
        beam(v(d*12,131,63),v(d*26,116,58),6.4,cinza,10,3.77)
        beam(v(d*26,116,58),v(d*28,107,59),3.92,cal,9,.27)
        for j in range(6):ball(*v(d*j*4,171-j*1.7,52),3.1,2,3.1,bronzevelho,10,6)
    medalhao(x,173,128,8,ouro)


def cripta():
    inicio(66)
    piso()
    selo()
    fundo()
    for x,y,w,d,h in [(230,242,76,12,21),(202,267,93,15,26),(164,292,94,15,29),(109,316,79,15,32)]:
        tumulo(x,y,w,d,h,-1)
    for x,y,w,d,h in [(409,266,145,14,24),(394,299,178,17,30),
                      (371,329,202,19,32),(346,368,230,21,38)]:
        tumulo(x,y,w,d,h,1)
    gargula()
    salvar('subsolo1',640,512)


if __name__=='__main__':
    cripta()
