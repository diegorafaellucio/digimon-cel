"""MIST01 · Trilha dos lampiões. Gerar com python -B pc/nevoa1.py."""
from nevoa_comum import *


def sinuoso(pts,x):
    for (a,b),(c,d) in zip(pts,pts[1:]):
        if x<=c:return b+saturar((x-a)/(c-a))*(d-b)
    return pts[-1][1]


def clareira(x,y,f):
    # Luz filtrada por um conjunto de copas acima da trilha.
    d=x*.041+y*.066
    l=sin(d+.9*cos(.015*y))*.55+.34*sin(d*.46+y*.007)+.18*cos(.026*x-.059*y)
    return saturar(f+.28*l+.12*max(0,cos(.015*x+.011*y)))


def borda(pts,s=1):
    """Avencas e folhas outonais agrupadas em ilhas com pequenas clareiras."""
    for a,b in zip(pts,pts[1:]):
        r=hypot(a[0]-b[0],a[1]-b[1])
        for i in range(int(r/(s*7.6))):
            x,y=meio(a,b,u(.01,.99))
            x+=u(-11,11);y+=u(-8,8)
            k=u(.38,1.13)*s
            folha=rng.random()<.21
            folhagem(x,y,k,folha)
            for j in range(8):
                dx,dy=u(-19,19),u(-8,9)
                if j==1 and rng.random()<.71:
                    flowers(x+dx,y+dy,s*u(.69,1.52),pick((0xffd274,0xfd7635,0x90dec2)))
                else:
                    grass(x+dx,y+dy,s*u(.68,1.83),u(.59,1.08))
            if rng.random()<.41:pedra(x+u(-6,6),y+u(-6,6),k*10,k*7)


def crista(pts,t=1):
    """Rocha fragmentada em bulbos assimétricos."""
    for x,y,r,h in pts:
        pedra(x,y,r,h)
        for a in range(5):
            k=r*u(.24,.51)
            xx=x+cos(a*1.223)*r*.86
            yy=y+sin(a*1.223)*r*.56
            pedra(xx,yy,k,h*u(.28,.65))
        for i in range(4):
            a=u(0,tau)
            folhagem(x+r*.36*cos(a),y+r*.21*sin(a),u(.32,.66)*t,i==2,h*.96)


def copa(x,y,z,r,ocre=False):
    # Grupos de folhas com lâmina bicolor sobre uma massa fechada.
    cores=(0x17644d,0x1c4b42,0x438e4c,0x61ad45) if not ocre else (0x9d4530,0xbc5428,0xe4782c,0xf4aa36)
    for i in range(8):
        a=tau*i/8
        k=r*u(.28,.51)
        xx,yy,zz=x+.6*r*cos(a),y+.31*r*sin(a),z+u(-.18,.17)*r
        c=pick(cores[:3])
        ball(xx,yy,zz,k,.6*k,.69*k,c,8,5)
        for j in range(31):
            b=j*2.4
            l=u(.68,1.13)
            p0,q,t=xx+k*l*cos(b),yy+.59*k*l*sin(b),zz+.77*k*(1.08-l)
            d=u(2,6.1)
            def p(m,w,h):
                return p0+d*(m*cos(b)-w*sin(b)),q+.6*d*(m*sin(b)+w*cos(b)),t+d*h
            f=pick(cores)
            for g in (-1,1):
                quad(p(-.61,0,.61),p(.19,g*.48,.13),p(1.29,0,-.61),p(.22,0,.36),tint(f,1+.17*g))


def ramo(pts,r,t,cor=raiz):
    n=len(pts)-1
    for j,(a,b) in enumerate(zip(pts,pts[1:])):
        k=r+(t-r)*j/n
        k2=r+(t-r)*(j+1)/n
        beam(a,b,k,cor,10,k2)
        if j>0:ball(*a,k*1.04,k*.65,k*1.04,cor,9,4)
        for l in (-.52,.07,.68):
            def p(v,q):return v[0]+l*q,v[1]+q*.56*sqrt(1-l*l),v[2]+.13*q
            beam(p(a,k),p(b,k2),k*.123,tint(cor,1.32),5,k2*.08)


def cano_antigo(a,b,r,n):
    beam(a,b,r,petroleo,18)
    for j in range(n):
        t=(j+.15)/n
        def p(d):return meio(a,b,t+d/n)
        beam(p(0),p(.18),r*1.13,0x362f34,22)
        beam(p(.07),p(.12),r*1.15,0xcf914b if j in (0,n-1) else 0x657268,22)
        beam(p(.18),p(.25),r*1.09,0x5e5140,18)
    q=meio(a,b,1.014)
    beam(b,q,.79*r,breu,18)
    beam(q,meio(a,b,1.029),.57*r,0x0a1420,18)


