"""STIC01, Entrada do Pântano. Gerar com python -B pc/pantano1.py.

O lago raso é o caminho dos personagens. Ondulações e plantas baixas
ficam no próprio plano da água, com os objetos elevados nas margens.
"""
from mata4a import (inicio,rng,u,pick,pi,tau,cos,sin,hypot,mix,agua,campo,
                    entre,quintal,p,flowers,bush,
                    aco,estanho,ferro,ouro,bronze,mel,aceso,menta,
                    pedra,salvar,tri,quad,beam,ring,cylinder,shadow,ball,tint)
from antigo0 import samambaia
from sucata1 import retalho,maquina
import sucata1

fundo,cedro=0x143d48,0x8e633d
acoite,ocre,cobre=0x345766,0xefac48,0xb2733b
perola,oleo,cinza=0xd2ebe5,0x1c2637,0x8d9b95


def inicio_mapa(n):
    inicio(n)
    sucata1.rng.seed(400+n)


def ondas(x,y,z,r,cor=0x9edeb1):
    for j in range(3):
        a=u(-.15,.15)+j*.9
        q=u(1.2,2.92)
        for i in range(18):
            def v(t):
                k=a+t*q/18
                return p(x+r*cos(k),y+r*.37*sin(k),z)
            beam(v(i),v(i+1),.24+.5*sin(pi*i/18),cor,4)
        r*=1.19


def taboa(x,y,s,alta=True):
    # As folhas do miolo do lago tombam para trás, sem ocultar atores.
    for j in range(17):
        a=x+s*u(-12,12); b=y+s*u(-8,8)
        w=u(.87,2.18)*s
        h=u(11,43)*s
        q=u(-11,11)*s
        c=pick([0x43815b,0x477243,0x84b348,0x578247,0x96b64a,0x385f3b])
        def v(t,d):
            return p(a+q*t*t+d,b-.8*h*t,-3+(h*t if alta else 4.2*t)+.36*d)
        tri(v(0,-w),v(0,w),v(.6,0),tint(c,.74))
        for d in (-w,w):
            tri(v(0,d),v(.6,0),v(.64,d*.68),c)
            tri(v(.64,d*.68),v(.6,0),v(1,0),tint(c,1.17 if d<0 else 1.32))
        if j%4==0 and alta:
            beam(v(.61,0),v(1,0),1.24*s,cedro,8)
            ball(*v(.97,0),1.27*s,.75*s,2*s,ocre,8,4)
    if s>.8:ondas(x,y,-1.8,17*s)


