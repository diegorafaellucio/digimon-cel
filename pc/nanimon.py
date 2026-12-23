"""Nanimon e os chaveiros. Uma visita por mapa, um único marco na ilha."""


def carregar(g):
    marco = next(m for m in g["MARCOS"] if m["flags"] == [253])
    assert marco["pontos"] == 1
    locais = []
    # MAPHEAD seleciona o ator 171, distinto do parceiro de espécie 53.
    for area, k, cond, pergunta, resposta in [
        (113, 0, [248], "Quem é você?", "Quem é você!"),
        (48, 6, [150], "Quem é você?", "Quem sou eu? Quem é você?"),
        (86, 1, [313, 208], "Hein? Quem é você?!", "Quem sou eu? Quem é você?!"),
        (220, 2, [330], "Quem está aí?!", "Quem é você?!"),
        (151, 1, [350], "Como? Quem é você?", "Quem sou eu? Quem é você?!"),
    ]:
        n, _ = g["npc"](area, k)
        assert n["id"] == 171
        base = g["inicio"](area, n["evento"])
        seq = g["eventos"](area)[n["evento"]]
        # O último evento da tabela pode conter dados da seção seguinte.
        s = seq[:seq.index(254)]
        flag = s[-1]
        assert flag == 333 + len(locais) and s[-4:-1] == (31, 277, 28)
        off, ativar = g["ativar"](area)
        c = (25, 0, cond[0], 129, flag)
        if len(cond) == 2:
            c += (128, cond[1])
        i = g["indices"](ativar, c)[0]
        assert ativar[i+len(c)+3:i+len(c)+6] == (43846, 43847, k)
        prosperidade = base + 2 * (g["indices"](s, (28, 253, 31, 257))[0] + 2)
        assert prosperidade in marco["offsets"]
        # Estatística 21 antes do incremento. As comparações são 0 e 4.
        for valor, premio in ((0, 47), (4, 48)):
            assert g["indices"](s, (25, 8, 21 + 256 * valor, 24))
            assert g["indices"](s, (28, premio))
        falas = []
        for j in g["indices"](s, (26,)):
            original = g["fala"](s, j).replace("\x01\x04", "")
            falas.append(dict(original=original, offset=base+j*2))
        assert len(falas) == 4 and "twenty" in falas[2]["original"]
        # Em OMOC08 o original repete a mensagem de 20. A flag 48 é a mesma.
        assert ("thirty" in falas[3]["original"]) == (area != 151)
        virar = g["indices"](s, (256 * n["evento"] + 77, 1276))[0]
        assert s[virar:virar+32:4] == (256 * n["evento"] + 77,) * 8
        assert s[virar+32] == 256*n["evento"] + 78
        x,z = (v-65536 if v>32767 else v for v in s[virar+33:virar+35])
        locais.append(dict(n, exige=cond, flag=flag, pergunta=pergunta, resposta=resposta,
                           maphead=off+2*i, inicio=base, prosperidade=prosperidade,
                           fuga=g["ponto"](area,x,z), falas=falas))
    # As cinco rotas alternativas correspondem ao mesmo ponto na contagem.
    p = locais[0]
    unico = {key: p[key] for key in ("id", "area", "ang", "indice", "evento", "p", "inicio", "maphead", "prosperidade")}
    return locais, dict(unico, mapa=", ".join(n["mapa"] for n in locais),
                        nome=marco["nomes"][0], especie=53, flag=253, pontos=1,
                        exclusivo=False, vitorias=0, batalhas=[], falas=[])
