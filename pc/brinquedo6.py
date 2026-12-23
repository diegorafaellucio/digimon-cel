"""OMOC06 • Sala do Biplano. Gerar com python -B pc/brinquedo6.py."""
from math import sin, cos, tau, hypot, pi
from random import Random
from loja2 import scene, salvar, mix
from scene import quad, tri, box, beam, ball, ring, cylinder, shadow, tint

rng=Random(149)
u=rng.uniform
marinho,azul,cobalto,ceu=0x162455,0x2956b5,0x203586,0x72d6ef
branco,marfim,ouro,mel,coral=0xf6fdff,0xfff1c6,0xe79521,0xffda39,0xeb3542
verde,lima,menta=0x33a54d,0x9bd544,0x52e8bc


def p(x,y,z=0):
    return x,y+.8*z,z


def interp(a,b,t):
    return tuple(x+(y-x)*t for x,y in zip(a,b))


def faixa(a,b,c):
    for i in range(len(a)):
        quad(a[i-1],a[i],b[i],b[i-1],c)


def placa(a,b,c,d,cor,r=.034):
    """Bloco chanfrado. Vértices de cima para baixo no sentido horário."""
    def v(i,j):
        return interp(interp(a,b,i),interp(d,c,i),j)
    v1=[v(r/2,r),v(1-r/2,r),v(1-r/2,1-r),v(r/2,1-r)]
    quad(*v1,cor)
    v2=[a,b,c,d]
    for i,f in enumerate([1.17,1.29,.76,.52]):
        quad(v2[i-1],v2[i],v1[i],v1[i-1],tint(cor,f))


def blocos(a,b,c,d,n,m,cores):
    def v(i,j):
        return interp(interp(a,b,i/n),interp(d,c,i/n),j/m)
    for i in range(n):
        for j in range(m):
            cor=cores(i,j) if callable(cores) else cores
            placa(v(i,j),v(i+1,j),v(i+1,j+1),v(i,j+1),tint(cor,u(.972,1.025)))


def pino(x,y,rx,ry,h,z,cor,oco=False):
    """Pino de plástico injetado, maciço ou com encaixe circular."""
    n=14 if ry>=1.5 else 10
    a=[(rx*cos(tau*i/n),ry*sin(tau*i/n)) for i in range(n)]
    def borda(r,w):
        return [p(x+s*r,y+t*r-.8*w,z+w) for s,t in a]
    base,aro,tampa=borda(1,0),borda(1,h*.73),borda(.9,h)
    faixa(base,aro,tint(cor,.76))
    faixa(aro,tampa,tint(cor,1.12))
    if oco:
        faixa(tampa,borda(.63,h),cor)
        faixa(borda(.63,h),borda(.56,h*.24),tint(cor,.55))
    else:
        for i in range(n):
            tri(p(x,y-.8*h,z+h),tampa[i-1],tampa[i],tint(cor,1.06))
    a0=aro[int(n*.56)]
    tri(a0,tampa[int(n*.56)],tampa[int(n*.73)],mix(cor,branco,.61))


def piso(h,cols,linhas,cor,oco=False):
    # Perspectiva própria do MAP. O deslocamento entre os encaixes muda
    # continuamente conforme a distância da câmera.
    def v(i,j):
        x,y=h(i,j)
        return p(x,y,-1.15)
    for i in cols:
        for j in linhas:
            c=cor(i,j)
            if c is None:continue
            a,b,d=v(i,j),v(i+1,j),v(i,j+1)
            placa(a,b,v(i+1,j+1),d,c,.031 if i%4==0 else .013)
            x,y=h(i+.5,j+.5)
            rx=.345*(b[0]-a[0])
            ry=.35*max(.8,d[1]-a[1])
            pino(x,y,rx,ry,min(3.2,.93*ry+1.13),-1.14,c,oco)


def escada(a,b,dx,dy,n=10):
    # Frentes de degraus em azul cobalto e patamar em cada vão.
    def v(i,k,j):
        x,y=interp(a,b,i)
        return p(x+(dx+(i-.5)*11)*k/n,y+dy*k/n,.38*dy*(1-k/n)+j)
    for k in range(n):
        f=.37+.63*k/n
        placa(v(0,k,-4),v(1,k,-4),v(1,k+.69,0),v(0,k+.69,0),tint(cobalto,f))
        quad(v(0,k+.69,0),v(1,k+.69,0),v(1,k+1,-4),v(0,k+1,-4),tint(azul,f*1.05))
        for i in range(9):
            x,y,z=v((i+.5)/9,k+.77,0)
            pino(x,y-.8*z,2.48,1,1.16,z,tint(azul,f))


def palmeira(x,y,s,lado):
    def v(i,j,z=0):
        return p(x+i*s*lado,y-j*s,1.4+j*s*.48+z)
    for j in range(10):
        k=j*8
        beam(v(.0022*k*k,k),v(.0022*(k+8)**2,k+8),s*(7-j*.37),
            mix(0x855329,0xdfb238,j/10),9,s*(6.1-j*.39))
    for d,r,l,c in [(1,17,31,verde),(-1,25,38,0x22a658),(1,26,51,0x7dca36),(-1,16,20,lima)]:
        def folha(q,t):
            return v(14+d*q*r+t*4.7*sin(pi*q)**.6,78+61*q*(1-q)-l*q*q+1.5*t,4+t*.55)
        for i in range(10):
            for j in [-1,1]:
                quad(folha(i/10,0),folha((i+1)/10,0),folha((i+1)/10,j),folha(i/10,j),tint(c,1 if j<0 else .75))
    for i,j in [(-3,-3),(2,-4),(0,1)]:
        ball(*v(14+i,78+j,10),3*s,1.9*s,3.4*s,0x985029)


