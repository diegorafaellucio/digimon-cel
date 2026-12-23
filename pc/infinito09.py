"""MGEN09 · Pontes suspensas. Rodar com python -B pc/infinito09.py."""
from infinito_base import plataforma
from fabrica6 import salvar


def construir():
    # Blocos soltos no fundo do poço e apoios da plataforma sudoeste.
    pilhas=[(34,50,-4),(50,50,-5),(50,50,-6),(50,34,-3),(34,34,-3),
            (18,66,-2),(26,66,-1),(26,66,-2),(26,66,-3),(18,58,-4),
            (18,58,-5),(26,26,-1),(58,26,-1)]
    w,h=plataforma(9,pilhas=pilhas)
    salvar("infinito09",w,h)


if __name__=="__main__":
    construir()
