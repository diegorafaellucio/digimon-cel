"""MGEN04, área 212. Terraço dos portais do Monte Infinito."""
from infinito_base import plataforma,reticula
from loja2 import scene,salvar


def montar():
    scene._faces.clear()
    scene._shadows.clear()
    # Plataforma compacta de nível único. A gaiola no alto fica aberta
    # sobre o poço e a projeção do fundo é visível por dentro dela.
    w,h=plataforma(4)
    reticula(4,((18,50,2,2),(74,58,1,1),(18,10,2,2)))
    salvar("infinito04",w,h)


if __name__=="__main__":
    montar()
