"""Atalho de Drimogemon, TUNN09 (área 32). Gerar com python -B pc/tunel9.py.

Saída para a montanha a oeste, túnel abaixo do vulcão a leste. A abertura
e o local de escavação compartilham o piso da grade original 51/52.
"""
from math import sin, cos, tau, hypot, pi
import struct

from tunel6 import PC, scene
from tunel6 import W, H, rocha, recorte, ponto, mix, entre, brasa, rng, pick, u
from scene import quad, tri, beam, shadow, tint
from gramado import grass, flowers
from arvores import _tuft as fronde

rng.seed(320952)

# Perfis das paredes com folga sobre os centros das células de passagem.
fundo=[(-20,68),(31,64),(58,66),(73,75),(123,82),(177,89),(211,104),
       (258,102),(292,108),(335,106),(369,96),(406,83)]
frente=[(-18,132),(11,136),(37,147),(61,151),(99,162),(122,173),(145,200),
        (178,204),(209,217),(253,223),(291,237),(331,245),(398,249)]


def curva(pts,x):
    for (a,y),(b,v) in zip(pts,pts[1:]):
        if x<=b:return y+(v-y)*max(0,(x-a)/(b-a))
    return pts[-1][1]


def sol(x,y):
    # O facho vindo da boca do túnel se abre sobre o chão.
    d=hypot((x-18)*.75,(y-91-.34*x)*1.32)
    return max(0.,1-d/120)**1.64


def matiz_piso(x,y):
    s=.5+.15*cos(.079*x-.035*y)+.19*sin(.026*x+.091*y)+.13*sin(.153*x-.16*y)
    c=mix(0x7e553b,0xd5985a,s)
    c=mix(c,0x604345,.81*min(1.,max(0.,(x-229)/143)))
    d=min(y-curva(fundo,x),curva(frente,x)-y)
    c=tint(c,.65+.34*min(1.,max(0.,d/36)))
    return mix(c,0xffea95,sol(x,y)*1.7)


def piso():
    # Consolidação de terra sobre o leito rochoso. As placas a leste
    # são menores e têm as juntas mais claras, como no fundo do disco.
    ant=[]
    for y in range(54,283,5):
        linha=[(x+u(-2.2,2.2),y+u(-1.5,1.5),-.48) for x in range(-21,429,8)]
        for p,q,r,s in zip(ant,ant[1:],linha[1:],linha):
            cor=matiz_piso(p[0],p[1])
            if p[0]>275+11*sin(p[1]*.1):
                cor=mix(cor,0xbc9473,.48)
            else:
                cor=tint(cor,.7)
            quad(p,q,r,s,cor)
        ant=linha
    centros=[]
    for j in range(15):
        y=53+j*16
        x=-27
        while x<422:
            ativo=x>277+12*sin(y*.083)
            centros.append((x+u(-5,5),y+u(-6,6)))
            if ativo:centros.append((x+5,y+u(4,10)))
            x+=u(11,21) if ativo else u(22,47)
    for x,y in centros:
        viz=sorted((hypot(x-i,1.43*(y-j)),i,j) for i,j in centros if (x,y)!=(i,j))
        p=[(-22,56),(411,56),(411,271),(-22,271)]
        for _,a,b in viz[:32]:
            p=recorte(p,lambda i,j:(i-(a+x)*.5)*(a-x)+2.04*(j-(y+b)*.5)*(b-y))
        if len(p)<3:continue
        a,b=[sum(k)/len(k) for k in zip(*p)]
        h=u(.39,1.21)
        cor=tint(matiz_piso(a,b),u(.9,1.07))
        juntas=a>281+11*sin(b*.1)
        if juntas:
            h*=.37
        exterior=[];interior=[]
        for vert in p:
            exterior.append((*entre(vert,(a,b),.037 if juntas else .012),-.34))
            interior.append((*entre(vert,(a,b),u(.081,.19)),u(.21,.89)*h))
        for i in range(len(p)):
            c=tint(cor,u(.86,1.08))
            quad(exterior[i-1],exterior[i],interior[i],interior[i-1],tint(c,.82))
            tri(interior[i-1],interior[i],(a,b,h),c)
    for _ in range(1115):
        x=u(-3,389)
        y=u(curva(fundo,x),curva(frente,x))
        d=min(y-curva(fundo,x),curva(frente,x)-y)
        k=.8 if d<21 else .25
        if rng.random()>k:continue
        r=u(.14,.86)+k**3
        c=tint(matiz_piso(x,y),u(.68,1.36))
        rocha(x,y,.31,r*1.56,r*.83,r*.78,c,5)


