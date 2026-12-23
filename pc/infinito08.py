"""MGEN08 · Plataformas cruzadas. Rodar com python -B pc/infinito08.py."""
from infinito_base import plataforma
from fabrica6 import salvar


def construir():
    # Suportes dos degraus oeste e sudeste. A borda externa não liga
    # a terceira fileira ao funil, que só admite entrada pelo norte.
    pilhas=[(26,42,-1),(50,50,-1)]
    w,h=plataforma(8,pilhas=pilhas)
    salvar("infinito08",w,h)


if __name__=="__main__":
    construir()
