"""MGEN12 • Galeria suspensa, área 227. Gerar com python -B pc/infinito12.py."""
from infinito_base import plataforma
from loja2 import salvar


def gerar():
    # Pilares inferiores visíveis sob as passarelas e o funil do leste.
    pilhas=[(26,50,-1),
            (26,50,-4),
            (34,50,-4),
            (50,42,-5),
            (58,50,-2),
            (66,58,-1),
            (66,26,-5)]
    w,h=plataforma(12,pilhas=pilhas,vermelho=(51,))
    salvar("infinito12",w,h)


if __name__=="__main__":
    gerar()
