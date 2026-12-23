"""MIST04 • Caminho da Névoa. Gerar com python -B pc/nevoa4.py.

O caminho no MAP se prolonga até o centro do nevoeiro, acima dos
dois troncos distantes. A célula 52 está na faixa y=80,5 a 81,6.
"""
from nevoa_comum import solo, pedra, folhagem, toco, luzinha, grass, flowers
from fabrica6 import (scene, salvar, tri, quad, box, ball, cylinder, ring, beam,
    tint, shadow, rng, u, pick, mix, meio, sin, cos, tau, pi, hypot, cabo,
    flange, porca, tubo, tinta, ferro, grafite, zinco, cromo, cobre, mel,
    ouro, turquesa, menta)
import numpy as np

casca=0x4e4a51
veio=0x755944
musgo=0x619457
bronze=0xb57938
pinheiro=0x23544b
nevoa=0xbce7ed


def p(x,y,z):
    return x,y+.8*z,z


def sat(f):
    return max(0.,min(1.,f))


def sol(x,y):
    # Manchas de luz difusa entre os galhos.
    return .14*cos(.046*x-.029*y)+.055*sin(x*.071+.108*y)+.055*cos(.15*x+.093*y)


def folha(x,y,z,r,a,c):
    v=cos(a)*r,sin(a)*r*.62
    t=-.34*r*sin(a),.21*r*cos(a)
    def pt(q,m,h):
        return (x+q*v[0]+m*t[0],y+q*v[1]+m*t[1],z+h*r)
    l,o,b=pt(-1,0,0),pt(.03,0,.13),pt(1,0,.05)
    for i in [-1,1]:
        m=pt(.18,i,.07)
        tri(l,m,o,c)
        tri(b,m,o,tint(c,1.09 if i==1 else .79))


def folhico(x,y,r,n,s=1):
    # Restos de folha junto ao limite entre o solo de mata e a trilha.
    for _ in range(n):
        a,k=u(0,tau),r*u(.08,1)
        cor=pick([0xc5772c,0xb09e38,0xe19a38,0x91a83e,0x847536,0x6b8932])
        folha(x+cos(a)*k,y+sin(a)*k*.63,.26,u(1.4,5.7)*s,u(0,tau),cor)


def poeira(x,y,r,n):
    for i in range(n):
        a,k=u(0,tau),r*u(.1,1)
        xx,yy=x+cos(a)*k,y+sin(a)*k*.61
        t=u(.34,1.28)
        c=pick([0xffefb8,0xffc342,0x8bffde])
        v=p(xx,yy,u(3.1,8.8))
        ball(*v,t,t*.63,t,c,6,3)
        if i%7==0:
            x0,y0,z=v
            for dx,dy in [(1,0),(0,1)]:
                tri((x0-2.8*dx*t,y0,z+3.2*dy*t),
                    (x0+.59*dy*t,y0,z+.58*dx*t),
                    (x0+2.8*dx*t,y0,z-3.2*dy*t),c)


def rebites(x,y,z,r):
    for i in range(6):
        a=tau*i/6
        porca(x+r*cos(a),y+.6*r*sin(a),z,r*.1)


def soquete(x,y,r,altura=26):
    # Encaixe metálico que abraça as grandes raízes na mata.
    shadow(x,y+3,.7,r*2,r*.83,.63)
    tubo(x,y,0,r,altura,bronze)
    for h,c,q in [(1,ferro,.095),(3,cobre,.071),(altura-5,ferro,.079),
                  (altura-3,bronze,.098),(altura-2,ouro,.038)]:
        ring(x,y,h,r,q*r,c,16)
    cylinder(x,y,altura,r*.9,1,tinta,18)
    for i in range(6):
        a=tau*i/6
        ball(x+r*cos(a),y+.6*r*sin(a),altura*.38,1.23,.88,1.34,mel)


def gomo(a,b,r,t):
    # Gomos chanfrados com canais de casca, em seção irregular.
    x,y,z=b
    beam(a,b,r,casca,11,t)
    ball(x,y,z,t*1.1,t*.63,t*1.2,casca,10,6)
    for i in range(4):
        s=(i-1.5)*.42
        def v(q,h,f):
            return q[0]+h*s,q[1]+h*f,q[2]+h*.38*cos(i)
        c=pick([0x454651,0x625449,0x86694a,0x473f44,0x6b7961])
        beam(v(a,r,.43),v(b,t,.52),r*.128,c,6,t*.19)
    if r>11:
        for i in range(4):
            a0=u(0,tau)
            k=u(.29,.58)*t
            ball(x+k*cos(a0),y+k*sin(a0),z+.84*t,k,.7*k,.51*k,pick([pinheiro,musgo,0x4e8143]),7,4)


def raiz(pontos,r):
    for a,b,f,g in zip(pontos,pontos[1:],r,r[1:]):
        gomo(a,b,f,g)


