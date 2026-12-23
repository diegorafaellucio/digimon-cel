"""python -B pc/coleta.py  |  python -B pc/coleta.py --verificar

Extrai a seção de entrada 254 dos mapas do disco USA. MAPHEAD.SCN liga o
mapa ao script em DG.SCN. Os offsets gravados apontam para os sorteios
nesse último arquivo. A grade e a projeção são as do próprio MAP.

Referências para os opcodes, testes de PSTAT e centro de uma célula:
https://github.com/jype0/dw_decomp/blob/main/include/dw/script.h
https://github.com/jype0/dw_decomp/blob/main/src/main/script_interp.c
https://github.com/jype0/dw_decomp/blob/main/src/main/item.c
"""
import json
import runpy
import sys
from collections import Counter
from pathlib import Path

import numpy as np

PC = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
ilha = runpy.run_path(str(PC / "exportar-ilha.py"))
scn, head, un = (ilha[k] for k in ("scn", "head", "unpack"))
terrenos, nomes = ilha["terrenos"], ilha["names"]
destino = PC / "recursos/dados/coleta.json"


def entrada(area):
    if area > 255:
        return 0, ()
    h = un("H", head, (area + 1) * 4)[0]
    op, sid, mapa = un("3H", head, h)
    if op != 251 or mapa != area:
        return 0, ()
    base = un("I", scn, 4 * sid)[0]
    tamanho = un("H", scn, base)[0]
    blocos = [un("2H", scn, base + p) for p in range(2, tamanho - 2, 4)]
    for i, (evento, pos) in enumerate(blocos):
        if evento != 254:
            continue
        # O último setor contém sobras de outros mapas em RAM. Em TUNN07_2,
        # por exemplo, a seção tem apenas uma instrução de fim.
        if i + 1 == len(blocos):
            assert un("H", scn, base + pos)[0] in (254, 255), area
            return 0, ()
        fim = blocos[i + 1][1]
        return base, un(f"{(fim-pos)//2}H", scn, base + pos)
    return 0, ()


def ponto(area, item, x, y):
    m = terrenos[area]
    assert 0 <= x < 100 and 0 <= y < 100
    u, v = ilha["uv"](m.hom, x + 0.5, y + 0.5)
    pos = [round(float(u), 3), round(float(v), 3)]
    # Nem toda célula do PS1 é transitável. Verificar que o ponto original
    # cabe no alcance da coleta sem deslocar o objeto para outra célula.
    distancia = np.linalg.norm(m.xy - pos, axis=1).min()
    out = dict(item=item, celula=[x, y], pos=pos)
    if not (0 <= u < m.w and 0 <= v < m.h and distancia < 44):
        # Uma célula de MIST04 está fora da tela até no MAP original.
        # Em GCAN02 e FRZL15 a célula pertence a uma ilha de piso que o
        # passeio não conecta. Conservar no relatório sem exibir item preso.
        out["inacessivel"] = True
    return out


def ler(area):
    base, s = entrada(area)
    if not s:
        return []
    inicio = un("H", scn, base + 4)[0]
    assert un("H", scn, base + 2)[0] == 254
    if area == 17:
        # A entrada de TROP06 termina antes de sortear se 236 foi ativada.
        assert s[3:10] == (25, 0, 236, 24, inicio + 20, 25, 254)
    sorteios = []
    i = 0
    while i + 1 < len(s):
        if s[i:i+2] != (36, 0x636E):  # PSTAT[110] = aleatório 0..99
            i += 1
            continue
        jogada = dict(offset=base + inicio + 2 * i, opcoes=[])
        i += 2
        ultimo = 0
        while True:
            # IF PSTAT[110] <= n, senão pule para o próximo teste.
            assert s[i:i+2] == (25, 11) and s[i+2] % 256 == 110
            assert s[i+3] == 24 and s[i+5] == 25
            limite = (s[i+2] >> 8) + 1
            assert ultimo < limite <= 100
            ultimo = limite
            salto = s[i+4]
            i += 6
            itens = []
            while i < len(s) and s[i] % 256 == 0x74:  # SPAWN_ITEM
                itens.append(ponto(area, s[i] >> 8, s[i+1], s[i+2]))
                i += 3
            assert itens
            jogada["opcoes"].append(dict(ate=limite, itens=itens))
            if inicio + i * 2 == salto:
                break
            # Em Amida há alternativas excludentes na mesma célula.
            # O ramo de sucesso termina a cadeia via GOTO ou END.
            assert area == 17 and s[i] in (22, 254)
            i += 2 if s[i] == 22 else 1
            assert inicio + i * 2 == salto
        sorteios.append(jogada)
    return sorteios


def gerar():
    dados = []
    ignorados = []
    contagem = Counter()
    for area in sorted(terrenos):
        sorteios = ler(area)
        if not sorteios:
            continue
        dados.append(dict(area=area, mapa=nomes[area], sorteios=sorteios))
        pontos = []
        for sorteio in sorteios:
            for opcao in sorteio["opcoes"]:
                pontos.extend(opcao["itens"])
        assert len(pontos) <= 16
        contagem.update(item["item"] for item in pontos)
        ignorados.extend((area, *p["celula"]) for p in pontos if p.get("inacessivel"))
    total = sum(len(m["sorteios"]) for m in dados)
    print(len(dados), "mapas,", total, "sorteios,", sum(contagem.values()), "itens", contagem)
    assert (len(dados), total, sum(contagem.values())) == (76, 228, 240)
    assert contagem[44] == 156 and contagem[69] == 26
    assert ignorados == [(37, 46, 46), (118, 14, 6), (134, 40, 54)]
    return "[\n" + ",\n".join(json.dumps(m, separators=(",", ":")) for m in dados) + "\n]\n"


if __name__ == "__main__":
    dados = gerar().encode("utf8")
    if "--verificar" in sys.argv:
        assert destino.read_bytes() == dados
    else:
        destino.write_bytes(dados)
