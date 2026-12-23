"""MGEN03, área 210. Passarela inclinada do Monte Infinito."""
from infinito_base import plataforma,reticula
from loja2 import scene,salvar


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    # Escorço forte na diagonal. O pilar esquerdo continua duas alturas
    # sob o piso e o cubo contíguo reaparece no último degrau.
    apoios=(
        (26,42,-1),
        (74,42,-1),
        (74,42,-2),
        (74,34,-3),
    )
    w,h=plataforma(3,pilhas=apoios)
    reticula(3,((-22,2,4,4),(2,-6,5,3),(42,-6,1,1),(82,58,1,1)))
    salvar("infinito03",w,h)


if __name__=="__main__":
    montar()
