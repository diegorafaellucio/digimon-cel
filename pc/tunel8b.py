"""TUNN08_2 (124), trilha superior da câmara depois de Meramon.

Gerar com python -B pc/tunel8b.py. A TFS é idêntica à do mapa 125.
Nas duas versões o leito está solidificado e o jato desapareceu. As
matrizes de câmera e grades do MAP mudam de um patamar para o outro.
"""
from math import sin, cos, tau
import struct

import tunel8 as base
from scene import tri, quad, tint
from tunel8 import altura, brilho, caminho, cinza, faixa, lerp, mix, parede, placas, rng, u, pick

# Curvas em coordenadas da TFS. O topo acompanha a trilha de TUNN08.
# A face inferior segue a linha clara da crosta, recuando nas curvas do MAP.
TOPO=[(-30,404),(91,385),(184,370),(276,355),(364,329),(435,322),
      (489,317),(553,271),(601,252),(659,235),(701,209),(798,194),
      (846,208),(910,223)]
PE=[(-30,554),(103,543),(245,504),(290,457),(348,439),(382,393),
    (416,383),(450,375),(495,363),(536,357),(585,352),(617,330),
    (651,290),(702,276),(758,258),(810,259),(846,271),(933,306)]
FUNDO=[(-48,244),(104,230),(171,223),(253,222),(312,211),(335,170),
       (364,166),(391,128),(434,96),(477,73),(564,54),(655,47),
       (769,42),(856,47),(938,77)]
DESNIVEL=55.


def cristal(x,y,z,r,h,dx,c):
    """Ponta de minério na junta de dois prismas de basalto."""
    fase=u(0,tau)
    base=[]; topo=[]
    for j in range(6):
        a=fase+tau*j/6
        s=r*cos(a); t=.61*r*sin(a)
        base.append((x+s,y+t,z))
        topo.append((x+s+dx*.7,y+t,z+h*.69))
    for j in range(6):
        quad(base[j-1],base[j],topo[j],topo[j-1],tint(c,u(.7,1.13)))
        tri(topo[j-1],topo[j],(x+dx,y,z+h),tint(c,u(1.18,1.78)))


def filao(x,y,z,s):
    c=pick([0x85b2b2,0x83719b,0xb6784a])
    for i in range(5):
        t=(i-2)*s
        cristal(x+2.31*t,y+u(-.71,.73)*s,z,s*u(.91,2.6),s*u(4,13),t*1.51,c)
    for _ in range(7):
        r=s*u(.68,2.33)
        cinza(x+u(-8,8)*s,y+u(.3,1.7)*s,z,r,pick([0x583c49,0x755347]),r*.64)


def patamar(inferior):
    """A mesma silhueta de TUNN08, sem os reflexos incandescentes."""
    rng.seed(812443)
    caminho(TOPO,FUNDO)
    # A curva interna se aproxima do limite da grade do caminho.
    parede([(x,y-8 if 312<=x<=364 else y) for x,y in FUNDO])
    # O resfriamento retira os tons de chama e acentua a sombra na
    # extremidade leste. Na visita pelo fundo a luz incide sobre o leito.
    dados=base.scene._faces
    for i in range(0,len(dados),40):
        x,y,z,cor=struct.unpack_from('<3f24xI',dados,i)
        p=max(0.,min(1.,(x-448)/396))
        q=.08*sin(.015*x+.022*y)
        tom=mix(cor,0x262238,.19+.19*p+q+(.19 if inferior else 0))
        if z>2 or y<altura(x,FUNDO)+6:
            tom=mix(tom,0x302037,.27)
        struct.pack_into('<I',dados,i+36,tom)
    for x in (87,159,241,318,373,430,493,562,698,787,851):
        y=altura(x,FUNDO)+(8 if 312<=x<=364 else 16)
        filao(x,y,.41,u(.76,1.18))


