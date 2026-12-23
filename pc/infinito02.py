"""MGEN02, área 167. Anel de circuitos do Monte Infinito."""
from math import sin,cos
from infinito_base import camera,plataforma,reticula
from infinito_salas import fio,projetar
from loja2 import scene,salvar


def anel():
    # Os barramentos rosa acompanham o arco do poço visível sob os cubos.
    for i,r in enumerate((230,234,238,242,288,294,326,330,334,379,385,436)):
        def v(t):
            return projetar(395+r*cos(t),797-r*sin(t),-482)
        for j in range(84):
            k=.04*j
            if k<.25 or k>2.90 or (j+13*(i//3))%23<2:continue
            fio(v(k),v(k+.0405),1.1,0x9a326b if i<6 else 0x5b376e)


def cantoneira():
    # Uma única célula da extremidade, parcialmente recortada pela câmera,
    # é bloqueada no MAP. Acabamento de metal em vez de trilhas nesse ponto.
    ponto=camera(2)[2]
    def p(x,y):
        a,b,_=ponto(18+x,49+y)
        return a,b+1.2,1.5
    scene.quad(p(0,0),p(1,0),p(1,1),p(0,1),0x1a3645)
    fio(p(.15,.15),p(.83,.15),1.2,0xe6cc75)
    fio(p(.83,.15),p(.83,.85),1.2,0xf69534)


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    # O arco central é vazado. O destino, à esquerda do vão, está
    # sobre a gaiola verde. É a única inversão do sentido neste trecho.
    apoios=(
        (34,18,-2),
        (34,26,-3),
        (34,34,-3),
        (42,18,-1),
        (50,26,-1),
        (50,34,-2),
        (50,42,-2),
        (42,50,-1),
    )
    w,h=plataforma(2,pilhas=apoios,vermelho=(51,))
    reticula(2,((10,66,2,1),(66,66,2,1),(10,2,2,1)))
    anel()
    cantoneira()
    salvar("infinito02",w,h)


if __name__=="__main__":
    montar()
