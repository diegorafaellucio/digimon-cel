"""MGEN98 · Passarela do cume e antecâmara de MetalGreymon."""
from fabrica6 import salvar,quad
from infinito_base import camera
from infinito_alto import cidade,cristal
from infinito_salas import portal,fio


def construir():
    w,h,p,g=camera(98)
    cidade(98,p,w,h)
    # Escada de larguras 2–6–2–4. O mapa da licença USA reserva as
    # fileiras 34 e 35 para o evento, dentro do segundo patamar.
    secoes=[(0,12,1),(12,20,3),(20,28,1),(28,36,2),(36,44,1),
            (44,52,2),(52,60,1),(60,68,2),(68,80,3),(80,84,2),(84,92,1)]
    piso={(x,y) for a,b,l in secoes for y in range(a,b,4)for x in range(46-4*l,46+4*l,4)}
    for x,y in sorted(piso):
        b=sum(1<<i for i,(u,v) in enumerate([(0,-4),(4,0),(0,4),(-4,0)])
              if (x+u,y+v) not in piso)
        cristal(p,x,y,b,0x0d2631)
    # Saída vermelha; a grade de energia deixa ver a cidade entre os aros.
    cantos=[p(x,y) for x,y in [(42,92),(50,92),(50,100),(42,100)]]
    quad(*cantos,0x110f27)
    for j in range(4):
        fio(cantos[j-1],cantos[j],1.45,0xfe4e34)
    for x in (42,50):
        for dx in [-1.08,-.79,.79,1.08]:
            fio(p(x+dx,91.6),p(x+dx,93),.93,0xeaffec)
        fio(p(x-1.08,91.6),p(x+1.08,91.6),1.96,0xecffca)
    portal(*cantos,vermelho=True)
    salvar('infinito98',w,h)


if __name__=='__main__':
    construir()
