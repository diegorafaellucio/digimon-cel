"""OGRE10. Ancoradouro na caverna de Whamon. python -B pc/baleia10.py.
O objeto de cena 39 do MAP, com as peças 40–56, só integra a variante
-sub. O Whamon (146) é um ator e permanece a cargo da campanha.
"""
from fabrica6 import *
from tunel8 import altura,placas,cinza
import tunel8

marfim=0xffe8b6
louro=0xd68a43
mogno=0x773e29
nogueira=0x9d5531
ouro=0xfac14c
W,H=640,384


def agua(w,h,z,frio=False):
    # Reflexos em planos quebrados, fios de espuma e caústicas.
    ant=[]
    for y in range(-48,h+22,7):
        v=[(x+u(-6,6),y+u(-2,2),z+u(-.38,.44)) for x in range(-27,w+28,15)]
        for a,b,c,d in zip(ant,ant[1:],v[1:],v):
            for f in ((a,b,c),(a,c,d)):
                xx,yy,_=[sum(k)/3 for k in zip(*f)]
                r=.45+.13*cos(.036*xx+.048*yy)+.13*sin(.015*xx-.058*yy)
                r+=.08*sin(.033*xx+.025*yy)+u(-.07,.06)
                if frio:
                    k=max(0,1-hypot(xx-310,(yy-430)*.7)/370)
                    tom=mix(0x103455,0x267da4,r*(1-.5*k))
                else:
                    t=max(0,1-hypot(xx-270,yy-207)/152)
                    tom=mix(0x163053,0x2cb5ae,r*.63+t*.34)
                tri(*f,tom)
        ant=v
    for j in range(int(w*h*.0061)):
        x,y=u(0,w),u(-12,h)
        a=u(1,13)
        k=pick([0x478eb0,0x29678c,0x529da7,0x5eb9bf,0x469ba0,0x336d87])
        if rng.random()<.08:k=0xb8efe0
        tri((x-a,y,z+.62),(x+a,y+.17,z+.62),(x+a*.42,y+u(.36,1.12),z+.62),k)


def ondulacao(x,y,z,rx,ry):
    for i in range(45):
        a=u(0,tau);d=u(.042,.34);q=u(.95,1.25)
        def p(a,l):
            return (x+rx*l*cos(a),y+ry*l*sin(a),z+.86)
        quad(p(a,q),p(a+d,q),p(a+d,q+.016),p(a+.06,q+.04),pick([0x8ce0d3,0x55b9b2,0xc5f4dc]))


def rocha(x,y,z,r,h,c):
    t=u(0,pi)
    v=[(r*cos(t+i*tau/8)*u(.82,1.23),r*.53*sin(t+i*tau/8)*u(.87,1.19)) for i in range(8)]
    ant=[]
    for k,esc in [(0,.86),(.18,1),(.53,.97),(.66,1.02),(.88,.78),(1,.51)]:
        a=[(x+dx*esc-k*r*.17,y+dy*esc,z+h*k+u(-.07,.07)*h) for dx,dy in v]
        if ant:
            for i in range(8):
                tom=tint(c,u(.76,1.21)*(.73+.35*k))
                tri(ant[i-1],ant[i],a[i],tom)
                tri(a[i],a[i-1],ant[i-1],tint(tom,u(.89,1.12)))
        ant=a
    for i in range(8):tri(a[i-1],a[i],(x-r*.08,y,z+h*1.1),tint(c,1.19))


def costa(y):
    return altura(y,[(0,288),(161,295),(182,320),(194,297),(215,283),
                     (235,300),(256,345),(277,369),(300,354),(341,311),(398,9)])


