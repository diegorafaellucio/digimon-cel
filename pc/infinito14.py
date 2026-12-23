"""MGEN14 • Cruzamentos da torre, área 229. Gerar com python -B pc/infinito14.py."""
from infinito_base import plataforma
from loja2 import salvar


def gerar():
    # Duas pilhas sob o cruzamento frontal. Furos nas extremidades diagonais.
    pilhas=[(18,66,-2),
            (26,66,-1),
            (26,66,-2),
            (26,66,-3),
            (34,50,-4),
            (50,50,-5),
            (66,66,-1),
            (66,66,-2),
            (34,34,-5)]
    # O MAP usa piso 0 mesmo nos portais. A distinção visual abaixo
    # segue o TFS. Os códigos locais não criam rotas na campanha.
    portais={(18,10):52, (74,66):51}
    w,h=plataforma(14,pilhas=pilhas,vermelho=(52,),detalhes=portais)
    salvar("infinito14",w,h)


if __name__=="__main__":
    gerar()
