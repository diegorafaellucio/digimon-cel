"""Extrai o minijogo de pesca da edição USA. Execute com python -B pc/pesca.py.

Offsets e significado das estruturas conferidos com a documentação técnica de
https://github.com/jype0/dw_decomp/blob/main/config/us/symbols_fish.txt
https://github.com/jype0/dw_decomp/blob/main/include/dw/fish.h
https://github.com/jype0/dw_decomp/blob/main/src/fish/fish.c
https://github.com/jype0/dw_decomp/blob/main/src/main/fish.c

Este script só lê o disco local do jogador e grava as tabelas em JSON.
Posições em pixels lógicos do mapa inteiro. Distâncias e velocidades continuam
no plano XZ do jogo. Em MAYO06 a perspectiva da água comprime muito o eixo Y.
"""
from hashlib import sha1
import json
from pathlib import Path
from struct import unpack_from
import sys

PC = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(PC.parent / "src" / "maps"))
from referencias import DISC, Disc

BASE = 0x80070000
USA = {"SLUS_010.32": "31ec666b987d5b007dec40eecc4092d27ed9085b",
       "FISH_REL.BIN": "a0f97d78625419c02a12dbe58a2e884f20d07696"}


def imediato(buf, off):
    """Lê o operando imediato de uma instrução que contém uma constante."""
    (word,) = unpack_from("<I", buf, off)
    if word >> 26 not in (8, 9, 10, 11, 12, 13):
        raise ValueError(f"Instrução inesperada em {off:#x}")
    return unpack_from("<h", buf, off)[0]


