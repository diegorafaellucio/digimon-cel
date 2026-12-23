"""YAKA13 · Salão de banquetes e peças de marcenaria da mansão."""
from fabrica6 import *
from math import ceil

rng=Random(51455)
u,pick=rng.uniform,rng.choice
marfim=0xf3dfac
ocre=0xc78c4f
nogueira=0x743c32
dourado=0xf5b44e
veludo=0x98203a
sombra=0x30263d
carvalho=0x945539
bronze=0xb47839
azul=0x46658e
renda=0xdec7a1
preto=0x070818


def vazio(w,h):
    quad((-5,-51,-44),(w+5,-51,-44),(w+5,h,-44),(-5,h,-44),0x030410)


def limite(t):
    return min(1.,max(0.,t))


def plano(a,b,c,d,w=1,h=1):
    # Coordenadas bilineares para os quadriláteros vistos na câmera original.
    def p(x,y,z):
        i,j=x/w,y/h
        return (*meio(meio(a,b,i),meio(d,c,i),j),z)
    return p


def piso(a,b,c,d,n,luz=lambda x,y:1.,cor=carvalho):
    p=plano(a,b,c,d,n,100)
    placa(p,0,0,n,100,sombra,-1)
    for i in range(n):
        tom=tint(cor,u(.83,1.2))
        y=0
        while y<100:
            f=min(100-y,u(19,49))
            luz0=luz(*p(i+.5,y+f*.5,0)[:2])
            cor0=tint(tom,u(.93,1.07)*luz0)
            placa(p,i+.016,y+.14,.972,f-.14,cor0,0)
            placa(p,i+.02,y+.14,.05,f-.14,tint(cor0,1.23),.09)
            for _ in range(17):
                x,t=i+u(.06,.94),y+u(.02,.81)*f
                tri(p(x,t,.11),p(x+u(-.036,.031),t+f*u(.04,.18),.12),
                    p(x+u(.02,.09),t+.42,.12),tint(cor0,u(.69,1.31)))
            if f>4:
                for v in (.18,.82):
                    placa(p,i+v,y+.6,.056,.26,sombra,.21)
            y+=f


def face(a,b,dx=0):
    vx,vy=b[0]-a[0],b[1]-a[1]
    largura=hypot(vx,vy/.60)
    def p(x,y,z=0):
        return (a[0]+vx*x/largura+dx*y-vy*z/(.60*largura),a[1]+(vy*x+.6*vx*z)/largura,y)
    return p,largura


def ornamento(p,x,y,r,c,z):
    # Flor-de-lis vazada, losango e folhas de acanto em relevo.
    def v(i,j):return p(x+i*r,y+j*r,z)
    quad(v(0,-1),v(.27,0),v(0,1.18),v(-.27,0),c)
    for s in (-1,1):
        quad(v(0,-.49),v(.79*s,.02),v(s,.64),v(.35*s,.33),c)
        tri(v(.58*s,-.54),v(.24*s,-.49),v(.53*s,-.91),c)
    quad(v(-.58,-.2),v(.58,-.2),v(.52,-.37),v(-.52,-.37),c)


def painel(p,x,y,w,h,c,d=0):
    metal(p,x,y,w,h,d,c,3)
    metal(p,x+4,y+4,w-8,h-8,d+1.39,tint(c,.62),1.75)
    placa(p,x+5.5,y+5.5,w-11,h-11,tint(c,.97),d+2.35)
    if w>22:ornamento(p,x+w*.5,y+h*.5,min(w*.32,h*.31),mix(c,marfim,.62),d+2.56)


