"""MGEN16 • Câmara dos três portais, área 231. Gerar com python -B pc/infinito16.py."""
from infinito_base import plataforma
from loja2 import salvar


def gerar():
    # A mesma moldura verde aparece no vazio central e na lateral direita.
    pilhas=[(26,50,-1),
            (34,58,-4),
            (50,50,-4),
            (58,42,-3),
            (74,50,-1)]
    # O MAP usa piso 0 mesmo nos portais. A distinção visual abaixo
    # segue o TFS. Os códigos locais não criam rotas na campanha.
    portais={(34,50):52, (50,42):51, (66,50):51}
    w,h=plataforma(16,pilhas=pilhas,vermelho=(52,),detalhes=portais)
    salvar("infinito16",w,h)


if __name__=="__main__":
    gerar()
