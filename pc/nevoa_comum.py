"""Floresta Nebulosa · materiais de barro, musgo, madeira e bronze antigo."""
from fabrica6 import *
from gramado import grass, flowers

rng=Random(115103)
u,pick=rng.uniform,rng.choice
musgo=0x619457
xisto=0x395465
avela=0xa06031
brasa=0xd57729
petroleo=0x173b43
raiz=0x4e3934
acafrao=0xe2a24a


def saturar(x):
    return min(1.,max(0.,x))


def solo(w,h,luz,cor=None):
    """Piso do MAP em z=0, com uma camada de folhas e cascalho bem rasa."""
    def base(x,y):
        f=.55+.15*sin(.047*x-.072*y)+.13*sin(.072*x+.094*y)+.08*sin(.149*x-.11*y)
        s=saturar(luz(x,y))
        sombra=mix(0x292a39,0x725140,saturar(f))
        sol=mix(0x99613c,0xe6b665,saturar(f))
        return mix(sombra,sol,saturar(s+(f-.5)*.27))
    def final(x,y,c):
        return cor(x,y,c) if cor else c
    ant=[]
    for y in range(-16,h+17,6):
        nova=[(x+u(-3.7,3.7),y+u(-2.2,2.2),u(-.15,.01)) for x in range(-21,w+22,10)]
        for a,b,c,d in zip(ant,ant[1:],nova[1:],nova):
            x,y0=meio(a,c)[:2]
            tom=base(x,y0)
            tri(a,b,c,final(x,y0,tint(tom,u(.92,1.074))))
            tri(a,c,d,final(x,y0,tint(tom,u(.916,1.09))))
        ant=nova
    for j in range(w*h//90):
        x,y=u(1,w-1),u(1,h-1)
        a=u(0,tau);r=u(.41,4.14)
        c=base(x,y)
        def p(t,b,h):
            return x+r*(t*cos(a)-b*sin(a)),y+.6*r*(t*sin(a)+b*cos(a)),h
        if j%14==0:
            c=mix(c,pick((0xe3a947,0x689146,0xb25326,0xef9b36)),.71)
            for k in (1,-1):
                quad(p(-1,0,.03),p(-.11,k*.64,.19),p(1,0,.16),p(0,0,.38),
                     final(x,y,tint(c,1+.14*k)))
        else:
            tri(p(-.7,0,.035),p(.83,.2,.031),p(.08,u(.18,.82),.032),
                final(x,y,tint(c,u(.72,1.25))))


def pedra(x,y,r,h,z=0):
    """Pedra em camadas inclinadas, com face úmida e pequenas placas de musgo."""
    n=11; a=u(0,tau)
    pts=[(u(.87,1.13),a+tau*(i+u(-.16,.16))/n) for i in range(n)]
    dx,dy=u(-.21,.22),u(-.15,.15)
    cor=pick((0x334756,0x405957,0x3b505e,0x496159,0x4f6562))
    ctop=pick((0x62925c,0x628169,0x5a8050,0x899d5b))
    shadow(x,y,z+.05,1.23*r,.76*r,.55)
    ant=[]
    for k,d,t in [(-.06,.96,.66),(.21,1,.77),(.63,.87,1),(.89,.69,1.17),(.99,.43,1.19)]:
        cur=[(x+r*(dx*k+f*d*cos(b+k*.2)),y+r*.6*(dy*k+f*d*sin(b+k*.2)),z+h*(k+u(-.062,.06)))
             for f,b in pts]
        if ant:
            for j in range(n):
                c=mix(tint(cor,t),ctop,u(.1,.93)) if k>.85 else tint(cor,t)
                tri(ant[j-1],ant[j],cur[j],tint(c,u(.8,1.08)))
                tri(ant[j-1],cur[j],cur[j-1],tint(c,u(.94,1.1)))
                if k>.87 and rng.random()<.68:
                    a,b=cur[j-1],cur[j]
                    q=meio(ant[j],ant[j-1])
                    p=meio(q,meio(a,b),.6)
                    tri((a[0],a[1],a[2]+.5),(b[0],b[1],b[2]+.5),
                        (p[0],p[1],p[2]+1.3),tint(ctop,u(.87,1.34)))
        ant=cur
    for j in range(n):
        tri(ant[j-1],ant[j],(x+r*dx,y+.6*r*dy,z+h*1.02),tint(ctop,u(.83,1.11)))


def folhagem(x,y,s=1,ocre=False,z=0):
    """Touceira arqueada. Nervura e limbo recebem tons de luz diferentes."""
    cor=pick((0x19855c,0x3a9f54,0x4a993c,0x259669,0x218a70)) if not ocre else pick((0xcc6925,0xf0a63c,0xce5922))
    shadow(x,y,z+.13,s*17,s*8,.41)
    for i in range(13):
        t=tau*i/13+u(-.2,.2)
        a=u(10,23)*s
        h=u(15,36)*s
        w=u(2.71,5.56)*s
        c=tint(cor,u(.76,1.15))
        def p(d,b,k):
            return x+a*d*cos(t)-w*b*sin(t),y+.6*(a*d*sin(t)+w*b*cos(t)),z+h*k
        for k in (-1,1):
            tri(p(.05,0,0),p(.26,k,.38),p(.36,0,.51),tint(c,.68+.18*k))
            quad(p(.26,k,.38),p(.71,.61*k,.77),p(.72,0,.84),p(.36,0,.51),tint(c,1+.19*k))
            tri(p(.71,.61*k,.77),p(.72,0,.84),p(1,0,1 if i%3 else .68),tint(c,1.17+.13*k))


def toco(x,y,r,h,dx=0):
    """Tronco antigo com raízes tabulares e sulcos que torcem com a casca."""
    n=23; ang=u(0,tau)
    esp=[u(.88,1.11) for _ in range(n)]
    cores=[tint(pick((0x583f32,0x34464a,0x455259,0x333942,0x50413e)),u(.85,1.13)) for i in range(n)]
    def perfil(i,k,d,t=0):
        a=tau*i/n+k*.53+ang
        q=d*r*esp[i]
        return (x+dx*k+q*cos(a)+.11*r*sin(8*k),y+.6*q*sin(a),h*k+t)
    shadow(x,y,.2,1.38*r,.73*r,.62)
    ant=[]
    for k,d in [(0,1.21),(.105,.93),(.26,.71),(.48,.68),(.69,.72),(.87,.71),(1,.89)]:
        cur=[perfil(i,k,d,u(-4,4)) for i in range(n)]
        if ant:
            for i in range(n):
                c=cores[i]
                if k<.4:c=mix(c,musgo,u(.04,.46))
                tri(ant[i-1],ant[i],cur[i],tint(c,.86))
                tri(ant[i-1],cur[i],cur[i-1],tint(c,1.08))
                if rng.random()<.76:
                    a,b=meio(ant[i],cur[i],.94),meio(ant[i-1],cur[i-1],.88)
                    tri(a,meio(a,b,.26),meio(cur[i],ant[i],.78),tint(c,1.31))
        ant=cur
    for i in range(n):tri(ant[i-1],ant[i],(x+dx,y,h+12),0x4f6562)
    for i in range(7):
        a=tau*i/7+ang
        def p(t,k):
            return x+r*t*cos(a)+dx*k,y+.6*r*t*sin(a),h*k
        v=[p(.54,.29),p(.84,.12),p(1.08,.056),p(u(1.38,1.75),.001)]
        for j in range(3):
            beam(v[j],v[j+1],r*(.33-.076*j),mix(raiz,musgo,u(.13,.43)),8,r*(.26-.077*j) if j!=2 else .67)


def luzinha(x,y,s=1):
    """Luminária de latão chumbada no caminho."""
    shadow(x,y,.19,s*11,s*5,.53)
    for z,r,w,h,c in [(0,8,6,4,ferro),(4,5,5,10,0x8f4c2d),(14,8,8,2,mel),
                       (16,5,6.5,9,0xffcf44),(25,9,4,4,0x814326),(29,4,2,4,cobre)]:
        cylinder(x,y,z*s,r*s,h*s,c,10,w*s)
    for t in (0,pi):
        beam((x+6*s*cos(t),y,16*s),(x+6*s*cos(t),y,25*s),s*.84,ferro,5)
    ball(x,y+3.31*s,20*s,3.41*s,1.8*s,4.7*s,0xffffdb,9,4)
    for i in range(8):
        a,b=x+u(-15,15)*s,y+u(-7,7)*s
        ponto((a,b,u(22,49)*s),s*u(.25,.89),pick((ouro,mel,0xffffbe)))