def parede(a,b,h,c=marfim,dx=0,nobre=False,abre=(),fim=None):
    base,w=face(a,b,dx)
    def p(x,y,z=0):
        k=y if fim is None or y<150 else y+(fim-h)*(y-150)*x/((h-150)*w)
        return base(x,k,z)
    # Textura do reboco e faixas de seda nas salas nobres.
    placa(p,0,-2,w,h+2,c,-1)
    n=max(1,round(w/(11 if nobre else 25)))
    for i in range(n):
        x=i*w/n
        cor=tint(c,u(.94,1.01))
        for j in range(9):
            l=j*h/9
            t=.77+.23*sin(.21+j*pi/9)
            placa(p,x,l,w/n,h/9,tint(cor,t),-.81)
        if nobre:
            placa(p,x+1,0,.72,h,tint(cor,1.18),-.73)
            for j in range(int(h/31)):
                ornamento(p,x+w/n*.5,j*31+21,2.61,tint(cor,1.24),-.68)
        else:
            for _ in range(26):
                v,m=x+u(.07,.89)*w/n,u(.07,.96)*h
                tri(p(v,m,-.68),p(v+2,m+u(1,13),-.68),p(v+u(1,5),m+1,-.68),tint(cor,u(.8,1.01)))
    if nobre:
        nc=max(round(w/50),1)
        placa(p,0,0,w,84,nogueira,-.55)
        for i in range(nc):
            painel(p,i*w/nc,3,w/nc,76,azul if c==azul else carvalho)
    for j,r,c0 in [(0,6,nogueira),(5,2,ocre),(34 if not nobre else 79,13,carvalho),
                   (48 if not nobre else 92,2,dourado),(h-10,10,nogueira),(h-14,4,ocre)]:
        casco(p,0,j,w,r,-1,4,c0)
    for x,r,s,arco in abre:
        porta(p,x,r,s,arco)
    return p,w


def porta(p,x,w,h,arco=False):
    # A soleira permanece baixa inclusive nas portas ativadas por script.
    placa(p,x,0,w,h,preto,4.4)
    for i,k in [(0,sombra),(4,0x251c2c),(8,0x100f21)]:
        placa(p,x+i,1,w-i*2,h-i,k,4.55+i*.07)
    for i in [x-7,x+w]:
        casco(p,i,0,7,h+8,3,6,nogueira)
        metal(p,i+.25,1,6.5,h+7,9,carvalho,1.35)
        placa(p,i+1,1,1.17,h+4,ocre,9.79)
        for j in [3,h-3]:casco(p,i-1,j,9,4,8,4,bronze)
    casco(p,x-8,h,w+16,9,3,7,nogueira)
    metal(p,x-9,h+1,w+18,9,10,ocre,2)
    if arco:
        for i in range(20):
            t,v=pi*i/20,pi*(i+1)/20
            f=lambda a,r,z:p(x+w*.5+cos(a)*r,h+10+sin(a)*r,z)
            tri(f(t,0,4),f(t,w*.5,4),f(v,w*.5,4),tint(carvalho,u(.87,1.09)))
            quad(f(t,w*.5,7),f(t,w*.5+8,7),f(v,w*.5+8,7),f(v,w*.5,7),tint(ocre,u(.9,1.1)))
        ornamento(p,x+w*.5,h+w*.31,7,dourado,8)


def barril(x,y,r,h,z=0):
    shadow(x,y,z+.12,r*1.25,r*.85,.52)
    def p(a,k,b=1):
        d=r*(.82+.18*sin(pi*k))*b
        return x+cos(a)*d,y+sin(a)*.6*d,z+k*h
    for i in range(21):
        a=i*tau/21;b=(i+1)*tau/21
        c=tint(carvalho,u(.81,1.21))
        for k,j in [(0,.21),(.21,.53),(.53,.78),(.78,1)]:
            quad(p(a,k),p(b,k),p(b,j),p(a,j),c)
        for k in (.035,.24,.72,.94):
            quad(p(a,k,1.04),p(b,k,1.04),p(b,k+.058,1.04),p(a,k+.058,1.04),ferro)
            if i%4==1:ponto(p(a,k+.023,1.1),.84,zinco)
        tri((x,y,z+h),p(a,1),p(b,1),0xa67847)
    ring(x,y,z+h,r*.81,1.53,grafite)
    cylinder(x+.31*r,y,z+h,.104*r,1,nogueira,8)


