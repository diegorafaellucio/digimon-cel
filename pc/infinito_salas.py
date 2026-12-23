"""Monte Infinito. Poço de dados e dois tipos de teletransportador.

Os cantos dos portais seguem os quadrados de 8x8 células de MGEN.
Z do tampo é zero. A gaiola e o funil de chegada ficam sob o piso.
"""
from math import pi, tau, cos, sin, hypot
from random import Random
from loja2 import mix, tint, quad, tri


def projetar(x,y,h):
    return x,y+.8*h,h


def fio(a,b,esp,c):
    x,y,z=a
    u,v,w=b
    dx,dy=u-x,v-y-.8*(w-z)
    d=hypot(dx,dy)
    if d<.0001:return
    i,j=dy*esp/d/2,-dx*esp/d/2
    quad((x-i,y-j,z),(x+i,y+j,z),(u+i,v+j,w),(u-i,v-j,w),c)


def fundo(w,h,variante=11):
    """Tambor em perspectiva com caracteres gravados e trilhas condutoras."""
    rng=Random(123700+variante)
    u=rng.uniform
    meio=w*(.5+.12*sin(variante*2.42))
    # O eixo do poço está abaixo da câmera. Os anéis ficam menores à
    # medida que descemos. O papel de fundo cobre também as quinas.
    for i in range(26):
        a,b=i*h/26,(i+1)*h/26
        cor=mix(0x041625,0x05020f,(i/25)**.7)
        quad(projetar(-1,a,-710),projetar(w+1,a,-710),
             projetar(w+1,b,-710),projetar(-1,b,-710),cor)
    def ponto(i,t,d=0):
        s=i/106
        r=(1-.29*t+.055*t*t)
        x=meio+w*r*sin(s*1.64)*.94
        y=h*(-.22+t*1.68+.31*(1-cos(s*1.64))*r)
        return projetar(x,y,-623-t*54+44*(1-cos(s*1.64))+d)
    def faixa(x,y,a,b,c,k=0):
        quad(ponto(x,y,k),ponto(x+a,y,k),ponto(x+a,y+b,k),ponto(x,y+b,k),c)
    # Algarismos binários entalhados, com variação de brilho por coluna.
    altura=max(25,round(h/7))
    passo=max(1,round(940/w))
    for i in range(-76,76,passo):
        if ponto(i+passo,0)[0]<-70 or ponto(i,0)[0]>w+70:continue
        tom=u(.68,1.22)
        for j in range(altura):
            t=j/altura
            x=ponto(i,t)[0];y=ponto(i,t)[1]-.8*ponto(i,t)[2]
            if y>h+10 or y<-24:continue
            cor=mix(0x132b25,0x020313,min(1.,t*1.52))
            faixa(i,t,passo,1/altura,tint(cor,tom))
            c=tint(mix(0x465925,0x0a0a19,min(1.,t*1.38)),tom*u(.58,1.21))
            a,b=i+.2*passo,t+.11/altura
            h1=.62/altura
            if rng.random()<.45:
                faixa(a+.31*passo,b,.15*passo,h1,c,.74)
                faixa(a+.12*passo,b,.22*passo,h1*.19,c,.74)
            else:
                faixa(a,b,.12*passo,h1,c,.74)
                faixa(a+.44*passo,b,.12*passo,h1,c,.74)
                for k in (0,.85):
                    faixa(a+.12*passo,b+h1*k,.32*passo,h1*.15,c,.74)
    for i in range(-60,64,4):
        t0=u(-.12,.24)
        t1=t0+u(.28,.48)
        x=i+u(-.3,.4)
        sentido=rng.choice((-1,1))
        for j in range(rng.randint(2,4)):
            c=mix(0x805326,0x411343,min(1.,t0+.68))
            pontos=[(x,t0),(x,t0+.08),(x+sentido*2,t0+.105),
                    (x+sentido*2,t1),(x+sentido*3,t1+.02),(x+sentido*3,t1+.19)]
            for (a,b),(k,l) in zip(pontos,pontos[1:]):
                fio(ponto(a,b,2.6),ponto(k,l,2.6),1.48,c)
            for a,b in pontos[::3]:
                for k in range(9):
                    def v(t):
                        return ponto(a+cos(t)*.51,b+sin(t)*.42/altura,3.21)
                    fio(v(tau*k/9),v(tau*(k+1)/9),1.4,c)
            x+=.88
            t0+=.025
    # Malha de cubos fantasma em duas profundidades.
    for sinal in (-1,1):
        n=max(7,round(w/83))
        def grade(i,j,z):
            x=(i-n/2)*w/n
            return projetar(meio+x*(.84+.13*j-.12*z),h*(.5+sinal*.51)
                         +sinal*(68*j-43*z-x*.057*cos(variante)), -505-j*11-z*8)
        for k in range(-2,n+2):
            for j in (0,1):
                for z in (0,1):
                    c=tint(0x28745a,u(.43,.82))
                    a=grade(k,j,z)
                    fio(a,grade(k+1,j,z),.65,c)
                    if j==0:fio(a,grade(k,1,z),.63,c)
                    if z==0:fio(a,grade(k,j,1),.63,c)
    # Pequenos pacotes soltos ajudam a perceber a diferença entre planos.
    for _ in range(round(w*h/1500)):
        x,y=u(0,w),u(0,h)
        l=u(.4,1.43)
        cor=tint(rng.choice((0x71e9bb,0xf8c96d,0x399fbe)),u(.28,.82))
        fio(projetar(x,y,-444),projetar(x,y+l*1.61,-444),l,cor)


