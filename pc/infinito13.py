"""MGEN13 • Anel dos circuitos, área 228. Gerar com python -B pc/infinito13.py."""
from infinito_base import plataforma
from loja2 import salvar


def gerar():
    # O centro do anel abre para a segunda galeria de blocos.
    pilhas=[(58,26,-5),
            (66,58,-1),
            (26,50,-4),
            (34,50,-4)]
    w,h=plataforma(13,pilhas=pilhas,vermelho=(52,))
    salvar("infinito13",w,h)


if __name__=="__main__":
    gerar()
