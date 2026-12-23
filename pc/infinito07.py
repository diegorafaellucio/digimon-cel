"""MGEN07 · Travessia inclinada. Rodar com python -B pc/infinito07.py."""
from infinito_base import plataforma
from fabrica6 import salvar


def construir():
    # Duas colunas no vão do U e dois cubos de apoio a meia altura.
    pilhas=[(34,34,-1),(34,34,-2),(42,26,-1),(50,26,-1),(50,34,-2),(42,26,-3)]
    w,h=plataforma(7,pilhas=pilhas)
    salvar("infinito07",w,h)


if __name__=="__main__":
    construir()
