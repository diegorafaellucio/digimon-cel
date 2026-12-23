"""SAIB01 · Laboratório secreto. Rodar com python -B pc/lab1.py."""
from mansao13 import *

aco=0x657586
lata=0x859198
sombra_azul=0x24314b
piso_cor=0x635f68
mostarda=0xd7a044
rubi=0xcb3352


def chapa(p,x,y,w,h,c,z,b=5):
    # Painel recortado. As juntas têm cunha chanfrada e um fio de luz.
    pts=[(x,y+b),(x+b,y),(x+w-b,y),(x+w,y+b),(x+w,y+h-b),(x+w-b,y+h),(x+b,y+h),(x,y+h-b)]
    for i,a in enumerate(pts):
        j=pts[i-1]
        def v(k,r):
            return p(*meio(k,(x+w*.5,y+h*.5),r),z-r)
        tri(p(x+w/2,y+h/2,z-.07),v(a,.07),v(j,.07),c)
        quad(v(a,0),v(a,.07),v(j,.07),v(j,0),tint(c,1.25 if i in (1,2,3) else .66))


def pavimento(p,n,m,luz=lambda x,y:1,c=lata):
    placa(p,0,0,n*100,m*100,ferro,-1)
    for i in range(n):
        for j in range(m):
            x,y=100*i,100*j
            cor=tint(c,u(.89,1.07)*luz(*p(x+50,y+50,0)[:2]))
            chapa(p,x+.3,y+.3,99,99,tint(cor,.88),.14,3.2)
            g=pick((16,22,41))
            chapa(p,x+g,y+3,96-g,82,cor,.45,10)
            chapa(p,x+3,y+4,g-5,80,tint(cor,1.13),.45,5)
            chapa(p,x+2,y+87,79,11,tint(cor,.74),.58,2)
            for v in (x+87,x+94):
                porca(*p(v,y+93,.56),1.35)
            modo=(i+j*2)%5
            if modo==0:
                for k in range(6):
                    placa(p,x+g+7,y+47+4*k,33,2.7,ferro,.77)
                    placa(p,x+g+7,y+47+4*k,33,.8,zinco,.81)
                placa(p,x+g+7,y+38,9,2,mel,.79)
            elif modo==1:
                chapa(p,x+g+7,y+35,41,38,tint(cor,.75),.74,6)
                chapa(p,x+g+8,y+36,39,36,cor,.93,5)
                for m0 in (x+g+14,x+g+42):porca(*p(m0,y+45,1.21),1.5)
            elif modo==2:
                placa(p,x+5,y+21,g-9,43,mix(cor,mostarda,.36),.79)
            elif modo==3:
                for t in (0,5,10):
                    quad(p(x+g+7+t,y+14,.73),p(x+g+9+t,y+14,.73),
                         p(x+g+14+t,y+22,.73),p(x+g+12+t,y+22,.73),cromo)
            for _ in range(8):
                m1,m2=x+u(7,88),y+u(7,91)
                tri(p(m1,m2,.91),p(m1+1,m2+.96,.91),p(m1+u(1,10),m2+u(1,5),.91),
                    tint(cor,u(.71,1.31)))


def faixa(p,x,y,w,h,z):
    placa(p,x,y,w,h,breu,z)
    for i in range(0,int(w)-10,14):
        quad(p(x+i,y,z+.1),p(x+i+7,y,z+.1),p(x+i+13,y+h,z+.1),
             p(x+i+6,y+h,z+.1),ouro)


