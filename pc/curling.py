"""Missão e prêmios de Penguinmon. Parte de exportar-campanha.py."""


def extrair(g):
    un, scn, eventos, npc, ativar, indices, fala = (
        g[k] for k in ("un", "scn", "eventos", "npc", "ativar", "indices", "fala")
    )
    entrada = npc(134, 0)[0]
    assert (entrada["id"], entrada["evento"]) == (57, 6)
    assert eventos(134)[6] == (30, 369, 23, 206, 6, 254)
    assert eventos(134)[10] == (23, 206, 10, 254)
    assert indices(eventos(235)[6], (23, 206, 7))
    assert indices(eventos(235)[11], (23, 206, 12))
    assert indices(ativar(235)[1], (36, 1902, 25, 0, 227, 139, 110))
    assert indices(eventos(180)[57], (25, 0, 50, 24, 7718, 25, 57163, 65281))
    assert indices(eventos(208)[51], (25, 0, 257, 24, 220, 25, 60235, 65280))
    base = un("I", scn, 206 * 4)[0]
    tam = un("H", scn, base)[0]
    tab = dict(un("2H", scn, base + i) for i in range(2, tam - 2, 4))

    def bloco(k):
        return un("590H" if k != 6 else "1109H", scn, base + tab[k])

    convite = bloco(6)
    assert indices(convite, (25, 1, 257, 129, 357))
    assert indices(convite, (28, 357)) and indices(convite, (28, 92))
    assert indices(bloco(10), (28, 257, 31, 257))
    for k in (10, 11, 12):
        assert indices(bloco(k), (25, 8, 633)) and indices(bloco(k), (28, 372))
    peixes = []
    for k in (6, 7):
        s = bloco(k)
        grupo = [s[i+1] >> 8 for i in range(len(s)-1)
                 if s[i] in (8, 72) and s[i+1] & 255 == 254 and s[i+1] != 65534]
        assert grupo == list(range(62, 68))
        peixes = grupo

    def premios(k, n):
        s = bloco(k)
        i = indices(s, (36, 12646))[0] + 2
        valores = []
        for _ in range(n):
            assert s[i:i+2] == (25, 11) and s[i+2] & 255 == 102
            assert s[i+5:i+7] == (25, 40) and s[i+7] >> 8 == 1
            valores.append([s[i+2] >> 8, s[i+7] & 255])
            i += 12
        assert valores[-1][0] >= 49
        return valores

    def linha(k, i, ator, texto, fim=False):
        s = bloco(k)
        return dict(ator=ator, texto=texto, original=fala(s, i),
                    offset=base+tab[k]+i*2, final=fim)

    falas = [
        linha(6, 11, 57, "Quer disputar uma partida? Se ganhar, faço o que você quiser!"),
        linha(6, 94, 0, "Partida de quê?"),
        linha(6, 117, 57, "Curling Digimon! Lá dentro eu explico como se joga."),
        linha(6, 180, 0, "E se eu perder?"),
        linha(6, 212, 57, "Na primeira vez, nada. Da próxima, você me dá um peixe antes de jogar."),
        linha(6, 287, 0, "Se eu ganhar, você vem comigo para a cidade. Combinado?"),
        linha(6, 363, 57, "Combinado! Vamos entrar."),
        linha(10, 248, 57, "Incrível! É a primeira vez que perco uma partida.", True),
        linha(10, 300, 0, "Então venha comigo para a cidade, como prometeu.", True),
        linha(10, 358, 57, "Promessa é promessa. Aliás, já sei até o que vou fazer por lá!", True),
        linha(10, 473, 255, "Penguinmon entrou para a cidade!  +1 de prosperidade", True),
    ]
    marco = dict(**entrada, nome=g["catalogo"][57], especie=57, flag=257, pontos=1,
                 exclusivo=False, vitorias=0, falas=falas)
    # Coordenadas da pista são projetadas pela mesma câmera do MAP em FRZL17.
    h = g["r"]["proj"](g["r"]["mapas"][136][2])
    dados = dict(arena=[npc(235, i)[0] for i in range(2)],
                 peixes=peixes, premios=[premios(11, 6), premios(12, 8)],
                 projecao=[float(x) for x in h.flat])
    assert [a["id"] for a in dados["arena"]] == [176, 149]
    return dados, marco