def piso(gruta):
    tunel8.rng.seed(142143)
    def p(x,y,z):return max(costa(y),x) if gruta else x,y,z
    ant=[]
    for y in range(24,419,6):
        a=[p(x,y,-.93) for x in range(-24,682,16)]
        for l,r,b,c in zip(ant,ant[1:],a[1:],a):
            quad(l,r,b,c,0x613b3b)
        if ant and gruta:
            x=ant[0][0];x1=a[0][0]
            quad(ant[0],a[0],(x1,y,-29),(x,y-6,-29),pick([0x70413b,0x895339,0x623635]))
            cinza(x,y-6,-2,u(4,8),0xb8764c,u(1,4))
        ant=a
    for x,y,v in placas(23,15,18,421):
        if x>665 or gruta and x<costa(y)-52:continue
        k=.48+.18*cos(.026*x+.027*y)+.13*sin(.021*x-.018*y)+u(-.11,.11)
        c=mix(0x844e42,0xe0aa71,k)
        if y<152:c=mix(c,0x533742,.29)
        a=[p(x+i,y+j,-.67) for i,j in v]
        b=[p(x+.927*i,y+.932*j,.126) for i,j in v]
        for i in range(len(a)):
            quad(a[i-1],a[i],b[i],b[i-1],tint(c,u(.69,.98)))
            tri(b[i-1],b[i],p(x,y,.27),tint(c,u(.944,1.059)))
    for _ in range(1635):
        x,y=u(0,640),u(110,390)
        if gruta and x<costa(y)+2:continue
        l=u(.67,2.82)
        tri((x-l,y,.37),(x+l,y,.37),(x,y-l*.54,.37),pick([0xeab77c,0xaa6849,0x724035]))
    # Faces de basalto e depósitos de cristais junto ao teto da caverna.
    for x in range(-19,701,26):
        y=77+13*sin(.023*x)
        rocha(x,y,-35,38,206,pick([0x855251,0x744449,0x976447]))
        rocha(x,y+13,-22,24,u(47,122),pick([0x794440,0x754444,0x54394a]))
        for j in range(4):
            r=u(3,13)
            cinza(x+u(-12,12),y+u(15,25),-4,r,0x966048,1.1*r)


def coral(x,y,s,c):
    # Ramos de cálcio com pequenas pontas iluminadas.
    for i in range(13):
        dx=s*(i-6)*1.48
        h=s*(13-.9*abs(i-6))+u(-2,2)
        y1=y+u(-3,3)
        a=(x,y1,0);b=(x+dx,y1,h);t=(x+dx*1.61,y1,h*2.13)
        cabo([a,b,t],1.27*s,c,6)
        ponto(t,1.41*s,tint(c,1.37))
        if i%2:
            f=(t[0]+s*u(-6,6),t[1],t[2]-2*s)
            beam(b,f,.78*s,tint(c,1.16),6)
            ponto(f,s,tint(c,1.57))
    for j in range(7):
        cinza(x+u(-10,10),y+u(-2,3),0,u(1.5,5),0x82505a,u(1,4))
    shadow(x,y,0,s*19,s*6,.52)


def faixa_ogre(x,y,z):
    def p(a,b,h=0):
        return x+a,y+h,z-b-8*sin(pi*a/98)
    for j in range(14):
        q=j*7
        quad(p(q,0),p(q+7,0),p(q+7,37),p(q,37),tint(0xae1f37,.91+.13*cos(j*.71)))
        beam(p(q,36.71,.42),p(q+7,36.71,.42),.65,cobre)
    # Letras angulares pintadas sobre o estandarte do disco.
    for i,path in enumerate([[(4,0),(0,5),(0,17),(5,22),(15,18),(15,6),(4,0)],
                            [(15,4),(6,0),(0,5),(0,16),(7,22),(15,18),(15,12),(10,12)],
                            [(1,22),(1,1),(9,0),(15,5),(11,11),(3,12),(15,21)],
                            [(15,1),(0,3),(1,21),(15,19)]]):
        def pt(j,k):return p(8+i*22+j-k*.081,k+7,1.97)
        cabo([pt(*a) for a in path],2.18,0xffe188,7)
        if i==3:beam(pt(1,12),pt(12,10),2.14,ouro)
    for i in (4,94):ponto(p(i,3,1),1.59,cromo)


