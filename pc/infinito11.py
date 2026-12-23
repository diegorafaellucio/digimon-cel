"""MGEN11 • Ponte dos circuitos, área 226. Gerar com python -B pc/infinito11.py."""
from infinito_base import plataforma
from loja2 import salvar


def gerar():
    # Os três caminhos do tabuleiro se encontram na ponte central.
    w,h=plataforma(11,vermelho=(52,))
    salvar("infinito11",w,h)


if __name__=="__main__":
    gerar()