def castical(x,y,z,s=1,n=3):
    def q(a,b,h):return x+a*s,y+.60*b*s,z+h*s
    for h,r,k,b,c in [(0,10,4,5,ferro),(4,5,4,2,bronze),(8,2,18,1.4,nogueira),
                      (22,4,4,1.8,dourado),(25,1.6,23,2,bronze)]:
        cylinder(*q(0,0,h),r*s,k*s,c,10,b*s)
    for i in range(n):
        a=tau*i/n+.19
        t=cos(a)*15;v=sin(a)*15
        cabo([q(0,0,23),q(t*.73,v*.73,26),q(t,v,32),q(t,v,42)],s*1.15,bronze,7)
        cylinder(*q(t,v,40),2*s,s*4,dourado,9,4.32*s)
        ball(*q(t,v,48),s*4.2,s*2.7,s*6,0xffdf88,10,6)
        ball(*q(t-.41,v+1,50),s*3.88,s*2.6,s*4.9,0xfffdeb,10,5)


def arandela(x,y,h,s=1):
    shadow(x,y,.23,19*s,8*s,.55)
    cylinder(x,y,0,2.38*s,h,bronze,10,1.53*s)
    for k in (-1,1):
        cabo([(x,y,18*s),(x+k*11*s,y,8*s),(x+k*14*s,y,1)],1.7*s,nogueira)
        ponto((x+k*14*s,y,3),3*s,dourado)
    for z in (8,h*.44,h*.87):ponto((x,y,z),4.7*s,bronze)
    castical(x,y,h,s,3)


def lareira(p,x,w,h):
    placa(p,x,0,w,h,0x100f1d,6)
    for i in [x-5,x+w-7]:
        casco(p,i,0,12,h,5,16,zinco)
        metal(p,i,0,12,h,21,0xd0c7b2,2.71)
        for j in [0,h-9]:casco(p,i-2,j,16,9,5,19,0x736b64)
    for j,c,k in [(h,zinco,9),(h+7,renda,4)]:
        casco(p,x-8,j,w+16,k,4,22,c)
    casco(p,x-11,0,w+22,3,4,38,0x8c7967)
    for i in range(10):
        a=x+12+(w-25)*i/9
        beam(p(a,3,17),p(a,11,17),1.11,ferro)
    beam(p(x+9,9,17),p(x+w-9,9,17),1.7,grafite)


def tapete(a,b,c,d):
    p=plano(a,b,c,d,160,220)
    for i,cor in enumerate([sombra,veludo,bronze,0x4c1732,0x9b3040,0x66233e,
                            marfim,0x312239,0x903837]):
        k=[0,1,3,4,6,13,14,15,17][i]
        placa(p,k,k,160-2*k,220-2*k,cor,.38+.04*i)
    for i in range(16):
        for x in [9,151]:
            ornamento(p,x,12+i*13,3.7,ocre,1)
    for i in range(10):
        for y in [9,211]:
            ornamento(p,20+i*13,y,3.8,ocre,1)
    for i,(k,c0) in enumerate([(1,sombra),(.92,dourado),(.88,veludo),(.72,ocre),(.63,0xde9e59)]):
        a,b=65*k,86*k
        quad(p(80-a,110,1+.04*i),p(80,110-b,1+.04*i),p(80+a,110,1+.04*i),p(80,110+b,1+.04*i),c0)
    for x in (37,123):
        for y in (44,176):
            ornamento(p,x,y,17,0x482437,1.32)
            ornamento(p,x,y,10,bronze,1.37)
    ornamento(p,80,110,19,0x7e2937,1.51)
    for i in range(16):
        a=tau*i/16
        ornamento(p,80+27*cos(a),110+37*sin(a),3.4,veludo,1.53)


