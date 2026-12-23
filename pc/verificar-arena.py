"""Auditoria da Arena de Greymon a partir do disco USA local.

    python -B pc/verificar-arena.py
    python -B pc/verificar-arena.py --falas
    python -B pc/verificar-arena.py --gerar

Somente --gerar grava premios-arena.json. Cada tripla representa Bits,
ID de item e quantidade. O campo sorteio substitui o ID no grau S.
"""
import argparse
import json
from pathlib import Path
import runpy
import struct

import numpy as np

PC = Path(__file__).resolve().parent
SAIDA = PC / "recursos" / "dados" / "premios-arena.json"


def premios(g):
    """Segue os desvios de DG.SCN 214/51 para cada colocação e modalidade."""
    base, s = g["script_externo"](214, 51)
    assert base == 0xB680E and s[:2] == (29, 37)
    assert s[6313] == 255  # fim da seção, sem pagamento específico do grau R

    def resultado(modalidade, vitorias, sorte=0, lotado=False, dado=99, nivel=5):
        pstat = {3: modalidade, 255: vitorias}
        i, bits, item, quantidade = 2, 0, 255, 0
        medalhas, subida, descarte = False, False, False
        for _ in range(120):
            op = s[i]
            if op in (254, 255):
                break
            if op == 25:  # IF, salto relativo ao início da seção
                k = i + 1
                while s[k] != 24:
                    k += 3 if s[k] == 32 else 2
                teste = s[i+1:k]
                if teste == (0, 0):
                    ok = lotado
                elif teste == (32, 0x0115, 10):
                    ok = nivel != 10
                elif teste[0] == 11:
                    ok = pstat[teste[1] & 255] <= teste[1] >> 8
                else:
                    assert teste[0] == 8 and len(teste) in (2, 4)
                    ok = pstat[teste[1] & 255] == teste[1] >> 8
                    if len(teste) == 4:
                        assert teste[2] == 0x88
                        ok &= pstat[teste[3] & 255] == teste[3] >> 8
                assert s[k+2] == 25
                i = k + 3 if ok else (s[k+1] - 14) // 2
            elif op == 22:
                i = (s[i+1] - 14) // 2
            elif op == 23:
                assert s[i:i+3] == (23, 204, 51)
                medalhas = True
                break
            elif op == 36:
                assert s[i+1] in (0x026E, 0x636E)
                pstat[110] = sorte if s[i+1] == 0x026E else dado
                i += 2
            elif op == 42:
                assert bits == 0 and s[i+2] == 0
                bits = s[i+1]
                i += 3
            elif op == 40:
                assert item == 255
                if not lotado:
                    item, quantidade = s[i+1] & 255, s[i+1] >> 8
                i += 2
            elif op == 28:
                assert s[i:i+4] == (28, 3, 0x64, 0x0D64)
                descarte, lotado = True, False
                i += 4
            elif op == 0x1535:
                assert s[i+1] == 1
                subida = True
                i += 2
            elif op == 26:
                i = s.index(0, i+1) + 1
            else:
                assert op in (0x051B, 0xFF1B), (hex(base + 2*i), hex(op))
                i += 1
        else:
            raise AssertionError("Laço inesperado em 214/51")
        return [bits, item, quantidade], medalhas, subida, descarte

    tabela = []
    for modalidade in range(22):
        row = {}
        for vitorias, nome in enumerate(("outros", "outros", "vice", "campeao")):
            premio, medalha, sobe, _ = resultado(modalidade, vitorias)
            assert medalha == (vitorias == 3 and modalidade != 5)
            assert not sobe
            cheio = resultado(modalidade, vitorias, lotado=True)
            assert cheio[:3] == (premio, medalha, sobe)
            assert cheio[3] == (premio[1] != 255)
            assert row.setdefault(nome, premio) == premio
        entrada = {nome: row[nome] for nome in ("campeao", "vice", "outros")}
        if modalidade == 4:
            ids = [resultado(4, 3, i)[0][1] for i in range(3)]
            assert ids == [99, 100, 102]
            entrada["sorteio"] = ids
        for nivel in (9, 10):
            chances = sum(resultado(modalidade, 3, dado=n, nivel=nivel)[2] for n in range(100))
            assert chances == (0 if nivel == 10 else {2:10, 3:20, 4:30}.get(modalidade, 0))
        tabela.append(entrada)

    assert tabela[0]["campeao"] == [2000, 7, 1] and tabela[1]["campeao"] == [4000, 40, 3]
    assert tabela[5]["campeao"] == tabela[5]["vice"] == [0, 255, 0]
    assert all(p["outros"] == [0, 39, 1] for p in tabela)
    return tabela


