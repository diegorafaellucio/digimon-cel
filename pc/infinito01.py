"""MGEN01, área 166. Portal de entrada do Monte Infinito."""
from infinito_base import plataforma,reticula
from loja2 import scene,salvar


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    # A pilha sob o ramo oeste prolonga o cubo. Os avulsos aparecem em cobre,
    # inclusive o primeiro da frente, separado do platô andável.
    apoios=(
        (26,50,-1),
        (26,50,-3),
        (34,50,-4),
        (26,50,-5),
        (18,50,-6),
        (42,42,-5),
        (66,58,-1),
        (50,26,-6),
        (66,18,-6),
    )
    w,h=plataforma(1,pilhas=apoios)
    reticula(1,((-22,2,7,3),(2,-14,8,2),(26,2,2,1),(34,74,1,1)))
    salvar("infinito01",w,h)


if __name__=="__main__":
    montar()