def dial(x,y,r,a):
    shadow(x,y,1.31,r+5,r*.75,.57)
    cylinder(x,y,.5,r,2.2,0x793c49,18,r*.82)
    ring(x,y,2.9,r*.80,1.44,grafite,24)
    cylinder(x,y,2.74,r*.68,.51,0x394857,24)
    for j in range(22):
        k=a+tau*j/22
        def f(q,h):return (x+cos(k)*r*q,y+sin(k)*r*q*.61,h)
        beam(f(.59 if j%2 else .52,3.45),f(.63,3.45),.57,mel if 11<j<16 else cromo,4)
    beam((x,y,3.51),(x+cos(a)*r*.54,y+sin(a)*r*.33,3.51),1.3,0xff7651,6)
    cylinder(x,y,3.4,3,1,cobre,10)


def focos(p,x,y,w,h,z):
    for dx,k,c in [(0,0,ferro),(3,4,zinco),(6,6,menta),(8,8,gelo)]:
        metal(p,x+dx,y+k,w-dx*2,h-k*2,z+dx*.6,c,2.6)


def massa(a,b,c,d,n,m):
    # Nódulos de tecido crescidos entre cabos. O lume segue os filamentos.
    p=plano(a,b,c,d,n,m)
    placa(p,0,0,n,m,0x52293f,-4)
    for i in range(n):
        for j in range(m):
            x,y,z=p(i+u(.1,.78),j+u(.12,.93),u(-2,5))
            r=u(6,18)
            cor=pick((0xb45764,0xd6847b,0x903453,0x914054,0xb76473))
            ball(x,y,z,r,r*.72,r*.74,cor,7,4)
            if u(0,1)<.63:ball(x-r*.17,y-r*.28,z+r*.58,r*.31,r*.22,r*.12,mix(cor,0xffdfaa,.45),6,3)
    for _ in range(max(6,n*m//5)):
        a,b=u(.1,n-.3),u(.1,m-.3)
        l,t=u(-1,1),u(-1,1)
        prev=None
        for k in range(7):
            x,y,z=p(a,b,6+3.2*sin(k*.8))
            if prev:beam(prev,(x,y,z),u(.4,1.13),0xffb8a7,4)
            prev=(x,y,z)
            a=min(n,max(0,a+l*.4+u(-.2,.2)))
            b=min(m,max(0,b+t*.4+u(-.15,.15)))


def capsula(x,y,r,h,c):
    tubo(x,y,0,r*.98,h,ferro)
    for a,b,d in [(0,7,r*1.04),(9,6,r*1.01),(19,12,r*1.03),(h*.88,9,r*1.02)]:
        tubo(x,y,a,d,b,0x63536a)
        ring(x,y,a+b,d,1.24,bronze,28)
    def p(t,k,s=1):
        return x+r*cos(t)*s,y+r*.6*sin(t)*s,k
    for j in range(40):
        t=j*tau/40
        v=(j+1)*tau/40
        f=.55+.1*sin(4*t)+.45*max(0,cos(t-1.91))**15
        for k in range(8):
            a=36+(h-46)*k/8;b=a+(h-46)/8
            cor=mix(0x22595b,c,limite(f*(.60+.39*sin(pi*k/8))))
            quad(p(t,a),p(v,a),p(v,b),p(t,b),cor)
        if j%5==0:
            beam(p(t,18,1.07),p(t,41,1.045),r*.11,ferro,6,r*.061)
            beam(p(t,42,1.045),p(t,107,1.02),1.1,tinta)
    for _ in range(89):
        t=u(.13,3.08);a=u(43,h*.92)
        s=u(.01,.08)
        ball(*p(t,a,1.02),r*s,r*s*.75,r*s,mix(c,gelo,u(.07,.68)),6,4)


def duto(a,b,r,cor,n):
    beam(a,b,r,cor,14)
    for i in range(n):
        t=i/n
        flange(meio(a,b,t),meio(a,b,t+.26/n),r,tint(cor,.73))
    v=(a[0]-.31*r,a[1]-.1*r,a[2]+.93*r)
    w=(b[0]-.31*r,b[1]-.1*r,b[2]+.93*r)
    beam(v,w,.06*r,mix(cor,cromo,.31),6)


def tripas(x,y,h,s):
    tubo(x,y,h,21*s,92,ferro)
    for i in range(6):
        c=[rubi,cobre,veludo,nogueira,0xb67b76,tinta][i]
        a=x+u(-16,16)*s
        cabo([(a,y,h+4),(a+u(-9,9),y+8,h*.57),
              (a+u(-15,15),y+12,h*.21),(a+u(-29,12),y+17,2)],u(1,3)*s,c,6)
    for k in range(3):ring(x,y,h+k*9,21*s,2.6,grafite)


def corredor():
    vazio(768,640)
    # Gatilhos 110 e 111 na diagonal longa. O 81 atravessa a faixa central
    # entre as passarelas; a travessa é embutida no piso para mantê-lo livre.
    p=plano((512,-79),(818,-2),(81,806),(-220,623),300,1000)
    pavimento(p,3,10,lambda x,y:.9+.13*sin((x-y)*.02),0x767682)
    ala=plano((380,407),(561,217),(819,408),(638,546),400,300)
    def q(x,y,z):return ala(x,y,z-2.85)
    pavimento(q,4,3,lambda x,y:.91+.09*cos(y*.05),0x756876)
    # Isolantes da plataforma nordeste.
    p=plano((436,428),(573,263),(598,287),(458,446),208,36)
    for k,col in [(0,tinta),(3,lata),(5,ferro),(11,sombra_azul),(14,ocre),(15,ouro)]:
        placa(p,0,k,208,36-2*k,col,1.28+k*.066)
    for j in range(5):
        faixa(p,42*j,4,40,6,2.33)
        for a in (1,33):porca(*p(42*j+13,a,1.71),2.3)
    for x,y,a in [(252,218,.34),(366,146,4.6),(466,103,2.08)]:
        dial(x,y,34,a)
    ring(506,255,1.5,19,1.96,zinco,22)
    ring(457,350,1.6,11,1.01,tinta,17)
    massa((0,-4),(102,-4),(227,196),(0,250),9,18)
    massa((4,237),(202,157),(89,358),(0,385),9,13)
    massa((298,-6),(458,-4),(398,80),(288,164),8,10)
    massa((739,4),(777,-2),(772,359),(569,169),11,21)
    massa((568,173),(774,303),(769,363),(594,263),11,7)
    massa((711,508),(768,432),(771,596),(522,570),10,9)
    # Cubas de contenção e hastes de sustentação.
    capsula(216,79,113,188,0xcbffaf)
    capsula(766,92,51,192,0xb5f7ff)
    for x,y in [(156,174),(279,137),(328,78),(743,136),(771,148)]:
        duto((x,y,0),(x+10,y+4,97),13,grafite,4)
    for x,y,h in [(13,271,321),(64,105,298),(347,71,248),(726,160,211)]:
        duto((x,y,0),(x+4,y,h),19,ferro,7)
    tripas(412,29,53,.86)
    tripas(31,414,54,1.37)
    duto((232,137,19),(173,232,2),14,grafite,4)
    duto((346,538,22),(481,467,12),14,grafite,5)
    duto((365,543,16),(508,498,19),12,ferro,5)
    for i in range(4):
        a=(236+8*i,113,29)
        cabo([a,(239+8*i,142,23),(234+7*i,161,13),(243+6*i,178,3)],
             2.58,[tinta,rubi,ferro,cobre][i])
    duto((342,501,11),(409,696,68),34,ferro,7)
    duto((291,553,27),(253,708,70),24,0x9e7747,4)
    duto((424,518,27),(800,697,58),32,ferro,9)
    duto((453,488,10),(815,678,46),23,grafite,11)
    duto((788,598,65),(545,687,32),32,tinta,5)
    duto((23,430,23),(-33,536,48),26,grafite,6)
    duto((603,191,32),(649,278,26),17,veludo,3)
    salvar("lab1",768,640)


if __name__=="__main__":
    corredor()
