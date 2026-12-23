"""Dados de comércio do disco local. Carregado por exportar-campanha.py."""
import re
import numpy as np


def carregar(g):
    eventos, npc, ativar, fala, indices, r, un, pc = (
        g[k] for k in ("eventos", "npc", "ativar", "fala", "indices", "r", "un", "PC")
    )
    terrenos = r["terrenos"]
    inferior, superior = eventos(216), eventos(217)
    assert eventos(189)[54] == (64846, 64072, 1954, 0, 55371, 65280, 254)
    assert inferior[254][:9] == (25, 0, 206, 64, 211, 64, 213, 64, 252)
    assert inferior[83] == (25, 13, 794, 24, 4624, 25, 254, 64845, 2048, 23, 219, 51, 254)
    assert indices(inferior[82], (43, 50000, 0)) and indices(inferior[82], (40, 289))
    assert indices(ativar(216)[1], (36, 2414, 25, 0, 255, 139, 366))
    assert superior[51] == (55371, 65281, 254)
    assert np.array_equal(terrenos[180].hom, terrenos[189].hom)
    lin, col = np.where(terrenos[189].grade == 54)
    assert len(lin) == 9
    def balcao(mapa, flags, horas, primeira):
        script = ativar(mapa)[1]
        atendentes = []
        for i, (flag, hora) in enumerate(zip(flags, horas)):
            assert indices(script, (25, 0, flag, 129, primeira+i))
            assert indices(script, (25, 0, primeira+i, 138, hora*256+107))
            atendentes.append(dict(**npc(mapa, i)[0], flag=flag, turno=hora, visita=primeira+i))
        return atendentes
    terreo = balcao(216, (231,245,233,247), (12,6,0,18), 65)
    andar = balcao(217, (211,252,213,206), (0,6,12,18), 70)
    def estoque(script, pos):
        # As flags temporárias 384..511 marcam os itens à venda.
        produtos = []
        while script[pos] == 28:
            id = script[pos+1] - 384
            assert 0 <= id < 128
            produtos.append(id)
            pos += 2
        return sorted(produtos)
    venda = inferior[81]
    prateleiras = [estoque(venda, p) for p in (1108,1170,1232,1300)]
    exclusivos = [estoque(venda,p)[0] for p in (1134,1142,1150,1158)]
    especiais = [estoque(superior[5],p) for p in (883,903,923,951)]
    assert list(map(len, prateleiras)) == [10,12,15,19]
    assert list(map(len, especiais)) == [2,2,4,3] and exclusivos == [9,3,12,10]
    assert indices(eventos(125)[5], (7728, 42, 1500, 0))
    assert indices(eventos(131)[81], (47, 254)) and indices(eventos(168)[254], (16687, 65307))
    # DG.SCN 219/51. Dois sorteios de limites inclusivos, grupo e carta.
    base, s = g["script_externo"](219,51)
    assert s[169:174] == (43,100,0,36,25454)
    grupos = []
    nomes = ["Treinador"]
    for i, offset in enumerate((215,386,998,1736,2037)):
        k = 174 + 8*i
        assert s[k:k+2] == (25,11) and s[k+6:k+8] == (22,offset*2+14)
        assert s[offset] == 36
        qtd = (s[offset+1] >> 8) + 1
        grupos.append([s[k+2] >> 8, len(nomes), qtd])
        for n in range(qtd):
            j = offset + 2
            assert s[j:j+3] == (25, 11, n*256+110)
            assert s[j+6:j+9] == (47+len(nomes)*256, 64795, 26)
            texto = fala(s,j+8)
            nomes.append(re.sub(r"^(?:It's a |An? )| Card!?$", "", texto))
            offset = (s[j+4]-14)//2 - 2
    nomes.append("Machinedramon")
    assert len(nomes) == 66 and nomes[30] == "Meramon"
    assert grupos == [[0,1,5],[2,6,20],[9,26,25],[29,51,10],[99,61,4]]
    with r["DISC"].open("rb") as f:
        arte = r["Disc"](f)["CARD/CARD.ALL"]
    assert len(arte) == 66*28672
    for p in range(0, len(arte), 28672):
        assert un("3I",arte,p) == (16,9,524)
        assert un("I4H",arte,p+532)[-2:] == (75,180)
    (pc/"recursos/dados/cartas.tim").write_bytes(arte)
    precos = un("5I",g["exe"],655300)
    fichas = [un("BBH",g["exe"],655320+i*4) for i in range(66)]
    assert precos == (5000,1500,500,100,50)
    assert all(fichas[i][1] == j for j, (_,primeira,n) in enumerate(grupos)
               for i in range(primeira,primeira+n))
    assert fichas[0] == fichas[65] == (0,5,0)
    assert eventos(70)[51][:8] == (26917,25,10,3946,141,7786,24,630)
    assert indices(eventos(131)[81], (43,500,0,3940))
    assert indices(eventos(131)[82], (28,385,28,389,28,406,28,423))
    # O quarteirão da loja usa a planta de TWNB10. Restringir a mudança
    # à esquina e manter as saídas originais de TWNB01.
    praca = terrenos[180].grade
    yy, xx = np.indices(praca.shape)
    piso = (terrenos[189].grade == 128) & (praca == 0) & (xx<=45) & (yy<=38)
    trechos = []
    for y in range(39):
        for x in np.flatnonzero(piso[y] & ~np.roll(piso[y],1)):
            fim = x
            while fim < 99 and piso[y, fim+1]:
                fim += 1
            trechos.append([y,int(x),int(fim)])
    assert sum(b-a+1 for y,a,b in trechos) == int(piso.sum())
    return dict(porta=np.stack([col,lin],axis=1).tolist(), terreo=terreo, andar=andar,
        bloqueios=trechos, mercadores=[npc(131,i)[0] for i in range(2)],
        piximon=npc(216,4)[0], punimon=npc(216,5)[0], ninjamon=npc(217,4)[0],
        prateleiras=prateleiras, exclusivos=exclusivos, especiais=especiais,
        cartas=dict(base=base, preco=s[170], grupos=grupos, nomes=nomes, precos=precos, fichas=fichas))