def quarto():
    box(256,99,-66,530,406,1,marinho)
    for a,b in [(0,86),(86,106),(193,214),(298,319),(406,426),(426,512)]:
        def vert(x,y):
            k=max(0,(86-min(x,512-x))/86)
            return p(x,y+k*31*(y-154)/71,(220-y)*.76-12)
        for j,k,c in [(88,131,0xb8e9fc),(131,207,0xb0deec),(207,217,mel),(217,226,azul)]:
            blocos(vert(a,j),vert(b,j),vert(b,k),vert(a,k),max(1,round((b-a)/23)),max(1,round((k-j)/11)),c)
    blocos(p(86,88,90),p(426,88,90),p(426,131,57),p(86,131,57),8,4,0xbdeafb)
    for x,w in [(107,85),(214,84),(320,85)]:
        quad(p(x,130,-32),p(x+w,130,-32),p(x+w,228,-32),p(x,228,-32),0x182144)
        escada((x+4,136),(x+w-4,136),0,90,10)
    # Cobertura translúcida, vigas e claraboias.
    blocos(p(0,42,69),p(512,42,69),p(428,89,87),p(84,89,87),8,5,0x86b4ca)
    for x in range(6):
        h=13+abs(x-2.5)*6
        blocos(p(12+x*81,h,108),p(93+x*81,h,108),p(93+x*81,45,119),p(12+x*81,45,119),1,2,0x4c728d)
    for i in range(8):
        beam(p(i*73,45,111),p(84+i*49,87,105),2.38,branco,5)
    for x,y,s in [(27,108,.65),(72,102,.48),(192,106,1.04),(294,113,.84),(434,137,.5),(477,107,.74)]:
        for dx,dy,r in [(-13,5,10),(9,3,14),(1,-5,13),(-9,-2,10)]:
            ball(*p(x+dx*s,y+dy*s,105),s*r,s*r*.51,s*r,branco,12,6)
    for a in [(20,238,1,1),(72,227,1,-1),(458,229,1.1,1)]:palmeira(*a)
    def h(i,j):
        t=j/20
        return 256+(i-20)*(10.68+7.5*t),226+14*t+19*t*t
    def cor(i,j):
        if abs(i-19.5)<4:return lima if i%2 else verde
        if 13<=i<27:return mel
        if 4<=j<15 and 8<abs(i-19.5)<14:return coral
        return verde
    piso(h,range(40),range(22),cor)


def biplano():
    # Avioneta de brinquedo suspensa por dois fios. As longarinas da
    # asa superior seguem as da inferior, com pontos de ancoragem comuns.
    def v(a,b,h):
        return p(253+a*.91-b*.59,83+a*.29+b*.55-h,129+b*.65+h*.24)
    for a in (-25,24):
        beam(v(a,2,19),p(250+a,30,120),.43,marinho,5)
    for h in [-11,17]:
        for k in range(12):
            j=k*7-42
            c=[ouro,verde,azul,azul,azul,azul,azul,azul,azul,azul,verde,ouro][k]
            def t(a,b,q):
                return v(a,b,h+q+.07*abs(a))
            quad(t(j,-15,1.5),t(j+7,-15,1.5),t(j+7,16,1.5),t(j,16,1.5),c)
            quad(t(j,16,1.5),t(j+7,16,1.5),t(j+7,16,-2),t(j,16,-2),tint(c,.69))
            beam(t(j,16,1),t(j+7,16,1),1.36,c,8)
        for a in [-42,42]:beam(t(a,-15,0),t(a,16,0),1.78,ouro,7)
    for a in (-34,-11,11,34):
        for b in (-10,13):
            beam(v(a,b,-10),v(a,b,19),1.03,marinho,7)
        beam(v(a,13,19),v(a,-10,-10),.64,coral)
    for b1,b2,r1,r2,c in [(-48,-10,3,11,coral),(-10,20,11,12,0xef6333),(20,25,12,11,ouro),(25,30,11,8,coral)]:
        beam(v(0,b1,1),v(0,b2,1),r1,c,18,r2)
    for d in [-1,1]:
        beam(v(0,-41,2),v(d*18,-41,3),4,coral,10,2)
        beam(v(0,29,1),v(22*d,29,6*d+1),2.5,marinho,8,1.4)
        beam(v(0,14,-6),v(9*d,14,-21),1.41,ouro)
        ball(*v(d*9,14,-20),4.6,3.3,5.5,marinho,13,8)
    beam(v(0,-43,2),v(0,-50,17),5.24,coral,8,2.5)
    ball(*v(0,33,1),5.1,2.9,4.9,mel,13,9)
    ball(*v(-1,34,2.5),1.8,1,1.5,marfim)
    for d in [-1,1]:
        for j in range(2):
            a=v(d*16,-9,4+j*11)
            for i in range(8):
                b=p(a[0]+d*8,a[1]-.8*a[2]+sin(i*.84)*4,a[2]-3)
                beam(a,b,1.8 if j==1 else 1.29,coral,6)
                a=b


if __name__=="__main__":
    quarto()
    biplano()
    salvar("brinquedo6",512,256)