def portal(a,b,c,d,vermelho=False):
    """a..d são os quatro cantos do tampo virtual, em sentido horário."""
    def p(i,j,z=0):
        return tuple((a[k]*(1-i)+b[k]*i)*(1-j)+(d[k]*(1-i)+c[k]*i)*j
                     +(z if k==2 else 0) for k in range(3))
    def aro(t,r,z):
        return p(.5+r*cos(t),.5+r*sin(t),z)
    def anel(r,z,e,cor,fragmentos=1):
        for j in range(72):
            if fragmentos>1 and j%(72//fragmentos)<2:continue
            t,s=tau*j/72,tau*(j+1)/72
            quad(aro(t,r,z),aro(s,r,z),aro(s,r-e,z),aro(t,r-e,z),cor)
    if vermelho:
        # A tampa do portal está acima do desenho dos circuitos. Toda a
        # superfície útil fica abaixo do limiar de oclusão do ator.
        for k in range(72):
            tri(p(.5,.5,1.45),aro(k*tau/72,.432,1.45),
                aro((k+1)*tau/72,.432,1.45),0x281329)
        for r,z,e,co,n in [(.438,1.56,.023,0xff5e30,1),(.413,1.61,.012,0xffda87,1),
                (.388,1.69,.033,0xe53816,6),(.34,1.81,.016,0xff803d,1),
                (.31,1.85,.032,0xc4341e,4),(.249,1.91,.018,0xffb13d,1),
                (.19,1.93,.018,0xff6424,6),(.14,1.99,.034,0xbc231c,4)]:
            anel(r,z,e,co,n)
        for k in range(12):
            t=k*tau/12
            tri(aro(t,.251,2.14),aro(t+.19,.251,2.14),aro(t+.09,.171,2.14),0xffb962)
            fio(aro(t,.36,2.13),aro(t,.43,2.13),1.56,0xfff89e)
        for i in range(4):
            t=i*pi/2+.12
            tri(aro(t,.07,2.1),aro(t+pi*.5,.07,2.1),p(.5,.5,2.1),0xff6826)
        return
    largura=sum(hypot(q[0]-s[0],q[1]-s[1]) for q,s in zip((a,b,c,d),(b,c,d,a)))/4
    h=largura*.66
    # A moldura vazada delimita o lado caminhável sobre o abismo.
    for j in range(4):
        i,k=((0,0),(1,0),(1,1),(0,1))[j]
        s,l=((1,0),(1,1),(0,1),(0,0))[j]
        fio(p(i,k),p(s,l),1.62,0x5feb95)
        fio(p(i,k),p(i,k,-h*1.35),.87,0x15956e)
        fio(p(i,k,-h*1.35),p(s,l,-h*1.35),.87,0x157562)
    for j in range(11):
        t=j/10
        r=.19+.259*(1-t)**2
        z=-h*t
        anel(r,z,.012 if j%5 else .023,mix(0x68ffc4,0x07c880,t))
        if j==10:break
        for k in range(18):
            a1=tau*k/18+t*.46
            fio(aro(a1,r,z),aro(a1+.046,.19+.259*(.9-t)**2,z-h*.1),
                .87,0x32e496 if j%3 else 0x85ffbc)
    anel(.479,1.1,.016,0xb1ffc4,6)
    for k in range(6):
        t=tau*k/6+.055
        tri(aro(t,.3,.78),aro(t+.2,.3,.78),aro(t+.1,.415,.78),0xafffe4)
