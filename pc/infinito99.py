"""MGEN99 · Arena do cume. A entrada de dois módulos fica ao sul."""
from fabrica6 import salvar
from infinito_base import camera
from infinito_alto import cidade,cristal


def construir():
    w,h,p,g=camera(99)
    cidade(99,p,w,h)
    # A arena tem 10 x 12 peças. Preservar os dois lados do V de disparo
    # do encontro em cota zero, sem os tratar como portais.
    piso={(x,y) for x in range(30,70,4) for y in range(32,80,4)}
    piso.update((x,y) for x in [46,50] for y in (80,84))
    for x,y in sorted(piso):
        borda=sum(1<<i for i,(u,v) in enumerate([(0,-4),(4,0),(0,4),(-4,0)])
                  if (x+u,y+v) not in piso)
        cristal(p,x,y,borda,0x172337 if y>=48 else 0x123438)
    salvar('infinito99',w,h)


if __name__=='__main__':
    construir()