def outono(w,h,luz,ilhas):
    # Grupos de folhas sob as copas, com clareiras de barro entre eles.
    for j in range(238):
        x=u(0,w);y=u(0,h)
        f=luz(x,y)
        if f>.48 and rng.random()>.27:continue
        for _ in range(11):
            cx=x+u(-22,22)
            cy=y+u(-10,10)
            a=u(0,tau);r=u(1.3,5.1)
            c=tint(pick((0xf89236,0xa74425,0xe2c04c,0x5b9854)),.62+f*.48)
            def p(m,b,z):
                return cx+r*(m*cos(a)-b*sin(a)),cy+.61*r*(m*sin(a)+b*cos(a)),z
            for k in (-1,1):
                quad(p(-.8,0,.24),p(0,.45*k,.11),p(1,0,.26),p(0,0,.8),tint(c,1+.22*k))
            if rng.random()<.32:grass(cx,cy,u(.39,.91),.81)
    for x,y,z in ilhas:
        # Do galho pendem cipós em quatro tons, com as folhas de perfil.
        for k in range(6):
            d=u(25,77);a=u(-25,25)
            b=sin(d)
            def p(t,j=0,q=0):
                return x+a+t*b*9+j+3*cos(5*t),y+sin(a)*7+sin(3*t)*4,z-t*d+q
            for i in range(12):
                t=i/12
                beam(p(t),p(t+1/12),.63,0x325f49,5)
                e=1 if i%2 else -1
                cor=pick((0x2e7945,0x398340,0x72a840,0x87b64f))
                quad(p(t),p(t,5*e,2),p(t,10*e,-2),p(t,4*e,-4),cor)
        copa(x,y,z+3,49)
        for i in range(6):
            a,b=x+u(-32,32),y+u(-7,8)
            c=z-u(26,66)
            ponto((a,b,c),u(.58,1.3),pick((ouro,lima,gelo)))


def bosque():
    # O braço direito desemboca no gatilho 111, ao norte das penhas.
    def luz(x,y):
        d=abs(x-sinuoso([(0,41),(110,137),(208,247),(324,209),(526,312),(670,257),(769,184)],y))
        trilha=saturar((172-d)/122)
        norte=saturar((99-abs(y-237+x*.249))/71)
        faixa=max(trilha,norte)
        return clareira(x,y,.07+.74*faixa)
    solo(640,768,luz)
    # A trilha bifurca contornando a velha tubulação enterrada.
    toco(266,22,69,195,-49)
    toco(392,31,48,154,35)
    toco(661,156,42,263,47)
    toco(596,365,86,227,96)
    toco(630,722,118,376,23)
    toco(13,487,81,303,-24)
    toco(-12,643,54,251,22)
    crista([(175,9,48,75),(237,50,54,89),(318,15,56,122),(351,77,54,51),
            (437,15,31,67),(637,81,24,51),(607,304,54,103),(507,283,56,91),
            (456,347,54,102),(609,401,59,142),(522,430,55,98),(588,492,77,85),
            (511,685,52,86),(464,727,59,69),(421,782,63,59),
            (-6,226,30,48),(-17,362,42,62),(9,474,69,181),(22,550,61,96),
            (14,691,42,51),(22,794,42,70)])
    borda([(146,44),(201,66),(287,59),(322,91),(394,91),(463,40)],.94)
    borda([(24,298),(65,408),(104,479),(79,546),(103,615),(53,733)])
    borda([(607,218),(546,247),(432,266),(392,306),(439,383),(522,423),
           (472,512),(460,611),(458,693),(342,808)])
    for x,y,z,r in [(618,419,177,77),(558,674,166,57),(355,39,47,67),
                  (5,475,121,51),(-4,770,54,39),(172,6,46,44)]:
        copa(x,y,z,r,True)
    ramo([(610,316,32),(631,251,109),(655,203,254),(537,197,329)],25,9,0x50433f)
    ramo([(512,321,28),(462,341,53),(421,311,15),(386,301,10)],16,3.3)
    ramo([(47,542,82),(84,551,56),(51,597,39),(100,609,0)],17,4)
    ramo([(551,753,71),(488,686,64),(477,655,26),(448,625,12),(432,604,21)],27,4)
    cano_antigo((649,500,36),(514,582,32),45,6)
    cano_antigo((22,423,51),(23,623,23),23,5)
    cano_antigo((6,199,13),(77,211,14),12,4)
    # Tampa esmaltada clara que se destaca no fundo original.
    beam((56,208,14),(80,212,14),13,0xabc3ac,18)
    beam((57,208,14),(61,208,14),13.4,ouro,18)
    for x,y,s in [(139,72,1.32),(425,115,.83),(573,224,1.13),(103,593,1.17),
                  (444,430,.88),(56,686,.71)]:
        luzinha(x,y,s)
    outono(640,768,luz,[(636,334,162),(534,403,134),(10,455,157),(254,111,165),
                        (74,607,110),(555,762,143)])
    salvar("nevoa1",640,768)


if __name__=="__main__":
    bosque()