def arvore(x,y,r,h,dx=0):
    # Raízes expostas e ramos de silhueta recortada em torno do tronco.
    toco(x,y,r,h,dx)
    for d in [-1,1]:
        a=u(.39,.71)
        def v(q,t,k=0):
            return (x+dx*t+d*q*r,y+k*r,h*t)
        raiz([v(.2,a),v(1.2,a+.12),v(1.55,a+.11),v(1.99,a+.19)],
             [r*.39,r*.32,r*.2,r*.092])
        raiz([v(1.25,a+.1),v(1.17,a+.21),v(1.36,a+.25)], [r*.17,r*.13,r*.047])
        for i in range(3):
            xx,yy,zz=v(u(1.23,1.96),a+u(.15,.23),u(-.24,.16))
            folhagem(xx,yy,u(.45,.87)*r/25,d<0,zz)
    # A copa cobre a superfície do corte com musgo e ramos menores.
    for i in range(7):
        a=tau*i/7
        xx,yy=x+dx+.58*r*cos(a),y+.33*r*sin(a)
        ball(xx,yy,h+5,.52*r,.28*r,.29*r,
             mix(pinheiro,musgo,.21+.16*cos(a)),8,4)
        folhagem(xx,yy,r*(.018+.009*sin(a)),i%3==1,h+8)
    shadow(x,y,1.1,r*2.05,r,.58)


def bobina(x,y,s,d):
    # Um veio de cobre, isoladores e placa de ferro entre as raízes.
    box(x,y,8*s,55*s,18*s,22*s,grafite,.31*d)
    a,b=(x-18*s*d,y+5*s,15*s),(x+20*s*d,y+10*s,43*s)
    beam(a,b,9*s,ferro,14)
    for i in range(8):
        c=zinco if i==0 or i==7 else cobre
        beam(meio(a,b,i/8),meio(a,b,(i+.44)/8),11*s,c,14)
    for i in [-1,1]:
        cabo([(x-8*d*s,y+7*s,18*s),(x-27*d*s,y+2*s,35*s),
              (x-19*d*s,y-3*s,62*s),(x+20*d*s,y-3*s,79*s)],1.7*s,cobre if i==1 else ferro)
        x+=i*6
    shadow(x,y+8*s,1,42*s,14*s,.48)


def enevoar(inicio,fim,forca=1.):
    # Gradiente no espaço projetado, sem quadros transparentes sobre os
    # personagens. As cores são gravadas no material de cada triângulo.
    faces=np.frombuffer(scene._faces,dtype=[('v','<f4',(3,3)),('cor','<u4')])
    v=faces['v']
    x,y,_=v.mean(axis=1).T
    vis=y-.8*v[:,:,2].mean(axis=1)
    t=np.clip((fim-vis+3*np.sin(x*.025))/(fim-inicio),0,1)
    t=(t*t*(3-2*t))*(.91+.09*np.cos((x-320)*.012))*forca
    atual=faces['cor']
    nova=np.zeros_like(atual)
    for k in (0,8,16):
        a=(atual >> k)&255
        b=((nevoa >> k)&255)
        nova|=np.rint(a*(1-t)+b*t).astype('uint32')<<k
    faces['cor']=nova


def caminho():
    rng.seed(118)
    def luz(x,y):
        return sat(.83+sol(x,y)-abs(x-317)/274+.22*sat((170-y)/80))
    solo(640,384,luz)
    for d in [-1,1]:
        for j in range(11):
            y=107-j*9
            x=320+d*(118-j*6+u(3,45))
            raiz([(x,y,0),(x-7*d,y,31),(x+7*d,y,66),(x-d*8,y,128)],[14,12,10,14])
            raiz([(x,y,42),(x-24*d,y,57),(x-36*d,y,81)],[7,5,2])
    for x,y,r,h,dx in [(177,112,22,190,-19),(449,84,15,133,14),(508,145,26,222,13),
            (157,159,24,214,-17),(89,222,44,316,14),(578,240,45,288,13),
            (22,313,51,313,-18),(607,350,44,319,26)]:
        arvore(x,y,r,h,dx)
    # Grandes raízes curvas que definem a boca da passagem.
    for x,y,r,d in [(161,203,12,-1),(494,243,17,1),(543,292,21,1),(85,312,18,-1)]:
        soquete(x,y,r,1.42*r)
        raiz([(x,y,r),(x+d*5,y,3*r),(x+d*26,y,5*r),(x+d*18,y,7*r),
              (x+d*49,y-7,8*r),(x+d*88,y-9,7.5*r)],[.69*r,.78*r,r,1.3*r,1.6*r,2*r])
    bobina(71,346,1,-1)
    bobina(569,285,.81,1)
    for x,y,s in [(194,154,.52),(182,192,.61),(422,205,.53),(491,258,.79),(150,287,.98),
                    (105,353,1.29),(524,337,1.27),(561,364,1.45),(520,373,1.1)]:
        folhico(x,y,46*s,87)
        folhagem(x,y,s)
        for i in range(60):
            grass(x+u(-26,26)*s,y+u(-19,20)*s,u(.62,2.64)*s,u(.49,.89))
    for x,y in [(206,145),(390,97),(132,276),(515,291)]:
        poeira(x,y,64,18)
    for x,y in [(480,237),(144,210),(535,309)]:
        luzinha(x,y,.8)
    enevoar(18,185)
    salvar("nevoa4",640,384)


if __name__=="__main__":
    caminho()