def barril(x,y,z=0,r=19,h=39,madeira=True):
    c=nogueira if madeira else 0x416078
    for i in range(16):
        t=tau*i/16
        def p(a,s,k):return x+s*r*cos(a),y+s*r*.6*sin(a),z+k*h
        t1=t+.38
        for a,b,k,l in [(.92,1.024,0,.5),(1.024,.92,.5,1)]:
            quad(p(t,a,k),p(t1,a,k),p(t1,b,l),p(t,b,l),tint(c,u(.82,1.12)))
    cylinder(x,y,z,.91*r,h, tint(c,.74),16)
    for k in (.05,.24,.79,.97):
        ring(x,y,z+h*k,r*(.935 if k in (.05,.97) else 1),1.47,tinta if madeira else zinco,16)
    for j in range(-2,3):
        xx=r*j*.32
        a=sqrt(.76*r*r-xx*xx)*.6
        if madeira:beam((x+xx,y-a,z+h+.21),(x+xx,y+a,z+h+.21),.37,mogno,5)
    if not madeira:cylinder(x+.45*r,y,z+h,3.14,1.34,zinco,8)
    shadow(x,y,z,1.24*r,.83*r,.62)


def caixote(x,y,z,w,c=louro):
    h=w*.81
    box(x,y,z+h*.5,w,w*.53,h,mogno)
    for j in range(6):
        dx=x-w*.41+w*j*.164
        box(dx,y,z+h,w*.156,w*.53,1.6,tint(c,u(.77,1.13)))
        box(dx,y+w*.27,z+h*.5,w*.156,1.52,h,tint(c,u(.76,1.04)))
    for a in (-1,1):
        box(x+w*a*.46,y+w*.3,z+h*.5,w*.09,w*.08,h+2,c)
        box(x,y+w*.3,z+h*(.5+.46*a),w+1,w*.08,w*.09,c)
        box(x,y+w*.24*a,z+h+1,w,w*.07,1.3,c)
        for b in (-1,1):ponto((x+w*a*.46,y+w*.35,z+h*(.5+.44*b)),.96,zinco)
    beam((x-.4*w,y+.29*w,z+3),(x+.4*w,y+.29*w,z+h-2),w*.056,nogueira,6)
    shadow(x,y,z,w*.8,w*.47,.46)

def atracadouro():
    agua(644,390,-17)
    ondulacao(188,176,-17,91,28)
    ondulacao(185,199,-17,115,36)
    piso(True)
    # Laje baixa, troncos e pranchas do atracadouro em diagonal.
    costa_baixa=[(-10,327),(91,338),(176,327),(246,312),(369,282),(425,277),(680,309)]
    for a,b in zip(costa_baixa,costa_baixa[1:]):
        quad((*a,-.28),(*b,-.28),(b[0],414,-.28),(a[0],414,-.28),0x966046)
        quad((*a,-.38),(*b,-.38),(*b,-24),(*a,-24),mogno)
    def tab(x,y,z):
        return 259+x+.91*y,258-.28*x+.83*y,z
    casco(tab,-89,-17,142,115,-5,3.72,mogno)
    for a in (-79,-53,21,44):
        beam(tab(a,-20,-5),tab(a,107,-5),4.91,mogno)
        for j in range(3):
            x,y,z=tab(a,12+j*30,-6)
            ring(x,y,z,17,4.41,ferro,17)
    for j in range(13):
        a=-83+u(-3,4)
        b=-16+j*8.67
        c=tint(louro,u(.79,1.11))
        casco(tab,a,b,132,7.59,-1.32,2.65,c)
        for x in (-77,42):porca(*tab(x,b+3.4,1.38),1.17)
        for i in range(5):
            x=u(-65,20)
            y=b+u(.6,6.83)
            tri(tab(x-7,y,1.47),tab(x+18,y,1.47),tab(x,y+.37,1.47),tint(c,.71))
    # Elos de corrente submersos nas extremidades.
    for x,y in [(178,270),(212,320),(248,247),(323,286)]:
        ring(x,y,-2,8.7,2.1,zinco)
    faixa_ogre(523,116,89)
    for x,y,s,c in [(275,131,1.38,0xef6577),(312,125,1.12,0xa69ad8),
                    (334,123,.93,0x5cd4c3),(555,134,1.31,0xc57695),
                    (604,144,1.84,0x51bdaa),(628,153,1.26,0xa095ec)]:
        coral(x,y,s,c)
    # Ventoinha da parede. O disco usa uma grade circular e cabeamento azul.
    box(439,111,45,29,14,53,grafite)
    for i in range(4):box(434+i*4,118.6,38,2,1.42,15,tinta)
    for i in range(21):
        t=tau*i/21
        def p(t,r):return 439+r*cos(t),120,80+r*sin(t)
        beam(p(t,29),p(t+.302,29),1.28,zinco)
        beam(p(t,3),p(t,29),.47,zinco,5)
        if i%3==0:tri(p(t,3),p(t-.2,24),p(t+.46,21),turquesa)
    beam((439,110,80),(439,125,80),6.76,ferro,16)
    for j in range(2):
        x=175+41*j
        cabo([(x,96,166),(x+11,104,105),(x,109,56),
              (x+7,127,17),(x-8,127,-13)],4.17,zinco)
    for x,y in [(121,370),(161,384),(35,367)]:
        barril(x,y,r=21,h=39)
    for x,y in [(44,392),(86,398),(470,371)]:
        caixote(x,y,0,39)
    barril(436,370,r=16,h=27,madeira=False)
    barril(335,379,r=15,h=16,madeira=False)
    box(509,388,13,36,39,24,0xacbdc3)
    box(509,388,26,7,39.4,1.72,louro)