def verificar(g, falas):
    def mostrar(n, evento, base, script):
        if falas:
            for i, op in enumerate(script):
                if op == 26 and i + 1 < len(script) and script[i+1] > 255:
                    texto = g["fala"](script, i)
                    print(f"{n}/{evento} +0x{base + i * 2:06X}", "".join(
                        c if c.isprintable() else " " for c in texto
                    ))

    def zona(n, codigo, x, y, pos):
        assert g["r"]["terrenos"][n].grade[y, x] == codigo
        assert g["ponto"](n, (x - 50)*100 + 50, (50 - y)*100 - 50) == pos

    zona(184, 57, 63, 80, [604.916, 569.69])
    assert g["eventos"](184)[57][4:] == (
        25, 0, 50, 24, 7718, 25, 0xDF4B, 0xFF01, 254, 0xD04B, 0xFF01, 254
    )
    for n in (208, 223):
        assert g["nomes"][n] == ("ROOM13" if n == 208 else "ROOM19")
        assert np.allclose(g["r"]["terrenos"][n].spawn[:4], [
            (217.180, 209.704), (207.166, 446.464), (425.512, 253.909), (277.335, 125.115)
        ], atol=0.001, rtol=0)
        zona(n, 51, 39, 49, [151.441, 207.56])
        zona(n, 52, 51, 68, [186.652, 553.307])
        zona(n, 53, 57, 48, [476.242, 266.699])
        zona(n, 54, 42, 35, [295.553, 106.026])
        zona(n, 81, 49, 45, [345.958, 205.048])
        e = g["eventos"](n)
        assert e[81] == (23, 213, 81, 254)
        assert e[54] == (23, 213, 54)
        assert e[61] == (23, 214, 51, 254)
        assert e[51][:3] == (25, 0, 257)
        assert e[53][-9:-5] == (64846, 450, 124, 1)
        assert e[6] == e[83] == (23, 215, 6, 254)
        assert e[84][92:94] == (36, 0x96E)
        assert "Record" in g["fala"](e[82], 25)
        if n == 223:
            for k in (53, 82, 84):
                mostrar(n, k, g["inicio"](n, k), e[k])
        atores = [(178, [412.208, 150.804])]
        if n == 223:
            assert g["ativar"](n)[1][9:12] == (25, 0, 50)
            atores.extend([(131, [478.479, 531.874]), (179, [82.498, 335.493])])
        for i, (ator, pos) in enumerate(atores):
            npc = g["npc"](n, i)[0]
            assert (npc["id"], npc["p"], npc["evento"]) == (ator, pos, 5+i)
    zona(208, 82, 42, 59, [101.937, 333.998])
    zona(223, 82, 48, 65, [153.356, 467.112])
    zona(223, 83, 55, 64, [331.146, 498.952])
    zona(223, 84, 46, 56, [209.478, 313.909])

    externo = g["script_externo"]
    base, s = externo(213, 81)
    assert base == 0xB381A and s[10:18] == (25, 1, 91, 24, 686, 25, 28, 91)
    assert [i for i in range(329) if s[i] == 26] == [19, 91, 183, 267] and s[329] == 254
    assert s[334:343] == (25, 8, 0x167, 72, 0x267, 72, 0xF67, 72, 0x1067)
    assert s[428:437] == (25, 8, 0x1D67, 72, 0x1E67, 72, 0x2B67, 72, 0x2C67)
    assert s[522:525] == (25, 1, 37) and s[623:626] == (30, 0x5FE, 0x1264)
    assert s[630:633] == (25, 10, 0x8002) and s[1131:1133] == (29, 37)
    assert "Registration is free" in g["fala"](s, 1250)
    assert "five days" in g["fala"](s, 1408)
    mostrar(213, 81, base, s[:1794])

    base, s = externo(213, 54)
    # Inscrição, exclusão da Copa dos Besouros, amanhã, antes de 10h.
    assert base == 0xB461E and s[:8] == (25, 1, 37, 72, 0x1603, 24, 3744, 25)
    assert s[65:68] == (25, 10, 0x8002) and s[133:136] == (25, 13, 0xA6B)
    for i in (56, 123, 202):
        assert s[i:i+4] == (64846, 64712, 1146, 1)
    # Pena de 1 nível ao entrar, flag 40, nível não nulo e valor 0..29.
    assert s[211:234] == (36, 0x636E, 25, 0, 40, 24, 4142, 25, 25, 32, 0x115,
                          0, 24, 4142, 25, 25, 11, 0x1D6E, 24, 4142, 25, 0x1536, 1)
    assert s[264:284] == (30, 0x5FE, 0x664, 0x6925, 0x6938, 360, 0, 0x6937, 25, 0, 50,
                          24, 4176, 25, 0xDF4B, 0x3D03, 254, 0xD04B, 0x3D03, 254)
    mostrar(213, 54, base, s[:284])

    base, s = externo(215, 6)
    assert s[:8] == (25, 1, 93, 24, 468, 25, 28, 93)
    assert s[350:352] == (36, 0xB6E)
    assert [s[354 + 8*i] >> 8 for i in range(5)] == [0, 3, 8, 10, 11]
    assert s[2013:2015] == (254, 255)
    mostrar(215, 6, base, s[:2014])

    # Condições cumulativas das medalhas. O grau R não conta para a primeira.
    base, s = externo(204, 51)
    for i, a, b in ((0,15,19), (83,21,25), (172,26,29), (184,30,32), (269,33,36)):
        assert s[i:i+3] == (25, 0, a)
        assert s[i+3:i+3+2*(b-a)] == tuple(x for j in range(a+1, b+1) for x in (128, j))
    assert s[356:360] == (25, 32, 0x211, 100)
    for i, flag in zip((20, 103, 200, 287, 369), range(364, 369)):
        assert s[i-6:i-3] == (25, 1, flag) and s[i:i+2] == (28, flag)
    mostrar(204, 51, base, s[:439])

    # A segunda lista de cada torneio define a penalidade. A quarta são os rivais.
    scn = g["scn"]
    def destino(tabela, indice):
        op, alvo = struct.unpack_from("<HH", scn, tabela + 4*indice)
        assert op == 22
        return 0xB3800 + alvo

    def lista(i, tipo):
        pos = destino(destino(0xB4856, i), tipo)
        assert struct.unpack_from("<H", scn, pos)[0] == 107
        fim = next(j for j in range(pos+2, pos+100) if scn[j] >= 254)
        return list(scn[pos+2:fim])

    classes = [12,13,14,26,27,28,40,41,42,54,55,56,59,60,61,63,64,65,66]
    assert externo(213, 10)[0] == 0xB4856
    for i in range(22):
        assert lista(i, 2) == (classes if i == 0 else classes[:-4] if i == 1 else [])
        assert bool(lista(i, 4)) == (i != 5)
    exe = g["exe"]
    dias = [list(exe[0xA0198+i*6:0xA019E+i*6]) for i in range(30)]
    assert dias[0] == [0, 1, 2, 3, 18, 255] and dias[-1] == [255]*6
    assert {i for dia in dias for i in dia} == (set(range(22)) - {5}) | {255}
    # Comparações MIPS do calendário e confirmação de inscrição.
    with g["r"]["DISC"].open("rb") as f:
        dget = g["r"]["Disc"](f)["DGET_REL.BIN"]
    for endereco, instrucao in {
        0x80080874: 0x2402001E, 0x80080894: 0x24420198, 0x800808F4: 0x2A610005,
        0x80080908: 0x2C410259,  # hoje antes de 601 minutos
        0x800809A8: 0x2A610002, 0x80080964: 0x34420080, 0x80080984: 0x34420040,
        0x80081BB4: 0x0C041970, 0x80081BB8: 0x24040028,
        0x80081BE0: 0x0C04197F, 0x80081BE4: 0x24040028,
    }.items():
        assert struct.unpack_from("<I", dget, endereco - 0x80080800)[0] == instrucao
    for i in range(3):
        assert struct.unpack_from("<II", dget, 0x1440 + i*8) == (0x0C041970, 0x24040025 + i)
    for endereco, instrucao in {
        0x800E6C84: 0x24040011, 0x800E6C8C: 0x2242000F, 0x800E6C90: 0x0C041970,
        0x800E6CC8: 0x24040012, 0x800E6CD8: 0x24040013,
        0x800E6DAC: 0x2E210565,  # expiração ao atingir 1381 minutos
    }.items():
        assert struct.unpack_from("<I", exe, endereco - 0x80090000)[0] == instrucao
    print("ROOM13/19, balcão, horários, registro, retorno, calendário e cinco medalhas conferidos.")


