"""TUNN08_3 (125), acesso pelo leito solidificado na câmara de DemiMeramon.

Gerar com python -B pc/tunel8c.py. Esta visita usa o enquadramento baixo
do MAP e uma segunda camada de detalhes na crosta e no veio do antigo jato.
"""
from math import cos, sin, tau
import struct

from tunel8b import DESNIVEL, PE, sala, base
from tunel8 import altura, brilho, cinza, rng, u, pick
from scene import tri, quad, tint


def alinhar():
    # O piso dos atores deve ficar em z=0. Mover as duas plataformas ao
    # longo da direção da câmera mantém a projeção da TFS (x, y - .8*z)
    # inalterada até nas sombras e conserva a altura relativa da escarpa.
    for dados,passo,campos in [(base.scene._faces,40,(4,16,28)),
                               (base.scene._shadows,24,(4,))]:
        for i in range(0,len(dados),passo):
            for k in campos:
                y,z=struct.unpack_from('<2f',dados,i+k)
                struct.pack_into('<2f',dados,i+k,y+.8*DESNIVEL,z+DESNIVEL)


def fissura(x,y,r,angulo):
    # Veios de sílica em curva. Os dois lados recebem luz diferente.
    f=u(.37,1.9)
    h=u(1.55,1.84)
    for i in range(6):
        largura=(1-i/6)*f
        dx,dy=sin(angulo)*largura,-cos(angulo)*largura*.63
        a=(x+dx,y+dy,h)
        b=(x,y,h+.15)
        c=(x-dx,y-dy,h)
        if i>0:
            quad(pa,pb,b,a,0x60404a)
            quad(pb,pc,c,b,0xd1a27c)
        pa,pb,pc=a,b,c
        passo=r*u(.11,.23)
        x+=passo*cos(angulo)
        y+=passo*.60*sin(angulo)
        angulo+=u(-.74,.74)


def veio_frio(x,y,r):
    # Crosta esfoliada ao redor do antigo jato, rente ao solo.
    fase=u(0,4)
    for i in range(32):
        a=fase+tau*i/32
        dx,dy=cos(a),.65*sin(a)
        r1=r*u(.66,1.41)
        xx,yy=x+dx*r1,y+dy*r1
        if i%4==0:
            fissura(xx,yy,r*u(.62,1.92),a)
        for j in range(1,4):
            d=r*u(-.19,.17)
            cinza(xx+dx*d,yy+dy*d,1.,u(.87,3)/j,
                  pick([0x684558,0x84544a,0x966754,0xb57960]),u(.64,2.79)/j)
    for i in range(14):
        a=fase+tau*i/14
        d=r*u(.21,.71)
        cinza(x+cos(a)*d,y+.66*sin(a)*d,1.,u(1.38,3.32),0x583448,u(.88,2.4))


def granulacao():
    rng.seed(20813)
    veio_frio(788,326,17)
    for _ in range(212):
        x,y=u(259,913),u(264,523)
        if y<altura(x,PE)+6:continue
        if rng.random()<.18:
            fissura(x,y,u(12,36),u(0,tau))
        cor=pick([0xb27962,0x956447,0xd8ab7f,0x614251])
        for j in range(9):
            xx,yy=x+u(-9,9),y+u(-4,4)
            a=u(.41,1.61)
            tri((xx-a,yy,1.8),(xx+a,yy,1.8),(xx+.39*a,yy-.66*a,1.8),tint(cor,u(.81,1.14)))
        if rng.random()<.41:
            brilho(x,y,1.9,u(.78,2.15),0xf6dfbf)


if __name__=='__main__':
    sala(inferior=True)
    alinhar()
    granulacao()
    base.salvar('tunel8c')