def boca():
    # A cena externa aparece entre as duas pontas de uma arcada aberta.
    # As superfícies do vale distante ficam atrás do piso.
    for i in range(18):
        y=i*5
        cor=mix(0x73d6cc,0xffefad,(y-12)/38)
        quad(ponto(-18,y,-102),ponto(129,y,-102),
             ponto(129,y+5,-102),ponto(-18,y+5,-102),cor)
    for n in range(3):
        for i in range(16):
            x=u(-8,108)
            d=u(5,19)
            altura= u(41,57)+n*7
            z=-78+n*20
            c=pick([0x72c242,0x9acb53,0x99b749,0xbcdc5a])
            fronde(*ponto(x,altura,z),d,d*.78,d*.73,tint(c,1.06),d*.055,True)
    for i in range(110):
        x=u(-8,66)
        y=u(61,78)
        grass(x,y,u(.74,1.23),u(.97,1.18))
        if i%6==0:flowers(x,y,u(.57,1.23),pick([0xffd44c,0xfff7a3,0xff8c38]))


def rocha_alta(x,y,z,rx,ry,h,cor,camadas=8):
    # Basalto com nervuras verticais e fraturas de resfriamento.
    def relevo(p):
        a,b,c=p
        return a,b+.15,c

    f=u(0,tau)
    n=rng.randint(9,14)
    arestas=[]
    for i in range(n):
        a=f+tau*(i+u(-.13,.13))/n
        arestas.append((cos(a)*rx*u(.84,1.14),sin(a)*ry*u(.85,1.1)))
    perfil=[]
    dx=u(-.26,.26)*rx
    dy=u(-.32,.32)*ry
    for j in range(camadas+1):
        t=j/camadas
        r=1-.26*t+.08*cos(t*pi*3+f)
        if j==camadas:r*=.52
        linha=[]
        for a,b in arestas:
            w=r*u(.92,1.07)
            linha.append((x+a*w+dx*t, y+b*w+dy*t,
                          z+h*(t+u(-.21,.21)/camadas)))
        if perfil:
            for i in range(n):
                p,q,s,v=perfil[i-1],perfil[i],linha[i],linha[i-1]
                k=(.86+.16*sin(t*4+f)+.072*cos(i*3.4))*u(.92,1.08)
                c=tint(cor,k)
                tri(p,q,s,c)
                tri(p,s,v,tint(c,u(.91,1.12)))
                if j in (2,4,7):
                    # O friso fica ligeiramente à frente da parede, sem
                    # competir com a triangulação da superfície de origem.
                    a,b=entre(p,v,.12),entre(q,s,.08)
                    tri(relevo(p),relevo(q),relevo(b),tint(c,.73))
                    tri(relevo(p),relevo(b),relevo(a),tint(c,.73))
        perfil=linha
    for i in range(n):
        tri(perfil[i-1],perfil[i],(x+dx,y+dy,z+h*1.04),tint(cor,u(1,1.18)))


