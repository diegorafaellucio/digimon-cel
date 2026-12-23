"""MGEN10 · Terraço de Megadramon. Rodar com python -B pc/infinito10.py."""
from infinito_base import plataforma
from fabrica6 import salvar


def construir():
    # As peças do gatilho 53 continuam no mesmo plano que o jogador.
    # O pátio comporta os dois grupos de inimigos alternados pelo evento.
    pilhas=[(26,58,-2),(42,58,-2),(58,58,-2),(58,58,-3),
            (34,26,-2),(34,26,-3),(42,34,-1)]
    w,h=plataforma(10,pilhas=pilhas)
    salvar("infinito10",w,h)


if __name__=="__main__":
    construir()
