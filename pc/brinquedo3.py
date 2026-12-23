"""OMOC03 · Planetário dos brinquedos. Gerar com python -B pc/brinquedo3.py."""
from brinquedo4 import *

rng=Random(14651)
u,pick=rng.uniform,rng.choice
prata=0xb4c7e5
marfim=0xffedbc
ciano=0x55e7fa


def cosmico():
    vazio(768,640)
    def p(r,t,z=-77):
        return 384+381*r*cos(t),337+370*r*sin(t)+.8*z,z
    def faixa(h):
        return [p(h,tau*j/100) for j in range(100)]
    ant=faixa(.001)
    for j in range(25):
        cur=faixa((1+j)/25)
        for i in range(100):
            f=.42+.32*sin(i*.134+j*.2)+.18*cos(i*.18-j*.11)
            quad(ant[i-1],ant[i],cur[i],cur[i-1],mix(0x03072a,0x274280,f))
        ant=cur
    for j in range(3650):
        x,y,_=p(u(.22,1)**.5,u(pi,tau))
        r=u(.14,.74)
        c=pick([0x79a6f9,0xb2e6ff,0xfff0bc,0xe5ebff])
        z=-76
        y+=.8
        tri((x-r,y,z),(x+r,y,z),(x,y-r*1.61,z),c)
        if j%53==4:
            for i in (0,pi/2):
                def q(t,k):
                    return x+cos(i)*t-sin(i)*k,y+sin(i)*t+cos(i)*k,z
                quad(q(-4,0),q(0,-.91),q(4,0),q(0,.91),gelo)