def moldura(p):
    x,h=109,67
    for i,c in enumerate([nogueira,dourado,bronze,0xf2cc7b,ferro]):
        metal(p,x+i*1.8,h+i*2,61-i*3.6,76-i*4,6+i*1.3,c,1.41)
    for i in range(13):
        k=i/12
        placa(p,x+8,h+8+i*4.51,45,4.6,mix(0xe49746,0x537b9c,k),12.1)
    for k in range(16):
        t,v=tau*k/16,tau*(k+1)/16
        tri(p(143,111,13),p(143+6*cos(t),111+6*sin(t),13),p(143+6*cos(v),111+6*sin(v),13),marfim)
    for i in range(4):
        k=120+i*11
        tri(p(k-3,74,14),p(k+12,74,14),p(k+8,99+5*sin(i*4),14),tint(0x254453,.64+i*.18))
    for k in (132,147):
        beam(p(k,78,15),p(k,112,15),1,nogueira,6)
        for h in (88,96,104):
            tri(p(k-6,h,16),p(k+6,h,16),p(k,h+11,16),0x163f42)
    ornamento(p,139,152,10,dourado,12)


def cadeira(x,y,w,ang):
    def p(i,h,j):
        return (x+i*cos(ang)-j*sin(ang),y+.6*(i*sin(ang)+j*cos(ang)),h)
    r=w*.5
    shadow(x,y,.21,w,w*.48,.4)
    casco(p,-r,23,w,4,-r,w,nogueira)
    casco(p,-r,27,w,3,-r,w,veludo)
    for k in [-1,1]:
        for j in [-1,1]:
            beam(p(k*r,1,j*r),p(k*r,52 if j==-1 else 24,j*r),1.39,nogueira)
        ponto(p(k*r,53,-r),2,bronze)
    metal(p,-r,32,w,19,-r,veludo,2)
    ornamento(p,0,42,4,dourado,-r+2)
    beam(p(-r,52,-r),p(r,52,-r),1.65,bronze)


def jantar():
    vazio(640,768)
    piso((4,284),(244,231),(636,469),(270,696),31,lambda x,y:.86+.19*cos(.026*x))
    tapete((94,327),(242,299),(496,444),(278,548))
    p,w=parede((6,283),(243,240),222,azul,-.033,True,[(33,57,97,False)])
    lareira(p,97,86,47)
    moldura(p)
    parede((243,240),(632,451),222,azul,-.033,True,[(49,78,122,False),(351,136,141,False)],398)
    for x,y,h in ((236,244,224),(617,456,397)):
        cylinder(x,y,0,6,h,nogueira,10,5)
        for k in (0,6,68,h-12):cylinder(x,y,k,9,4,bronze,10)
    # Mesa trapezoidal com filete de latão, saia de nogueira e mármore claro.
    plano_mesa=plano((184,355),(252,338),(388,432),(305,459),90,180)
    def p(i,j,z):return plano_mesa(i,j,z*.76)
    for i,j in ((6,6),(84,6),(84,174),(6,174)):
        x,y,_=p(i,j,0)
        cylinder(x,y,1,3,32,nogueira,9,5)
        for k in [4,23,29]:ring(x,y,k,4,.92,bronze,12)
    for z,h,c in [(35,9,nogueira),(42,3,bronze),(45,3,marfim)]:
        for a,b in [((0,0),(90,0)),((90,0),(90,180)),((90,180),(0,180)),((0,180),(0,0))]:
            quad(p(*a,z),p(*b,z),p(*b,z+h),p(*a,z+h),c)
    placa(p,0,0,90,180,dourado,48)
    placa(p,2,2,86,176,marfim,48.12)
    for i in range(480):
        x,y=u(4,79),u(3,171)
        tri(p(x,y,48.15),p(x+u(2,8),y+u(-1,3),48.15),p(x+.7,y+1.12,48.16),pick((0xf5d89f,0xdcc69f,0xfbe6c1)))
    for i in range(3):
        castical(*p(44,54+50*i,48.21),.67+.13*i,4)
    for x,y in [(352,310),(388,330),(420,348)]:cadeira(x,y,19,.76)
    for x,y in [(106,405),(123,431)]:cadeira(x,y,18,-1.94)
    for x,y,h,k in [(231,251,48,.64),(584,463,72,1.06),(282,673,67,1.02)]:
        arandela(x,y,h,k)
    salvar("mansao13",640,768)


if __name__=="__main__":
    jantar()