def escarpa():
    # A malha lateral é fechada. A extremidade de cada coluna corresponde
    # à mesma coordenada em profundidade na câmara e na galeria inferior.
    rng.seed(4812)
    ant=[]
    for x in range(-36,957,10):
        y=altura(x,TOPO)+u(-2,2)
        pe=altura(x,PE)-.8*DESNIVEL+u(-1.21,1.21)
        variacao=u(.83,1.17)
        linha=[(x,y-31,-.69),(x,y-11,-.31),(x,y,.67)]
        for t in (.17,.49,.78,1.,1.17):
            linha.append((x,y+t*(pe-y)+u(-1.42,1.42),-DESNIVEL*t))
        if ant:
            for i,cor in enumerate((0x5c3642,0x552f3a,0x382539,0x251d31,
                                    0x281e31,0x35273b,0x49383f)):
                quad(ant[i],linha[i],linha[i+1],ant[i+1],tint(cor,variacao))
        ant=linha
    for x in range(-20,928,14):
        r=u(8,13.8)
        c=pick([0x533245,0x38293a,0x493441,0x502f3a,0x432e41])
        y=altura(x,TOPO)-u(1,6)
        b=altura(x,PE)-.8*DESNIVEL-5
        v=[(r*cos(tau*i/7+.44),r*.52*sin(tau*i/7+.44),u(.76,1.22)) for i in range(7)]
        ant=[]
        for f,l,br in [(0,.63,1.16),(.14,1,.97),(.39,.93,.78),
                       (.68,1.04,.81),(.91,.95,.78),(1.14,.73,.92)]:
            pontos=[]
            for dx,dy,t in v:
                pontos.append((x+dx*l+u(-.71,.71),y+(b-y)*f+dy*l,
                               -f*DESNIVEL+u(-2,2)))
            if ant:
                for i in range(7):
                    k=br*v[i][-1]
                    tri(ant[i-1],ant[i],pontos[i],tint(c,k))
                    tri(ant[i-1],pontos[i],pontos[i-1],tint(c,k*u(.88,1.11)))
                    if rng.random()<.23:
                        a=lerp(ant[i-1],ant[i],.18)
                        b0=lerp(ant[i-1],ant[i],.32)
                        def fora(p):
                            return (p[0],p[1]+.46,p[2]+.58)
                        tri(fora(a),fora(b0),fora(lerp(a,pontos[i],.62)),tint(c,k*1.4))
            ant=pontos
        for i in range(3):
            a=x+u(-6,6)
            r=u(3.1,10.6)
            cinza(a,altura(a,TOPO)+u(-4,5),.06,r,tint(c,1.21),r*u(.43,.83))


def leito(inferior):
    # Crosta soldada. Os veios claros de material vitrificado seguem as
    # mesmas placas nas duas visitas, com relevo mais legível no nível baixo.
    rng.seed(812503)
    z=-DESNIVEL
    quad((-50,95,z-2),(955,95,z-2),(955,565,z-2),(-50,565,z-2),0x50363c)
    for x,y,placa in placas(22,13,156,507):
        v=y-.8*z
        d=v-altura(x,PE)
        if d<-45:continue
        s=.54+.19*sin(.064*x+.14*y)+.13*cos(.137*y-.053*x)+.10*cos(.17*x-.08*y)
        s+=.14*sin(.033*x+.037*y)+u(-.14,.11)
        k=min(1.,max(0.,d/49))
        def tom(a,b):
            return mix(0x3e2b3b,mix(a,b,s),.31+.52*k+(.18 if inferior else 0))
        veio=tom(0x906456,0xe4b687)
        lado=tom(0x694854,0xa87868)
        c=tom(0x5d4252,0x9b6952)
        def cont(t,h):
            return [(x+i*t,y+j*t,z+h) for i,j in placa]
        a=cont(1,.04)
        b=cont(u(.85,.97),.18)
        p=cont(u(.54,.76),.38)
        faixa(a,b,veio)
        faixa(b,p,lado)
        h=u(.32,1.6)
        for i in range(len(p)):
            tri(p[i-1],p[i],(x,y,z+h),tint(c,u(.94,1.074)))
        if rng.random()<.21:
            p=pick(placa)
            brilho(x+.68*p[0],y+.68*p[1],z+1.66,u(1.4,3.87),tint(veio,1.36))
    for _ in range(1380):
        x,y=u(246,928),u(196,498)
        d=y+.8*DESNIVEL-altura(x,PE)
        if d<3:continue
        c=pick([0xcba280,0xac7861,0x855552,0x5d3840])
        if rng.random()<.14:
            r=u(.78,2.76)
            cinza(x,y,z+.62,r,c,.66*r)
        else:brilho(x,y,z+1.55,u(.79,3.55),c)
    for x in range(277,936,9):
        y=altura(x,PE)-.8*DESNIVEL
        r=u(2.5,8.7)
        cinza(x,y-1,z,r,pick([0x58404d,0x503447,0x67404b]),r*u(.58,1.19))
    for x in (311,347,427,527,574,610,653,732,815,878):
        filao(x,altura(x,PE)-.8*DESNIVEL-1,z+.1,u(.62,1.15))


def sala(inferior=False):
    patamar(inferior)
    escarpa()
    leito(inferior)


if __name__=='__main__':
    sala()
    base.salvar('tunel8b')
