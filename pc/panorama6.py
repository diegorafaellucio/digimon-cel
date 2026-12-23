"""MIHA06 · Campo de Vademon, seção 190. Gera as três fases no mesmo chão.

A posição das marcas segue as peças 6–9 e 10–18 da imagem original.
A coroa e os sulcos têm menos de cinco unidades, inclusive nos eventos 51/52.
"""
from panorama0 import *


def marca(x,y,r,ang=0,modelo=0):
    # A vegetação cede ao chassi de aço, ocre queimado e veios de luz fria.
    # Coordenadas normalizadas em torno da calota. Sulcos recortados no aro.
    def p(a,b,z):return x+r*(a*cos(ang)-b*sin(ang)),y+.58*r*(a*sin(ang)+b*cos(ang)),z
    for j in range(40):
        a=tau*j/40
        b=tau*(j+1)/40
        def q(a,d,z):return p(d*cos(a),d*sin(a),z)
        for c,d,f,g,h in [(0x976443,1.07,1.0,.31,1.05),(tinta,1,.87,1.05,1.1),
                          (0x6c5552,.87,.81,1.1,2),(0xc5b48d,.81,0,2,2)]:
            quad(q(a,d,g),q(b,d,g),q(b,f,h),q(a,f,h),tint(c,1+.06*cos(a*2)))
        if j%5==2:
            porca(*q(a,.926,1.2),min(2.37,r*.049))
            quad(q(b,.95,1.21),q(b,.90,1.21),q(b+.26,.9,1.21),q(b+.26,.95,1.21),menta)
        for d in (1.06,1.19):grass(*q(b,d,0)[:2],.68,.9,.11)
    linhas=[
      [[(-.24,-.76),(-.24,.76)],[(.42,-.64),(.42,.64)],[(.42,-.21),(.79,-.21)]],
      [[(-.61,-.47),(.07,-.47),(.07,.48),(.55,.48)],[(-.55,-.22),(-.12,-.22),(-.12,.59)]],
      [[(-.69,-.34),(.69,-.34)],[(-.74,-.14),(.64,-.14)],[(-.02,-.14),(-.02,.8)]],
      [[(-.71,-.25),(-.22,-.25),(.18,.23),(.72,.23)],[(-.36,.67),(-.36,.24),(.43,-.64)]]]
    for linha in linhas[modelo]:
        for a,b in zip(linha,linha[1:]):
            dx,dy=b[0]-a[0],b[1]-a[1]
            f=.041/hypot(dx,dy)
            for c,d,z in [(cobre,1.42,2.14),(ferro,1,2.25),(breu,.48,2.31)]:
                quad(*[p(v+dy*f*k*d,w-dx*f*k*d,z) for (v,w),k in [(a,-1),(b,-1),(b,1),(a,1)]],c)


def fases():
    w,h=640,768
    margem=estrada((80,.47,[(330,0),(221,154),(86,295),(133,520),(83,783)]),
                    (79,.42,[(375,-16),(418,135),(522,290),(459,553),(308,775)]))
    trilhos(w,h,margem)
    paredao([(-23,206),(62,169),(90,130),(174,82),(211,50),(218,-42)],202,-61,2)
    paredao([(509,-42),(523,67),(613,99),(648,179),(702,205)],204,31,-6)
    floresta([(610,704),(542,759),(460,793)],49,2.4)
    floresta([(545,676),(607,586),(643,546)],17,1.5)
    for x,y in [(645,788),(571,831),(681,648)]:tree(x,y,1.3)
    lados=[[(5,235),(74,176),(162,115)],[(6,379),(51,466),(27,638),(10,719)],
           [(471,27),(515,113),(623,264),(609,444),(567,584)],
           [(611,654),(490,679),(419,716),(360,797)]]
    for linha in lados:
        franja(linha,.98,1.19)
        for a,b in zip(linha,linha[1:]):
            for k in range(max(1,round(hypot(a[0]-b[0],a[1]-b[1])/57))):
                x,y=entre(a,b,k/max(1,round(hypot(a[0]-b[0],a[1]-b[1])/57)))
                arbusto_orbital(x,y,rng.randint(2,4),u(.76,1.14))
    for x,y in [(90,196),(589,233),(33,504),(38,655),(422,716),(512,74)]:
        broto(x,y,1.24)
        esporo(x-12,y-3,49,13,0xef7da1)
    marca(183,312,29,-.91)
    salvar('panorama6',w,h)
    # 152. Depressão principal e extensão sudeste.
    marca(486,320,44,.03,1)
    marca(467,394,21,.13,0)
    def sulco(a,b,r):
        for s,z,c in [(r,2.41,ferro),(r*.72,2.55,0x9f8165)]:
            quad((a[0]-s,a[1],z),(a[0]+s,a[1],z),(b[0]+s,b[1],z),(b[0]-s,b[1],z),c)
    sulco((487,337),(468,386),6)
    salvar('panorama6a',w,h)
    # 153. Grupo noroeste, placa dupla e núcleo central.
    marca(259,212,48,-.82,2)
    marca(406,250,40,.41,0)
    marca(443,511,41,.82,3)
    marca(267,447,57,-.59,2)
    marca(263,376,21,-.82,1)
    sulco((263,379),(253,424),6)
    sulco((404,254),(475,304),5)
    for j in range(22):
        a=pi+j*pi/22
        b=a+pi/22
        def p(t,r,z):return 268+cos(t)*r,443+.53*r*sin(t),z
        for d,c,z in [(7,tinta,1.53),(4,bronze,1.68)]:
            quad(p(a,81+d,z),p(b,81+d,z),p(b,81-d,z),p(a,81-d,z),c)
    salvar('panorama6b',w,h)


if __name__=='__main__':
    fases()

