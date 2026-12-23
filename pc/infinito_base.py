"""Geometria das plataformas do Monte Infinito, em unidades do MAP.

O arquivo de rotas do PC guarda a projeção de câmera e a grade original
das salas. Cada quadrado do labirinto ocupa 8 × 8 células de 100 unidades.
As três componentes da câmera permitem projetar também os andares de baixo.
"""
from functools import lru_cache
from math import sqrt,hypot
from pathlib import Path
import struct


@lru_cache(None)
def camera(numero):
    """Largura, altura, projetor da grade em vértices scene e grade de 100 linhas."""
    arq=Path(__file__).resolve().parent/"recursos/ilha/rotas.bin"
    nome=f"MGEN{numero:02d}".encode()
    with arq.open("rb") as f:
        marca,total=struct.unpack("<4sH",f.read(6))
        assert marca==b"DWI1"
        for _ in range(total):
            _,w,h,codigo=struct.unpack("<3H12s",f.read(18))
            matriz=struct.unpack("<9f",f.read(36))
            f.seek(36+88,1)
            grade=f.read(10000)
            f.seek(f.read(1)[0]*19,1)
            if codigo.rstrip(b"\x00")==nome:break
        else:raise ValueError(nome)
    a,b,c,d,e,f,g,h1,i=matriz
    # Duas direções ortogonais no plano de chão. Retirando o centro
    # ótico e a distância focal, o produto vetorial dá o eixo vertical.
    x,y=a-g*w/2,d-g*h/2
    u,v=b-h1*w/2,e-h1*h/2
    lente=round(hypot(x,y)/sqrt(10000-g*g))
    vx=(y*h1-g*v)/100
    vy=(g*u-x*h1)/100
    vz=(x*v-y*u)/(100*lente*lente)
    def ponto(col,lin,andar=0):
        t=-8*andar
        den=g*col+h1*lin+i+vz*t
        px=(a*col+b*lin+c+(vx+w*.5*vz)*t)/den
        py=(d*col+e*lin+f+(vy+h*.5*vz)*t)/den
        z=andar*96
        return px,py+.8*z,z
    return w,h,ponto,tuple(grade[l*100:l*100+100] for l in range(100))


def blocos(numero):
    """Canto de cada peça jogável e predominância de terreno ou portal."""
    _,_,_,g=camera(numero)
    saida={}
    for lin in range(2,98,8):
        for col in range(2,98,8):
            trecho=b"".join(row[col:col+8]for row in g[lin:lin+8])
            codigo=max(set(trecho),key=trecho.count)
            if codigo!=128:saida[col,lin]=codigo
    return saida


def tela(p):
    return p[0],p[1]-.8*p[2]


def cantos(ponto,x,y,andar=0):
    v=[ponto(x+i,y+j,andar) for i,j in [(0,0),(8,0),(8,8),(0,8)]]
    k=max(range(4),key=lambda i:v[(i+1)%4][0]-v[i][0])
    return v[k:]+v[:k]


def plataforma(numero,pilhas=(),vermelho=(52,),detalhes=()):
    """Desenha fundo, platôs, portais e pilhas inferiores. Não grava arquivos.

    Chame uma vez por arquivo e depois use salvar(nome, largura, altura).
    pilhas: (coluna, linha, andar negativo) para cada cubo de suporte.
    vermelho: códigos das células com portal de chegada. detalhes: dicionário
    (col,lin) -> código para os portais controlados por eventos. Passe 128
    para omitir uma peça da grade.
    """
    from infinito_alto import circuito
    from infinito_salas import fundo,portal
    w,h,ponto,g=camera(numero)
    chao=blocos(numero)
    for q,k in dict(detalhes).items():
        if k==128:chao.pop(q,None)
        else:chao[q]=k
    fundo(w,h,variante=numero)
    ocupados={(i,j,0) for (i,j),k in chao.items() if k==0 or k in vermelho}
    ocupados.update(pilhas)
    for x,y,z in sorted(ocupados,key=lambda p:(p[2],p[1],p[0])):
        ct=[(x+i,y+j)for i,j in [(0,0),(8,0),(8,8),(0,8)]]
        cima=[ponto(*q,z)for q in ct]
        baixo=[ponto(*q,z-1)for q in ct]
        if (x,y,z+1) not in ocupados:
            tipo=3 if z==0 and chao[x,y] in vermelho else 0
            if z<0 and (numero==1 or 12<=numero<=16):tipo=2
            rot=(7*x//8+5*y//8+numero*3+z*5)%4
            circuito(*cantos(ponto,x,y,z),face=tipo,rot=rot)
        for i,(dx,dy) in enumerate(((0,-8),(8,0),(0,8),(-8,0))):
            if (x+dx,y+dy,z) in ocupados:continue
            j=(i+1)%4
            a,b,c,d=cima[j],cima[i],baixo[i],baixo[j]
            x0,y0=tela(a)
            x1,y1=tela(b)
            x2,y2=tela(d)
            if (x1-x0)*(y2-y0)-(y1-y0)*(x2-x0)<1:continue
            face=1 if y0>y1 else 2
            if z<0 and numero>6:face=4
            circuito(a,b,c,d,face=face,rot=(i+x//8+z+numero)%4)
    for (x,y),k in chao.items():
        if k:portal(*cantos(ponto,x,y),vermelho=k in vermelho)
    return w,h


def reticula(numero,trechos):
    """Prolongamentos suspensos da grade original no horizonte.

    Cada trecho dá a origem, quantidade de colunas e de fileiras de
    cubos vazados. Projetamos pela mesma lente do caminho e acomodamos
    os fios em uma faixa distante do plano de colisão dos personagens.
    """
    from infinito_salas import fio,projetar
    from scene import tint,quad
    w,h,ponto,_=camera(numero)
    ligacoes=set()
    for x,y,colunas,linhas in trechos:
        for i in range(colunas+1):
            for j in range(linhas+1):
                for k in range(2):
                    a=(x+8*i,y+8*j,k)
                    if i<colunas:ligacoes.add((a,(a[0]+8,a[1],k)))
                    if j<linhas:ligacoes.add((a,(a[0],a[1]+8,k)))
                    if k==0:ligacoes.add((a,(*a[:2],1)))
    def no(q):
        return projetar(*tela(ponto(*q)),-468+19*q[2])
    for n,(a,b) in enumerate(sorted(ligacoes)):
        u,v=no(a),no(b)
        if a[2]!=b[2]:cor=0x3baf67
        else:cor=(0x67f88a,0x37ad79)[a[2]]
        escala=.58+.4*((n*37)%11)/10
        fio(u,v,.92,tint(cor,escala))
        if (n+numero)%5==3:
            x,y,z=u
            quad((x,y-1.7,z+.1),(x+1.5,y,z+.1),
                 (x,y+1.7,z+.1),(x-1.5,y,z+.1),0x93f5c3)

