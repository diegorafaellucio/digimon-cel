"""TUNN02, área 25. Entroncamento sob o vulcão. python -B pc/tunel2.py."""
from math import sin, cos, tau, hypot, pi
from tunel1 import (salvar, poeira, falha, grade, tambor, luz, bracadeira, tubo, fio,
                    ACO, INOX, COBRE, FERRO, PRETO, rocha, rocha_alta, veio, curva,
                    ponto, mix, entre, rng, pick, u)
from scene import box, tri, quad, beam, ball, shadow, tint

W,H=896,640
# Bordas do corredor projetadas a partir da grade. As quatro passagens são
# independentes: norte 110, oeste 113/53, leste 112, escada inferior 52.
oeste=[(-36,379),(51,324),(140,260),(204,200),(258,202),(323,225),
       (348,234),(368,228),(384,202),(426,-30)]
leste=[(436,-30),(474,208),(519,246),(556,258),(610,273),(694,252),
       (754,250),(813,268),(900,296),(934,319)]
sul_o=[(-35,417),(83,405),(190,433),(251,419),(269,388),(310,381),
       (327,439),(342,512),(363,586),(370,681)]
sul_l=[(563,692),(573,513),(615,463),(669,414),(751,387),(832,375),(943,363)]


def cor(x,y):
    d=min(y-curva(oeste if x<430 else leste,x),curva(sul_o if x<440 else sul_l,x)-y)
    c=mix(0x8b6044,0xcc8d52,.45+.17*sin(.076*x+.031*y)+.11*cos(.062*y)+.13*sin(.044*(x-y)))
    c=mix(c,0xffcb79,.41*max(0,1-hypot((x-481)*.84,y-361)/175))
    return tint(c,.62+.38*min(1,max(0,d/46)))


def vao(*pts):
    x=sum(p[0] for p in pts)/len(pts)
    y=sum(p[1] for p in pts)/len(pts)
    return 258<x<334 and 318<y<372 or 373<x<497 and y<214 or 357<x<572 and y>576


def escada(x,y,larg,quant,norte):
    # Degraus de pedra talhada com junta escura e testa lascada.
    for i in range(quant):
        k=i/quant
        w=larg*(1-k*.34 if norte else 1+k*.15)
        px=x+k*(26 if norte else 17)
        py=y+i*(-10 if norte else 14)
        c=mix(0x8c7860,0x282634,min(1,k*1.67))
        n=5 if i%2 else 4
        for j in range(n):
            a=px-w*.5+w*j/n
            b=a+w/n-.67
            luz=tint(c,u(.85,1.14))
            inclina=.077 if norte else -.14
            def p(t,v,h):
                return ponto(t,py+(t-px)*inclina+v,h)
            topo=1.2 if norte else -.8-i*5
            frente=4.3 if norte else 5
            atras=frente-(10 if norte else 14)+.57
            z=topo+u(-.6,.35)
            quad(p(a,atras,z),p(b,atras,z),p(b,0,z),p(a,0,z),luz)
            quad(p(a,0,z),p(b,0,z),p(b,1.1,z-.24),p(a,1.1,z-.24),tint(luz,1.34))
            quad(p(a,1.1,z-.24),p(b,1.1,z-.24),p(b,frente,z-4),p(a,frente,z-4),tint(luz,.57))


def caverna():
    quad((-100,-90,-63),(995,-90,-63),(995,790,-63),(-100,790,-63),0x201b25)
    poeira(W,H,cor,vao)
    escada(429,212,120,24,True)
    escada(466,572,212,8,False)
    for perfil in (oeste,leste):
        falha(perfil,416,0x271e30,0x865037)
    for perfil in (sul_o,sul_l):
        falha(perfil,297,0x221d2c,0x583c34,True)
    for x in range(-21,948,22):
        if 367<=x<=493:continue
        y=curva(oeste if x<422 else leste,x)
        rocha_alta(x,y-12,-2,u(19,34),u(9,17),u(262,428),pick([0x603d36,0x613638,0x784832,0x714238]),13)
        shadow(x,y,1,33,12,.77)
        for _ in range(7):
            s=u(1,6)
            rocha(x+u(-8,8),y+u(-4,6),.21,s*1.26,s*.67,s,pick([0x794632,0x926042,0x5a3634]))
    # Batentes verticais da escada superior, sem obstruir a entrada.
    for i in range(8):
        for sinal in (-1,1):
            y=211-28*i
            x=428+3.7*i+sinal*(63-i*2.1)
            rocha_alta(x,y,0,17,19,127,0x543534 if i<4 else 0x312638)
    for x in range(-8,922,33):
        if 317<=x<=594:continue
        y=curva(sul_o if x<420 else sul_l,x)
        for j in range(5):
            c=mix(0x513935,0x241b2c,j*.22)
            rocha_alta(x+u(-6,6),y+74+j*52,-1,u(24,44),u(15,30),u(38,57),tint(c,u(.8,1.24)),5)
    for x,y in [(40,335),(155,277),(324,284),(532,287),(683,266),(811,272),
                (143,432),(313,462),(714,405),(784,408)]:
        veio(x,y,0,u(.69,1.1))