def folha(x,y,r,z,flor=False):
    fase=u(-.66,.66)
    n=28
    c=pick([0x64ad44,0x6b9b36,0x87ba43,0x449650])
    def v(i,t,h):
        a=fase+tau*i/(n+1.6)
        k=r*t*(1+.026*sin(a*9)+.016*cos(16*a))
        return (x+k*cos(a),y+.62*k*sin(a),z+h+.46*sin(a*4)*t)
    for j in range(n):
        tri((x,y,z),v(j,.88,.96),v(j+1,.88,.96),tint(c,.94+.087*cos(j*.81)))
        quad(v(j,.88,.96),v(j+1,.88,.96),v(j+1,1,1.4),v(j,1,1.4),tint(c,1.23))
        if j%3==0:tri(v(0,0,.08),v(j,.68,1.04),v(j+.38,.68,1.02),tint(c,1.42))
    if r>12:
        for j in range(7):
            w=u(.52,1.49)
            ball(*v(u(1,n),u(.1,.76),1.21),w,.6*w,w,0xb3ebbd,8,4)
    if not flor:return
    for j in range(18):
        a=j*tau/9+.43*(j//9); k=(1 if j<9 else .67)*r*.52
        h=(1 if j<9 else 2.16)*k*.62
        def q(t,d,b):
            return (x+k*(t*cos(a)-d*sin(a)),y+.6*k*(t*sin(a)+d*cos(a)),z+b*h+1)
        cor=0xf894a8 if j<9 else 0xffefe0
        for d in (-.36,.36):
            tri(q(0,0,0),q(.58,d,.29),q(.77,0,.23),tint(cor,.93))
            tri(q(.77,0,.23),q(.58,d,.29),q(1,0,.89),cor)
    ball(x,y,z+5,4,2.3,3,mel,10,6)


def brejo(w,h,portas):
    def cor(x,y):
        q=.47+.19*sin(.012*x+.019*y+.85*sin(.038*y))+.133*cos(.026*x-.021*y)
        q+=.105*sin(.037*x+.042*y+.81*sin(.24*y))
        d=max(max(0,1-hypot((x-a)/r,(y-b)/r)) for a,b,r in portas)
        return mix(mix(0x17515a,0x489479,q),0xa7bb5e,.18*q+.47*d)
    # Uma superfície contínua de reflexos, com feixes de luz e plâncton.
    agua(w,h,-5,cor)
    for k in range(140):
        x,y=u(0,w),u(0,h)
        r=u(6,28)
        for j in range(7):
            a,b=x+u(-r,r),y+u(-.67*r,.67*r)
            d=u(1.7,10.4)
            c=mix(cor(a,b),pick((fundo,menta,0x98d794)),u(.14,.41))
            tri(p(a,b,-2.82),p(a+d,b-.6,-2.82),p(a+.77*d,b+1,-2.82),c)
    for k in range(47):
        x,y=u(0,w),u(0,h)
        r=u(1.04,3.47)
        for j in range(3):
            a,b=x+u(-10,10),y+u(-9,9)
            if j==2:ondas(a,b,-2.51,r*1.43,mix(cor(x,y),perola,.39))
            for i in range(9):
                def q(t):return p(a+r*cos(t*tau/9),b+.44*r*sin(t*tau/9),-2)
                tri(q(i),q(i+1),p(a,b,-2),tint(cor(x,y),.61))
            tri(p(a-r,b,-1.7),p(a-r*.51,b-.42*r,-1.7),p(a+.1*r,b-.34*r,-1.7),menta)
    for _ in range(29):
        x,y=u(0,w),u(0,h)
        l=u(5,11)
        c=u(.4,1)
        for j in range(75):
            a,b=u(-4,4),u(-1.6,1.6)
            d=.24+.75*cos(.28*a)*cos(.7*b)
            t=l*d*.32
            cx=x+l*a; cy=y+l*(b-.16*a)
            co=mix(cor(cx,cy),pick((0xc6d85e,0x8eb452,0x1b573c)),u(.19,.67)*c)
            tri(p(cx-t,cy,-2.16),p(cx+t,cy+.27*t,-2.16),p(cx,cy+.91*t,-2.16),co)


def cabo(pontos,r,c):
    # Cordões e tubulações parcialmente imersos, remendos de fita.
    ps=[p(*pt) for pt in pontos]
    for j,(a,b) in enumerate(zip(ps,ps[1:])):
        beam(a,b,r,c,10)
        if j%4==2:beam(entre(a,b,.33),entre(a,b,.53),1.16*r,oleo,9)
    for v in ps[1:-1]:ball(*v,r,.6*r,r,c,9,5)


def raiz(a,b,r0,r1,c):
    # Tronco fossilizado cheio de sulcos e de líquen, fundido ao plugue.
    fases=[u(-.1,.13) for _ in range(19)]
    ant=None
    for i in range(28):
        t=i/27
        x,y,z=entre(a,b,t)
        r=r0*(1-t)+r1*t
        nova=[]
        for j in range(19):
            ang=tau*j/19+.1*sin(7*t)
            k=r*(1+fases[j]+u(-.06,.06))
            nova.append((x+cos(ang)*k*.16,y+cos(ang)*k*.59+5*sin(7*t),z+k*sin(ang)+r*.09*cos(t*18)))
        if ant:
            for j in range(19):
                l,d,q,g=ant[j-1],ant[j],nova[j],nova[j-1]
                co=tint(c,.86+fases[j]*1.62+.18*cos(4*j)+u(-.1,.15))
                if i>6 and j in (3,6,8,10,17) and rng.random()<.71:co=mix(co,0x84a145,.69)
                quad(l,d,q,g,co)
                tri(entre(l,g,u(0,.18)),entre(d,l,u(.47,.87)),entre(g,q,.34),tint(co,1.34))
        ant=nova


def plugue(x,y,s=1,extensao=1):
    # Dois contatos de latão perfurados, prensa-cabo e raiz encapada.
    # A posição de referência é o miolo do anel metálico.
    def v(d,j,h):
        if d < -39:d=-39+(d+39)*extensao
        return x+s*d,y+s*(j+.23*d),s*h
    for d in (-14,14):
        for i in range(14):
            def pt(k,t,z):
                a=pi*.5+pi*k/14
                return v(-83+t*cos(a),d+t*.63*sin(a),z)
            a,b=pt(i,13,3),pt(i+1,13,3)
            quad(a,b,pt(i+1,6,3),pt(i,6,3),ocre if i%3 else mel)
            quad(a,b,pt(i+1,13,-4),pt(i,13,-4),bronze)
            quad(pt(i,6,3),pt(i+1,6,3),pt(i+1,6,-4),pt(i,6,-4),oleo)
            tri(v(-83,d,-2),pt(i,6,-2),pt(i+1,6,-2),oleo)
        for j in range(6):
            def h(k,t,z):return v(-83+13*k,d+t,z)
            c=tint(mix(0xd8a457,bronze,.1*j),u(.84,1.11))
            for m in (-8,8):
                quad(h(j,m,3),h(j+1,m,3),h(j+1,m,-4),h(j,m,-4),bronze)
            quad(h(j,-8,3),h(j+1,-8,3),h(j+1,8,3),h(j,8,3),c)
            quad(h(j,-8,3.2),h(j+1,-8,3.2),h(j+1,-6,3.2),h(j,-6,3.2),mel)
            for _ in range(11):
                t,o=j+u(.01,.74),u(-6,6)
                tri(h(t,o,3.4),h(t+.3,o+.41,3.4),h(t+.09,o+1.74,3.4),pick((0x709768,0x98733d,0x8e4629)))
        ball(*v(-82,d,3.1),5.8*s,3.63*s,.24*s,0x493b2c)
    for d,j,r,t,c in [(-36,29,36,37,acoite),(-33,5,37,37,estanho),(-25,15,36.5,36.5,cinza),
                      (-11,6,37,37,ferro),(-6,34,38,28,aco),(-3,14,38,35,cinza),(22,8,31,31,cobre)]:
        beam(v(d,0,0),v(d+j,0,0),r*s,c,20,t*s)
    for j in range(14):
        a=tau*j/14
        beam(v(-37,17*cos(a),29*sin(a)),v(-39,17*cos(a),29*sin(a)),2.41*s,mel,6)
    raiz(v(23,0,0),v(241,34,4),s*27,s*34,0x9c9575)
    ondas(x-91*s,y-5*s,-2,21*s)
    for a,b in [(-23,23),(12,15),(58,44)]:
        for _ in range(4):
            folha(x+s*(a+u(-8,8)),y+s*(b+u(-8,8)),u(3,7)*s,-1)


def monte(x,y,s,n):
    # Peças mecânicas na borda. Silhueta de canos, aletas e volantes.
    for i in range(n):
        a=x+u(-77,67)*s; b=y+u(-40,51)*s
        r=u(14,44)*s
        z=u(0,27)*s
        co=pick([0x563833,0x3f4950,0x383441,0x5f4b40,0x3a5252])
        pedra(a,b,4,r,r*.78,r*.65,co)
        retalho(a,b-.8*z,z,r*.71)
    for j in range(7):
        a=x+u(-78,67)*s; b=y+u(-51,33)*s
        r=u(9,27)*s
        cylinder(a,b,7,r,27,ferro if j%2 else cedro,15)
        ring(a,b,23,r+1,2*s,aco,18)
        cylinder(a,b,34,r,1.67,acoite,12)
        cylinder(a,b,35,r*.66,1.8,oleo,12)
        ring(a,b,35,r*.87,2.8*s,bronze,16)
        if j%3==1:taboa(a,b,.71*s)
    for j in range(8):
        a,b=x+u(-53,55)*s,y+u(-29,38)*s
        d=u(12,58)*s
        cabo([(a,b,13),(a+d,b-35,39),(a+d+11,b-37,48)],u(1.1,3.8),pick([ferro,aco,bronze]))
    shadow(x,y,-1.62,91*s,56*s,.62)


def ponte():
    # Circuito de uma placa encalhada, usada como rampa na entrada 110.
    def v(i,j,z):return 389+332*i+56*j,482-113*i+103*j,z
    quad(v(0,0,0),v(1,0,0),v(1,1,0),v(0,1,0),0x426b41)
    for i in range(7):
        t=i/7
        quad(v(t,0,.31),v(t+.141,0,.31),v(t+.141,1,.31),v(t,1,.31),tint(0x557746,u(.84,1.19)))
        for j in range(4):
            a=u(.08,.84)
            tri(v(t+.03,a,.41),v(t+.13,a,.41),v(t+.08,a+.07,.41),0x67874a)
        for j in (.04,.95):
            cylinder(*v(t+.04,j,.52),2.1,1.5,ouro,7)
    for i in range(6):
        def t(j):return .08+.02*j
        pts=[v(.01,t(i),.58),v(.16,t(i),.58),v(.217,t(i)+.067,.58),v(.51,t(i)+.067,.58)]
        for a,b in zip(pts,pts[1:]):beam(a,b,.76,cobre,5)
    for i in range(15):
        for j in range(4):
            if i%4 in (1,2) and i<8:continue
            a,b=.013+i*.066,.26+.17*j
            for d,e,z,c in [(0,0,.7,ouro),(.003,.014,1,ferro),(.008,.028,1.31,acoite)]:
                quad(v(a+d,b+e,z),v(a+.063-d,b+e,z),v(a+.063-d,b+.16-e,z),v(a+d,b+.16-e,z),c)
            for l in range(4):
                k=a+.013+l*.011
                quad(v(k,b+.05,1.42),v(k+.006,b+.05,1.42),v(k+.006,b+.12,1.42),v(k,b+.12,1.42),estanho)
    for i in (1,5):
        for j in range(2):
            a,b=i*.066+.013,.26+j*.34
            quad(v(a,b,.64),v(a+.13,b,.64),v(a+.13,b+.33,.64),v(a,b+.33,.64),bronze)
            for l in range(11):
                for m in range(8):
                    d=a+.007+l*.01; e=b+.03+m*.035
                    c=pick([0x698790,0xbac2ab,0x58737a,0x7b9e9a])
                    quad(v(d,e,1),v(d+.009,e,1),v(d+.009,e+.03,1),v(d,e+.03,1),c)
    for j in (.02,.98):
        beam(v(0,j,.67),v(1,j,.67),1.08,ouro,6)


def entrada():
    inicio_mapa(138)
    brejo(768,640,[(472,479,347),(154,216,257),(551,98,164)])
    margem=[(286,699),(319,600),(344,573),(412,535),(583,458),(726,413),(806,316),(828,702)]
    campo(margem,lambda x,y:mix(quintal(x,y),0xe4c879,.35),-.39,pasto=lambda x,y:x<388 or x>751)
    ponte()
    # Raízes da margem norte e cabo abandonado entre as duas tomadas.
    raiz((362,-15,3),(592,20,4),8,27,0x7d836a)
    for x,y in [(402,22),(483,23),(543,26)]:
        cabo([(x,6,6),(x+9,y,7),(x-4,y+12,4)],3,0x35483b)
    for j in range(13):
        folha(u(381,537),u(17,47),u(3,9),-1)
    folha(412,53,24,-.8,True)
    folha(586,201,21,-.8,True)
    plugue(725,142,.91)
    plugue(734,190,.41)
    for x,y,c in [(738,205,0x78385c),(747,194,0xb09d43),(733,203,acoite)]:
        cabo([(x-81,y-3,3),(x-59,y-18,5),(x-38,y-14,6),(x-18,y+18,5),(x+22,y+52,7)],3.72,c)
    for i in range(25):
        x,y=u(629,754),u(198,233)
        folha(x,y,u(2.4,7),-1.43)
    # Ferro-velho à sombra de ervas e de uma pequena caldeira.
    terra=[(-42,73),(38,173),(86,328),(161,386),(221,451),(314,546),(365,674),(-42,681)]
    campo(terra,lambda x,y:mix(quintal(x,y),0x263d36,.57))
    for x,y,s,n in [(11,281,.62,16),(63,471,1.1,28),(143,500,.9,24),(84,609,1.48,25),(222,615,1.07,22)]:
        monte(x,y,s,n)
    maquina(85,424,34,75,56,0x804734)
    maquina(203,537,34,66,81,0x577070,False)
    for j in range(2):
        x,y=21+j*16,176+j*41
        a=(x-67,y+3,2); b=(x+8,y,20)
        beam(a,b,18,oleo,18)
        beam(b,(x+8,y+19,19),18,aco,17)
        beam((x+8,y+16,19),(x+8,y+21,19),21,ferro,16)
        beam((x+8,y+21,19),(x+8,y+22,19),15,oleo,16)
        ondas(x+8,y+22,-1.51,24)
    for x,y,s in [(64,303,.78),(42,228,.57),(199,443,.67),(136,410,.52),
                   (13,167,.57),(732,179,.47),(752,458,.56),(24,361,1.04)]:
        bush(x,y,s,.88)
        samambaia(x-6,y+9,s*1.4)
        taboa(x,y+8,.86*s)
    for x,y in [(163,255),(206,237),(232,222),(265,65),(302,72),(677,297),(658,288),(317,448)]:
        taboa(x,y,.81,False)
    for x,y in [(86,390),(194,453),(256,514),(262,544),(305,598),(753,459),(759,472)]:
        taboa(x,y,1.24)
    cabo([(86,337,-1),(150,334,-.87),(251,339,-1),(318,359,-.87),(374,388,-1.5)],1.1,0x9daf4b)
    cabo([(245,109,-2),(175,153,-2),(155,168,-2),(111,170,-2)],1.11,aco)
    # Botões de madressilva e trepadeiras invadem as carcaças caídas.
    for x,y,z in [(58,425,49),(116,440,48),(54,495,21),(172,544,64),
                  (218,611,47),(19,329,32),(36,173,20),(254,624,26)]:
        samambaia(x,y,1.01,z)
        for j in range(8):
            flowers(x+u(-12,12),y+u(-4,4),u(.82,1.28),pick((aceso,0xffb174,mel)),z)
    for x,y in [(721,258),(352,399),(200,277),(273,188),(146,122),(543,599)]:
        for j in range(5):
            x1=x+u(-11,11)
            y1=y+u(-9,9)
            if y>540:flowers(x1,y1,u(.85,1.26),aceso,0)
            else:folha(x1,y1,u(2.6,6.3),-.79)
    ondas(374,388,-2,6,0x91bb92)
    ondas(245,109,-2,9,0x91bb92)
    salvar("pantano1",768,640)


if __name__=="__main__":
    entrada()