def submarino():
    # Submersível verde de casco arredondado, cabine, periscópio,
    # focinho em metal claro e dutos vermelho/azul vistos no atlas MAP.
    musgo=0x619950
    oliva=0x396845
    x,y=116,246
    shadow(x,y,-16,113,63,.57)
    ball(x,y,21,86,49,59,musgo,27,16)
    ball(x+3,y-3,58,54,31,29,0x84b956,24,13)
    tubo(x,y,73,30,15,oliva)
    ring(x,y,87,31,4.12,zinco,22)
    cylinder(x,y,88,27,2,breu,20)
    ring(x,y,89,27,1.46,lima,20)
    for i in range(12):
        t=tau*i/12
        porca(x+32*cos(t),y+19.1*sin(t),90,1.24)
    cabo([(65,224,58),(65,224,112),(65,216,129),(83,215,129)],5.44,oliva)
    flange((74,215,129),(89,215,129),6.73,zinco)
    for x0 in (140,157,174):
        cabo([(x0,273,42),(x0,264,71),(x0,239,77),(x0,222,74)],1.62,ferro)
        for y0,z in [(273,42),(222,74)]:
            ponto((x0,y0,z),2.71,cromo)
    for a in (-1,1):
        ball(105,y+46*a,26,29,12,11,0x8bad57,13,7)
    beam((86,276,34),(86,296,34),18,ferro,18)
    beam((86,296,34),(86,299,34),14.12,0x183641,17)
    for i in range(8):
        t=tau*i/8
        ponto((86+16*cos(t),299,34+16*sin(t)),1.48,cromo)
    cabo([(82,296,31),(62,311,24),(29,319,8),(7,341,-8)],7.13,cromo)
    for j in (0,1):
        cabo([(96,298,33),(97,312,19),(113+j*11,317,2),(145+j*9,339,-8)],2.1,
             [0xdd3f38,0x255784][j])
    for j in range(3):
        x1=137+j*8
        beam((x1,293-j*3,36),(x1,282-j*3,55),2.19,oliva)
        ponto((x1,294-j*3,36),2.38,zinco)
    ball(194,235,23,31,12,11,oliva,14,8)
    for j in range(7):
        ponto((184+j*2,253,29+j*4),1.41,zinco)


if __name__=='__main__':
    rng.seed(14210)
    atracadouro()
    salvar('baleia10',640,384)
    submarino()
    salvar('baleia10-sub',640,384)