def passarela():
    # Sobre o poço a oeste, a trama metálica acompanha a passagem 113.
    for i in range(12):
        x=243+10.7*i
        p=(x+4,307,-.09)
        q=(x-3,379,1)
        beam(p,q,2.5,0x783321,4)
    for i in range(8):
        y=319+i*8.55
        beam((243,y,1),(366,y-6,1),2.13,0xab4927,4)
        for j in range(12):
            x=246+j*10.6-i*.86
            cor=0xdc6733 if j%4 else 0xe58739
            box(x,y-.54*j,1.8,3.94,3.26,1.85,cor)
            if j%3==0:ball(x,y-.54*j,2.66,1.25,.75,.75,FERRO)
    for x in (244,361):
        beam((x+3,313,1.46),(x-3,390,1.46),2.2,0x963c28,6)
        shadow(x,348,.14,21,49,.73)


def exaustor(x,y,z,r,fase):
    box(x,y-8,z,2.16*r,11,2.7*r,FERRO)
    box(x,y-2.1,z,2.11*r,3,2.59*r,ACO)
    def p(a,t,d):return (x+cos(a)*t*r,y+d,z+sin(a)*r*t*1.25)
    for i in range(32):
        a=tau*i/32
        b=tau*(i+1)/32
        tri((x,y,z),p(a,.97,0),p(b,.97,0),PRETO)
        for v,w,d,e,c in [(.98,1,0,5,FERRO),(1,.91,5,5,INOX),(.91,.84,5,3.6,ACO),(.84,.84,3.6,0,FERRO)]:
            quad(p(a,v,d),p(b,v,d),p(b,w,e),p(a,w,e),c)
    for i in range(8):
        a=fase+i*tau/8
        quad(p(a,.17,2.4),p(a+.17,.82,.62),p(a+.58,.82,1.1),p(a+.72,.17,2.7),INOX)
        tri(p(a,.17,2.4),p(a+.17,.82,.62),p(a+.06,.71,2),0x72818a)
    beam((x,y,z),(x,y+5,z),r*.23,FERRO,16)
    beam((x,y+5,z),(x,y+6,z),r*.14,COBRE,10)
    for i in [-1,1]:
        for j in [-1,1]:
            ball(x+.94*r*i,y+1,z+1.14*r*j,1.65,1,1.65,INOX)
    for i in range(5):
        dx=(i-2)*.28
        beam(p(pi/2+dx,.84,4),p(-pi/2-dx,.84,4),.38,FERRO,5)


def ventilacao():
    for i in range(3):
        x=269+35*i
        y=265+i*2
        c=[0x6e7781,0x98a1a3,0x535f72][i]
        pts=[(x,y,-7),(x,y,100+i*23),(x-4,y,159+i*14),(x-23,y,218+i*17),
             (x-35,y,328),(x-35,y+12,399)]
        tubo(pts,21,c)
        bracadeira(pts[1],pts[2],21,ACO)
        bracadeira(pts[3],pts[4],21,c)
    tubo([(228,264,-8),(228,264,23),(196,266,70),(147,263,218),(113,258,357)],22,ACO)
    bracadeira((196,266,70),(172,263,136),22,ACO)
    for i in (0,1):
        x=230+i*15
        tubo([(x,277,13),(x-7,277,118),(x-55+i*8,275,310),(x-55+i*8,275,402)],5,COBRE if i else FERRO)
    # Coletor do teto, com flanges e suspensores.
    tubo([(-17,399,100),(62,382,232),(122,366,334),(148,359,386),
          (183,359,407),(343,359,413),(372,359,423),(382,359,477)],15,0x87949a)
    for i in range(8):
        x=142+i*29
        z=405+i*1.1
        bracadeira((x,359,z),(x+27,359,z+1),15,ACO)
        if i%2==0:beam((x+3,368,z),(x,368,485),2,FERRO)
    for x,y,z in [(62,382,232),(86,376,273),(105,371,306)]:
        bracadeira((x,y,z),(x+18,y-5,z+30),15,ACO)
    for i in range(2):
        x=535+48*i
        tubo([(x,284,251),(x,284,291),(x+16,282,326),(x+17,282,406)],16,ACO)
        c=0x667681 if i==0 else 0x778088
        tubo([(x,291,0),(x+14,291,47),(x+18,290,128),(x+10,289,222)],6,c)
        bracadeira((x+14,291,47),(x+18,290,128),6,ACO)
        exaustor(x,299,263-i*18,22+i*4,.12*i)
    tubo([(611,288,-1),(611,288,49),(646,286,121),(648,284,217)],4,COBRE)
    fio((603,289,216),(647,285,212),39,1.74,PRETO)
    for x,y,r in [(273,287,11),(291,297,10),(314,305,12),(330,294,10)]:
        tambor(x,y,r,r*2.21,ACO if x>300 else FERRO)
    tubo([(204,272,14),(255,271,14)],14,0x717481)
    for x in [216,240]:bracadeira((x,272,14),(x+15,272,14),14,FERRO)
    box(327,274,39,39,22,45,FERRO,-.18)
    box(329,287,38,32,2,26,ACO,-.18)
    for j in range(4):
        box(329,288,31+j*4,25,3,2,PRETO,-.18)
    for x,y,z in [(291,297,23),(337,274,63),(585,299,278),(361,201,8),(496,210,9)]:
        luz(x,y,z,1.32)


if __name__=="__main__":
    rng.seed(250252)
    caverna()
    passarela()
    ventilacao()
    salvar(2,W,H)

