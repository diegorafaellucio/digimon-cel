"""MGEN05, área 219. Circuito em zigue-zague do Monte Infinito."""
from infinito_base import plataforma,reticula
from loja2 import scene,salvar


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    # Entre os ramos da passagem aparece só parte da face verde de baixo.
    # A parede mais próxima em cada ramo continua no nível jogável.
    apoios=(
        (34,34,-1),
        (42,34,-2),
        (50,34,-1),
    )
    w,h=plataforma(5,pilhas=apoios)
    reticula(5,((2,18,2,2),(34,66,2,1),(82,50,1,2)))
    salvar("infinito05",w,h)


if __name__=="__main__":
    montar()
