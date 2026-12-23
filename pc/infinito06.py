"""MGEN06, área 247. Ponte suspensa do Monte Infinito."""
from infinito_base import plataforma,reticula
from loja2 import scene,salvar


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    # Na cabeça da ponte ficam dois apoios desencontrados e outra placa sob
    # o bordo. A linha de evento 53 atravessa o caminho sem criar um portal.
    apoios=(
        (26,42,-1),
        (34,34,-1),
        (34,42,-2),
    )
    w,h=plataforma(6,pilhas=apoios)
    reticula(6,((-22,18,5,2),(10,2,8,2),(50,-6,4,1),(74,2,1,2),(26,74,1,1)))
    salvar("infinito06",w,h)


if __name__=="__main__":
    montar()
