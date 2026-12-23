"""MGEN15 • Labirinto suspenso, área 230. Gerar com python -B pc/infinito15.py."""
from infinito_base import plataforma
from loja2 import salvar


def gerar():
    # A câmera vê o fundo do poço através de uma fresta entre as alas.
    pilhas=[(26,34,-5)]
    # O MAP usa piso 0 mesmo nos portais. A distinção visual abaixo
    # segue o TFS. Os códigos locais não criam rotas na campanha.
    portais={(18,42):52, (74,66):51}
    w,h=plataforma(15,pilhas=pilhas,vermelho=(52,),detalhes=portais)
    salvar("infinito15",w,h)


if __name__=="__main__":
    gerar()
