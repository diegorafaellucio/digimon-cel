"""MGEN17 • Circuito esquecido, área 256. Gerar com python -B pc/infinito17.py."""
from infinito_base import plataforma
from loja2 import salvar


def gerar():
    # Sala sem ID no executável USA. O Atlas reserva o número 256.
    # O MAP usa piso 0 mesmo nos portais. A distinção visual abaixo
    # segue o TFS. Os códigos locais não criam rotas na campanha.
    portais={(42,42):52, (82,26):51}
    w,h=plataforma(17,vermelho=(52,),detalhes=portais)
    salvar("infinito17",w,h)


if __name__=="__main__":
    gerar()