def mapa(d, exe, rel, i):
    # FishingMapData. O código de água é específico de cada margem.
    (area, _, escala, _, _, _, hora1, hora2, zonas, quantidade, agua, _, coleta,
     _, _, trilha, total) = unpack_from("<hhiiiihhIIIIhhIII", rel, 0xAAD0 + 56 * i)
    nome = unpack_from("<16s", exe, 0x992D4 + 16 * area)[0].split(b"\0")[0].decode("ascii")
    arq = d[next(p for p in d.files if p.endswith(f"/{nome}.MAP"))]
    p = unpack_from("<38i", arq, unpack_from("<I", arq)[0])
    cx, cy = p[36] * 64, p[37] * 64

    def pontos(offset, n):
        if not (0xA794 <= offset < 0xA9EC and offset + n * 4 <= 0xA9EC):
            raise ValueError(f"DVECTOR inválido em {offset:#x}")
        # O módulo de pesca grava as coordenadas relativas ao centro da imagem.
        return [[cx + x, cy + y] for j in range(n)
                for x, y in [unpack_from("<hh", rel, offset + 4 * j)]]

    dados = []
    for especie in range(quantidade):
        peso, ptr, n = unpack_from("<B7xIB", rel, zonas - BASE + 16 * especie)
        dados.append(dict(peso=peso, pontos=pontos(ptr - BASE, n)))

    if agua - BASE == 0x9820:  # FISH_isFishableWater2, à esquerda da margem
        borda = pontos(imediato(rel, 0x9858) & 0xffff, imediato(rel, 0x9860))
        limites = dict(eixo="y", x_exclusivo=cx + imediato(rel, 0x982C),
                       y_livre_abaixo=cy + imediato(rel, 0x9840))
    elif agua - BASE == 0x97C8:  # FISH_isFishableWater1, abaixo da margem
        borda = pontos(imediato(rel, 0x97F4) & 0xffff, imediato(rel, 0x97FC))
        limites = dict(eixo="x")
    else:
        raise ValueError(f"Limite de pesca desconhecido no mapa {nome}")
    ausente = imediato(rel, 0x5A50)
    horas = sorted(t // 100 for t in (hora1, hora2) if t != ausente)
    return dict(id=area, nome=nome, largura=cx * 2, altura=cy * 2, centro=[cx, cy],
                camera=dict(olho=[2 * v for v in p[:3]], alvo=[2 * v for v in p[3:6]],
                            focal=p[27]), escala=escala, coleta=coleta, margem=borda,
                limites=limites, zonas=dados, horas=horas,
                rota=pontos(trilha - BASE, total) if horas else [])


def extrair(d):
    exe, rel = d["SLUS_010.32"], d["FISH_REL.BIN"]
    for nome, arquivo in zip(USA, (exe, rel)):
        if sha1(arquivo).hexdigest() != USA[nome]:
            raise ValueError(f"{nome} não corresponde à edição USA conferida.")
    c = lambda off: imediato(rel, off)
    e = lambda off: imediato(exe, off)
    itens = [unpack_from("<20siHhBBH", exe, 0x969DC + 32 * i) for i in range(128)]
    nomes = [it[0].split(b"\0")[0].decode("ascii", "replace").strip() for it in itens]
    # A seleção pede alimentos, e o teste de mordida indexa uma linha por ID.
    inicio, fim, comuns = c(0x5D94), c(0x5DA0), c(0x5CEC)
    assert [i for i, it in enumerate(itens) if it[3] == e(0x54D34)] == list(range(inicio, fim))
    base = c(0x5DC0) & 0xffff
    iscas = []
    for item in range(inicio, fim):
        chances = list(unpack_from(f"<{comuns}B", rel, base + (item - inicio) * comuns))
        iscas.append(dict(item=item, nome=nomes[item], chances=chances))

    peixes = []
    for i in range(comuns + 1):
        item, a, b, p, q, atrai, _ = unpack_from("<5i2h", rel, 0xAA28 + i * 24)
        assert not item or item == i + c(0x8F00)
        peixes.append(dict(item=item, nome=nomes[item] if item else "Seadramon",
                           min=a, max=b, pausa_min=p, pausa_max=q, atrai=atrai))

    mapas = sorted([mapa(d, exe, rel, i) for i in range(2)], key=lambda m: m["id"])
    assert [m["id"] for m in mapas] == [e(0x54F08), e(0x54EFC)]
    varas = [dict(item=nomes.index(nome), gatilho=e(flag), tensao=c(lim), velocidade=c(v))
             for nome, flag, lim, v in [("old fishrod", 0x54CD4, 0x2C5C, 0x83A0),
                                        ("Amazing rod", 0x54CB8, 0x2C54, 0x8398)]]
    # Se a isca já foi consumida, recolher o anzol vazio pode render outro item.
    premios, anterior = [], -1
    for i in range(6):
        item, teto = unpack_from("<BB", rel, 0xA1F4 + 2 * i)
        premios.append(dict(item=item, chance=teto - anterior))
        anterior = teto

    regras = dict(
        populacao=c(0x587C), capacidade=c(0x5E14), vida=[c(0x4DA4), c(0x4DAC)],
        raio=c(0x5CDC) - 1, atracao=c(0x5074) - 1, intervalo=c(0x5D64),
        seadramon=dict(chance=c(0x5D40), intervalo=c(0x5D24) + 1,
                       velocidade=c(0x4B90), intervalo_aparicao=c(0x5A38)),
        arremesso=dict(inicial=c(0x8330), maximo=c(0x83B0), velocidade_min=c(0x83B8),
                       gravidade=c(0x832C)),
        # A fisgada só é válida na primeira metade do tempo de captura.
        grande=c(0x5FE0), beliscar=[[c(0x5FEC), c(0x5FF4)], [c(0x5FE8), c(0x600C)]],
        fisgar=[c(0x5FFC) // 2, c(0x6014) // 2],
        resistencia_extra=c(0x6024), reserva_extra=c(0x6034),
        puxao=[c(0x6978), c(0x6980)], impulso=[c(0x6968), c(0x6970)],
        # Tensão por quadro, interpolada pelo tamanho. Ordem dos quatro estados
        # solto, solto com puxão, recolhendo, recolhendo com puxão.
        tensao=[[c(0x2CF4)] * 2, [c(0x2D38), c(0x2D20)],
                [c(0x2D68), c(0x2D50)], [c(0x2D98), c(0x2D80)]],
        tamanho_tensao=[c(0x2D00), c(0x2D08)],
        anzol_vazio=dict(apos=c(0x8738), intervalo=c(0x8744), acertos=c(0x8764) - 1,
                         total=c(0x8760), premios=premios))
    return dict(mapas=mapas, peixes=peixes, iscas=iscas, varas=varas, regras=regras)


def verificar(res):
    a, b = res["mapas"]
    assert a["horas"] == [8, 17] and not b["horas"] and not b["rota"]
    assert len(a["rota"]) == 8 and a["rota"][4] == [702, 117]
    assert a["limites"]["x_exclusivo"] == 1069
    for m in (a, b):
        assert len(m["zonas"]) == 6 and sum(z["peso"] for z in m["zonas"]) == 100
        eixo = 1 if m["limites"]["eixo"] == "y" else 0
        assert all(u[eixo] < v[eixo] for u, v in zip(m["margem"], m["margem"][1:]))
        for pontos in [m["margem"], m["rota"], *(z["pontos"] for z in m["zonas"])]:
            assert all(0 <= x <= m["largura"] and 0 <= y <= m["altura"] for x, y in pontos)
    assert [it["item"] for it in res["peixes"]] == [62, 63, 64, 65, 66, 67, 0]
    assert [it["item"] for it in res["iscas"]] == list(range(38, 71))
    assert res["iscas"][0]["chances"] == [10, 20, 0, 5, 0, 0]
    assert all(len(it["chances"]) == 6 and max(it["chances"]) <= 100 for it in res["iscas"])
    for peixe in res["peixes"]:
        assert 0 < peixe["min"] <= peixe["max"]
        assert peixe["atrai"] == -1 or 38 <= peixe["atrai"] <= 70
    assert sum(p["chance"] for p in res["regras"]["anzol_vazio"]["premios"]) == 100
    assert [it["gatilho"] for it in res["varas"]] == [45, 46]


def main():
    with DISC.open("rb") as s:
        dados = extrair(Disc(s))
    verificar(dados)
    destino = PC / "recursos" / "dados" / "pesca.json"
    destino.parent.mkdir(exist_ok=True, parents=True)
    destino.write_text(json.dumps(dados, ensure_ascii=False, separators=(",", ":")) + "\n",
                       encoding="utf8")
    assert json.loads(destino.read_text(encoding="utf8")) == dados
    print("Tabelas verificadas", {k: len(v) for k, v in dados.items()}, destino)


if __name__ == "__main__":
    main()