def parede():
    # A boca é escavada no canto esquerdo, mantendo livres a saída 51,
    # os vinte e nove pontos de interação 52 e o ponto do Drimogemon.
    ant=None
    for x in range(-10,413,4):
        y=curva(fundo,x)-5
        altura=max(0.,(69-x)*1.04+u(-2,2))
        linha=[(x,y,altura),(x,y-20,162)]
        if ant:
            quad(*ant,linha[1],linha[0],0x3a2730)
        ant=linha
    x=-14
    while x<422:
        r=u(14,32)
        y=curva(fundo,x)
        z=max(0.,(76-x)*.93+u(-2,4))
        cor=mix(0x593731,0xc97a39,max(0.,1.-x/144))
        rocha_alta(x,y-r*.52,z,r*1.3,r*.46,172-z,tint(cor,u(.82,1.2)))
        x+=r*1.43
    x=63
    while x<415:
        y=curva(fundo,x)
        r=u(7,19)
        c=mix(0x7b4b38,0x4b343f,(x-160)/226)
        rocha_alta(x,y-10,0,r,10,u(32,127),tint(c,u(.92,1.2)))
        shadow(x,y,.14,r*1.6,6,.62)
        x+=r*u(.93,1.63)
    # Rochedos em primeiro plano. A cota da borda superior deixa espaço
    # até mesmo para os centros mais externos da grade de circulação.
    for i in range(3):
        x=-10
        while x<415:
            y=curva(frente,x)
            r=u(15,37)
            altura=r*u(.85,1.23)
            z=y+altura*.86+r*.37+u(1,6)+33*i
            c=mix(0x674037,0x2c2534,.28+i*.36)
            rocha_alta(x,z,-2,r*1.4,r*.61,altura,tint(c,u(.75,1.26)),6)
            x+=r*1.33


def veio(x,y,z,t):
    # Conjuntos de espato dourado nos paredões, acima da passagem.
    for j in range(7):
        px=x+u(-6,6)*t
        py=y+u(-1.5,1.5)*t
        dx=(px-x)*.9+u(-2,2)
        h=u(6,13)*t
        raio=u(1.18,2.1)*t
        base=[]; topo=[]
        for q in range(5):
            a=q*tau/5
            base.append((px+cos(a)*raio,py+sin(a)*raio*.6,z))
            topo.append((px+dx*.7+cos(a)*raio*.8,py+sin(a)*raio*.5,z+h*.7))
        for k in range(5):
            quad(base[k-1],base[k],topo[k],topo[k-1],pick([0x8d4d21,0xda8b32,0xffbf41]))
            tri(topo[k-1],topo[k],(px+dx,py,z+h),pick([0xffe26c,0xf2b347,0xffcf55]))


def orlas():
    # Rebordo de pedra estratificada na boca do túnel. O lado iluminado
    # deixa a abertura e o primeiro plano bem separados na vista ampla.
    for x,y,s in [(-5,16,13),(9,20,10),(21,24,10),(30,32,9),(39,41,8),
                  (47,46,8),(53,50,8),(59,58,7)]:
        rocha(x,y+47,60,s,s*.78,s*1.5,tint(0x89502f,u(.92,1.11)))
    for x,y in [(9,25),(17,29),(31,40),(44,49)]:
        p=ponto(x,y-7,75)
        for j in range(rng.randint(4,8)):
            q=(p[0]+u(-1,1),p[1]+.7,p[2]-2.3)
            beam(p,q,.37,0x587b2c,4)
            d=(-1)**j*u(2,3.7)
            tri(p,q,(p[0]+d,q[1]+.3,q[2]-1.5),pick([0x8cbb34,0x659a32,0x3a833b]))
            p=q
    for i in range(86):
        x=u(1,126)
        y=u(64,105)
        if x>37 and 75<y:continue
        z=u(8,28)
        brasa(x,y,z,u(.14,.56),pick([0xf3d780,0xffefae,0xe5bf63]))
    for i in range(177):
        x=u(74,403)
        y=curva(fundo,x)
        s=u(.75,4.56)
        rocha(x,y+u(-4,3),-.25,s*1.37,s*.88,s*1.05,pick([0x784532,0x84503b,0x714339]))
    # Fendas e cacos na face inferior da escavação.
    for x,y,t in [(106,75,.55),(227,102,.66),(250,101,.47),(364,97,.67),
                  (98,178,1.17),(204,233,.96),(311,255,.83)]:
        z=0 if y<115 else 11
        rocha(x,y,z,10*t,5*t,4*t,0x4f3530)
        veio(x,y,z+1.9*t,t)


def salvar():
    f,s=scene._faces,scene._shadows
    nf,ns=len(f)//40,len(s)//24
    assert nf<500000 and ns<30000
    (PC/"recursos/mapas/tunel9.mesh").write_bytes(struct.pack("<4s4I",b"DWC2",W,H,nf,ns)+f+s)
    print(f"TUNN09 {W}x{H}, {nf} faces, {ns} sombras")


if __name__=="__main__":
    boca()
    piso()
    parede()
    orlas()
    salvar()