def conferir_elenco(g):
    # Alguns torneios exigem mais adversários do que a lista de moradores
    # comporta. Compare o elenco do PC com as instruções de pós-batalha.
    local = runpy.run_path(str(PC / "exportar-arena.py"))["extrair"]()
    dados = PC / "recursos" / "dados"
    assert local == json.loads((dados / "arena.json").read_text("utf-8"))
    assert sum(map(len, local["calendario"])) == 116
    assert len({i for dia in local["calendario"] for i in dia}) == 21
    for a, ev, pos, flag in [(80, 7, 30, 288), (80, 10, 34, 267),
                             (158, 10, 31, 292), (85, 5, 50, 306),
                             (150, 7, 44, 298), (227, 8, 29, 304)]:
        assert g["eventos"](a)[ev][pos:pos+2] == (28, flag)
    grupos = json.loads((dados / "grupos.json").read_text("utf-8"))["registros"]
    # Agumon (#3) usa um encontro separado para o recrutamento.
    sem_arena = [r for r in grupos if r.get("sem_arena")]
    assert len(sem_arena) == 5 and all(r["id"] == 110 and r["area"] in (138,139) for r in sem_arena)
    selvagens = {r["id"] for r in grupos if not r.get("sem_arena")} - {3}
    assert selvagens == set(range(67, 109)) - {70} | {111}
    moradores = {r["flag"] - 200 for r in json.loads(
        (dados / "campanha.json").read_text("utf-8"))["encontros"]}
    faltam = set()
    for copa in local["copas"]:
        if copa["id"] == 5:
            continue
        minimo = copa["requisitos"][0]
        elenco = set(copa["participantes"])
        if len(elenco & moradores) < minimo:
            faltam.add(copa["id"])
        assert len(elenco & (selvagens | moradores)) >= minimo
    assert faltam == {10, 11, 13, 15, 16}
    print("Reextração idêntica, 116 eventos no calendário, 42 espécies selvagens e cinco copas dependentes do campo.")


def principal():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--gerar", action="store_true", help="regenerar o arquivo de prêmios")
    parser.add_argument("--falas", action="store_true", help="incluir os textos de DG.SCN")
    args = parser.parse_args()
    g = runpy.run_path(str(PC / "exportar-campanha.py"))
    tabela = premios(g)
    verificar(g, args.falas)
    conferir_elenco(g)
    if args.gerar:
        linhas = [json.dumps(row, ensure_ascii=False) for row in tabela]
        SAIDA.write_text("[\n  " + ",\n  ".join(linhas) + "\n]\n", encoding="utf-8")
    assert tabela == json.loads(SAIDA.read_text(encoding="utf-8"))
    print("22 modalidades verificadas, incluindo sorteio, descarte e variação do nível do treinador.")


if __name__ == "__main__":
    principal()