def planeta(x,y,r,cores,a=0,aneis=0):
    # Esfera com bandas de nuvens e anéis que passam por trás do globo.
    def p(t,b):
        return (x+r*(cos(b)*cos(t)*cos(a)-sin(b)*sin(a)),
                y+r*(sin(b)*cos(a)+cos(b)*cos(t)*sin(a)+.34*cos(b)*sin(t)),
                -44+r*.35*cos(b)*sin(t))
    ant=[]
    for i in range(29):
        f=(i/28-.5)*pi
        cur=[p(tau*j/38,f+.052*sin(tau*j/38*3+i*.22)*cos(f)) for j in range(38)]
        if ant:
            for j in range(38):
                quad(ant[j-1],ant[j],cur[j],cur[j-1],cores[(i//2)%len(cores)])
        ant=cur
    if aneis:
        def q(t,h):
            b=r*h*cos(t);c=r*.34*h*sin(t)
            d=-44+.6*r*sin(t)
            return x+b*cos(a)-c*sin(a),y+b*sin(a)+c*cos(a)+.8*(d+44),d
        for k,c in [(1.38,ouro),(1.49,aneis),(1.56,marfim)]:
            for j in range(72):
                t=tau*j/72;v=tau*(j+1)/72
                quad(q(t,k),q(v,k),q(v,k+.08),q(t,k+.08),c)


def tabuleiro():
    # Comprimir cada fileira a caminho do horizonte. Recorte convexo em
    # torno da cúpula, com uma aba extra no acesso ao sul.
    def p(i,j):
        y=176+(j*.52+j*j*.011)*23.7
        return 384+(i+.5)*(25+j*.884),y
    def dentro(a):
        x,y=a
        return ((x-384)/384)**2+((y-411)/238)**2<=1 or (y>533 and 236<x<529)
    def canal(a,b):
        for _ in range(12):
            c=meio(a,b)
            if dentro(c):a=c
            else:b=c
        return a
    for j in range(26):
        for i in range(-17,16):
            pts=[p(i,j),p(i+1,j),p(i+1,j+1),p(i,j+1)]
            cur=[]
            for k in range(4):
                a,b=pts[k-1],pts[k]
                if dentro(a):
                    cur.append(a)
                    if not dentro(b):cur.append(canal(a,b))
                elif dentro(b):cur.append(canal(b,a))
            if len(cur)<3:continue
            c=0xeaf7ff if (i+j)%2==1 else 0x1d55be
            cx,cy=map(lambda l:sum(l)/len(l),zip(*cur))
            for h in range(len(cur)):
                a,b=cur[h-1],cur[h]
                tri((*a,0),(*b,0),(cx,cy,.05),tint(c,.923+.065*(h%2)))
                quad((*a,0),(*b,0),(*b,-11),(*a,-11),tint(c,.66))
                tri((*a,.1),(*b,.1),(*meio(meio(a,b),(cx,cy),.127),.13),mix(c,gelo,.26))
    for j in range(52):
        a=pi+pi*j/52;b=pi+pi*(j+1)/52
        def q(t):return 384+384*cos(t),411+238*sin(t),.6
        if q(a)[1]<284:beam(q(a),q(b),5.1,zinco,8)


def arco(x,y,largura,alt,n):
    # Longarina curva vazada. Cada placa tem seu próprio furo, com rebaixo
    # de metal azulado e uma linha de parafusos na base.
    def p(a,b,z):
        k=n*b**2.8+.48*z*b
        return x+a*(1-b*.25)+k,y+z*.53,alt*b
    for i in range(9):
        def q(a,b,z):
            t=(i+.5+b*.5)/9
            return p(a*largura/2,t,z)
        for j in range(24):
            u=tau*j/24;v=tau*(j+1)/24
            def f(t,d,h):
                k=max(abs(cos(t)),abs(sin(t)))
                return q(cos(t)*d[0],sin(t)*d[1],h) if d else q(cos(t)/k,sin(t)/k,h)
            a,b=(.52,.71),(.45,.61)
            for t,d,h,e,k,c in [(0,None,0,a,0,ferro),(1,a,0,b,-2,zinco),(2,b,-2,b,-17,tinta),
                                  (3,None,-17,a,-17,0x253353),(4,None,-17,None,0,zinco)]:
                quad(f(u,d,h),f(v,d,h),f(v,e,k),f(u,e,k),tint(c,1+.16*sin(u)))
    for a in (-1,1):
        for j in range(16):
            beam(p(a*largura*.5,j/16,0),p(a*largura*.5,(j+1)/16,0),2,cromo,7)
    box(x,y-4,2,largura+10,16,4,grafite)
    for i in range(-2,3):
        porca(x+i*largura*.205,y+1,4,1.93)


def orbita():
    # Satélite mecânico verde com antenas e mancal suspenso.
    x,y,z=240,203,47
    shadow(x,y,.13,52,27,.38)
    ball(x,y,z,47,27,47,0x45b337,28,18)
    for i in range(12):
        t=tau*i/12
        def q(r):return x+r*cos(t),y+3,z+r*sin(t)
        if i in (1,2,4,5,6):
            beam(q(44),q(62),2.37,zinco)
            ponto(q(64),6,gelo)
        ponto((x+34*cos(t),y+18,z+34*sin(t)),6.1,0xfa96db)
    for a,b,r,c,t in [(0,16,36,zinco,31),(16,19,32,cromo,32),(19,36,31,prata,19),
                      (36,41,18,azul,13),(41,56,7,zinco,7)]:
        def p(k):return x+16+k*.58,y+15+k*.42,z-9-k*.47
        beam(p(a),p(b),r,c,24,t)
    for i in (43,46,49,52):beam(p(i),p(i+1),8,cromo,12)
    ponto(p(56),7,menta)
    for i in range(3):
        t=tau*i/3+1
        ponto((x+31+22*cos(t),y+25+9*cos(t),z-14+19*sin(t)),6,rubi)
    cabo([(244,204,88),(239,205,124),(226,207,164),(226,213,294)],5,prata)
    for a,b in [(239,124),(226,164)]:
        ponto((a,204,b),16,ferro)
        ponto((a,213,b),9,zinco)
        ponto((a,218,b),4,ouro)


def robo():
    # Pequeno móbile a corda suspenso à direita do planeta verde.
    x,y,h=315,169,57
    cylinder(x,y,h,0.41,239,cromo)
    ball(x,y,h,22,14,23,cromo,24,12)
    for k in (-1,1):
        a=x+10*k
        ponto((a,y+12,h+8),5.1,tinta)
        ponto((a-1.6,y+14,h+10),1.71,gelo)
        beam((a,y,h+19),(a+6*k,y,h+30),1.2,grafite)
        ponto((a+6*k,y,h+30),3.45,menta)
        beam((a,y,h-14),(a+4*k,y,h-40),3.1,tinta)
        ponto((a+4*k,y,h-41),5.6,rubi)
        beam((a+9*k,y,h),(a+18*k,y,h-22),2.2,ferro)
        ponto((a+18*k,y,h-23),5.4,ouro)
    for i in range(-2,3):
        c=vinho if i%2==0 else rubi
        box(x+6*i,y+12,h-6+abs(i)*2,6,4,10,c)
        box(x+6*i,y+15,h+abs(i)*2,4.9,3,6,gelo)
    shadow(x,y+45,.13,16,6,.34)
    cylinder(x,y+45,0,10,7,azul,12,7)
    cylinder(x,y+45,7,1.1,36,cromo,5)


def foguete():
    # Foguete cromado pendurado no lado direito do planetário.
    shadow(518,192,.01,67,16,.34)
    def p(r):return (514+r,187-.14*r,34)
    for a,b,r,t,c in [(-66,-38,.5,23,cromo),(-38,-17,23,31,prata),(-17,7,31,32,zinco),
                      (7,23,32,26,cromo),(23,39,26,16,zinco),(39,50,16,13,grafite),
                      (50,59,13,20,rubi),(59,62,20,20,vinho)]:
        beam(p(a),p(b),r,c,28,t)
    for d in (-1,1):
        quad((536,188,34+21*d),(561,181,34+13*d),(586,183,34+34*d),(561,189,34+34*d),rubi)
        tri((539,188,34+22*d),(562,182,34+27*d),(561,189,34+34*d),0xfc6b43)
    for i in (-19,9):
        beam(p(i),p(i+2),32.5,grafite,30)
        for j in range(12):
            t=tau*j/12
            ponto((514+i,187-i*.14+19.45*cos(t),34+32.6*sin(t)),1.24,gelo)
    for d,r,c in [(0,14,vinho),(2,12,ouro),(3,10,0x128cc2),(4,6,ciano)]:
        beam((486,209+d,35),(486,210+d,35),r,c,23)
    ball(511,183,65,27,13,14,ciano,20,12)
    ring(511,183,65,26,1.7,rubi)
    for x in (479,542):cylinder(x,182,48,.54,215,cromo,5)


def monomotor():
    # Nave de passeio sobre um pedestal vermelho, com propulsores laterais.
    x,y=585,323
    def p(i,j,k):return x+i+.43*j,y-j*.52+.22*i,k
    shadow(x,y,.19,83,42,.5)
    for z,r,h,c in [(0,58,14,grafite),(4,59,3,prata),(14,63,6,vinho),(20,61,5,rubi)]:
        cylinder(x,y,z,r,h,c,36)
    for s in (-1,1):
        quad(p(13*s,-18,31),p(93*s,52,36),p(83*s,66,42),p(21*s,55,45),prata)
        for a,b,c,r,d in [(-55,-28,rubi,15,22),(-28,-22,azul,22,22),(-22,1,gelo,22,22),
                          (1,9,azul,22,22),(9,27,rubi,22,21),(27,56,rubi,21,12),
                          (-58,-55,ferro,13,17),(-59,-58,sol,9,9),(-60,-59,marfim,6,6)]:
            beam(p(s*43,a,38),p(s*43,b,38),r,c,20,d)
        ponto(p(s*43,55,40),12,ferro)
    ant=[]
    for j,r,h in [(-69,2,32),(-42,22,44),(-21,32,49),(3,38,53),
                  (37,35,56),(63,21,54),(76,12,46)]:
        cur=[p(r*cos(t),j,h+r*.79*sin(t)) for t in (tau*i/32 for i in range(32))]
        if ant:
            for k in range(32):
                quad(ant[k-1],ant[k],cur[k],cur[k-1],0xebe8da if k<15 else zinco)
        ant=cur
    for z,r,c in [(71,28,rubi),(73,25,0x142142),(83,18,0x24436d)]:
        ball(589,320,z,r,r*.81,17,c,22,10)
    ball(582,326,93,6,3,2,0x91e0ef,9,5)
    tri(p(0,29,62),p(0,88,52),p(0,89,102),rubi)


def capsula():
    x,y=579,512
    shadow(x,y,.08,57,29,.54)
    cylinder(x,y,8,29,36,zinco,18,34)
    for k in (12,19,39):
        ring(x,y,k,30 if k<22 else 33,2,cromo)
    for i in range(3):
        t=tau*i/3+1.57
        def p(r,j,z):
            return (x+r*cos(t)-j*sin(t),y+.61*(r*sin(t)+j*cos(t)),z)
        for k in [-1,1]:
            a=[p(22,7*k,32),p(42,6*k,23),p(59,2*k,27),p(58,1*k,0),p(26,4*k,13)]
            for j in range(1,4):
                tri(a[0],a[j],a[j+1],rubi)
        cabo([p(23,0,37),p(45,0,24),p(58,0,27),p(58,0,1)],3.4,vinho)
    ant=[]
    for h,r,c in [(39,32,tinta),(50,30,0x2e5982),(65,27,0x3b8fbd),
                  (84,20,0x59ccea),(96,12,0xa6e0e9),(102,.1,0xc9ffff)]:
        cur=[(x+cos(t)*r,y+sin(t)*.61*r,h) for t in (i*tau/24 for i in range(24))]
        if ant:
            for j in range(24):
                quad(ant[j-1],ant[j],cur[j],cur[j-1],tint(c,1+.38*cos(tau*j/24-2.2)**16))
        ant=cur
    ball(566,521,80,4,2,8,gelo)
    ring(x,y,43,32,2.65,rubi)


def console():
    # Console à trois manettes avec cadran analogique et volant cranté.
    def p(i,h,d):
        return 175+.79*i+.93*d,546-.51*i+.53*d,h
    casco(p,-42,0,84,116,-164,164,0x1b273b)
    metal(p,-42,0,84,116,0,grafite,5)
    metal(p,-18,72,36,27,3,ferro,3)
    placa(p,-14,76,28,20,marfim,4.7)
    beam(p(-2,78,5),p(10,89,5),1.27,rubi)
    for x in (-26,0,26):
        metal(p,x-5,9,10,50 if x else 60,3,zinco,2)
        placa(p,x-2,11,4,42 if x else 53,breu,4)
    for i in range(3):
        a=p(-15,117,-100+22*i)
        b=p(-15,178,-91+22*i)
        beam(a,b,4,prata)
        ponto(b,9.5,rubi)
        ponto(meio(a,b,.03),7.2,grafite)
    for j in range(13):
        x=-28+j*4.8
        a=p(x,116,-131)
        b=p(x,117,-149)
        beam(a,b,1.2,ferro)
    for i in range(5):
        ponto(p(26,119,i*12-121),3.4,[menta,ouro,rubi,gelo,azul][i])
    x,y,z=p(20,147,-24)
    beam((x,y,z-37),(x,y,z),3.7,cromo)
    ring(x,y,z,22,3.31,rubi,28)
    ponto((x,y,z),6,prata)
    for a in (0,2.1,4.2):beam((x,y,z),(x+22*cos(a),y+13*sin(a),z),1.67,rubi)
    shadow(102,502,.12,99,39,.48)


if __name__=="__main__":
    cosmico()
    planeta(214,56,29,[0xcd759c,0x8b64df,0xf7ad7b],-.92,0xf0a6ff)
    planeta(302,62,19,[0xf8d69e,0xdda168,0x913c45],-.34)
    planeta(425,75,36,[0xf5bd91,0x91bbab,0xfbefb1,0xffdda5],.49,0xf96e36)
    planeta(558,63,39,[0x91e591,0x3ccbb2,0xf3ebdd,0x4395ae],-.48)
    tabuleiro()
    arco(91,282,76,378,260)
    arco(712,378,91,486,-358)
    arco(256,188,32,260,94)
    arco(426,204,27,279,-35)
    orbita()
    robo()
    foguete()
    monomotor()
    capsula()
    console()
    salvar("brinquedo3",768,640)
