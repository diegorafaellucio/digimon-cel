"""TUNN07_3, leito solidificado. Gerar com python -B pc/tunel7c.py.

O acesso 110 sobe à passarela. O chão da câmara liga o trecho ao sul
à passagem 112 no extremo leste. A cena dispensa o arquivo tunel7b.mesh.
"""
from tunel7b import gerar

if __name__=='__main__':
    gerar(inferior=True)

