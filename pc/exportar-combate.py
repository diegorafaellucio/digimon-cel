"""Tabelas de combate nativo. Execute após exportar-elenco.py.

O jogo lê um só JSON, sem depender do disco durante a partida. As posições
se referem a cada encontro do mapa, e não a uma média por espécie.
Referências de estrutura e índices da edição USA:
https://github.com/jype0/dw_decomp/blob/main/config/us/symbols.txt
https://github.com/jype0/dw_decomp/blob/main/src/btl/battle_main.c
"""

import json
from pathlib import Path
import runpy
import struct
import sys

PC = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
ILHA = runpy.run_path(str(PC / "exportar-ilha.py"))
exe = ILHA["exe"]
base = struct.unpack_from("<I", exe, 0x18)[0] - 2048
assert exe[:8] == b"PS-X EXE" and base == 0x80090000


def dados():
    # Reutilizar o decodificador do compêndio mantém texto, custo em PM,
    # distância ao quadrado e temporizadores na mesma unidade.
    ref = runpy.run_path(str(PC / "exportar-dados.py"))
    with ref["DISC"].open("rb") as s:
        fonte = ref["ler"](exe, ref["Disc"](s)["TRN_REL.BIN"])
    golpes = fonte["golpes"]
    # O leitor nativo espera uma chance por afinidade, inclusive para
    # técnicas exclusivas que não podem ser aprendidas.
    for golpe in golpes:
        if golpe["aprendizado"] is None:
            golpe["aprendizado"] = [0, 0, 0]
    fatores = [struct.unpack_from("7B", exe, 0x80125F70 - base + i * 7) for i in range(7)]
    assert {v for linha in fatores for v in linha} == {2, 5, 10, 15, 20}
    especies = []
    for i, e in enumerate(fonte["especies"]):
        # Manter todos os espaços vazios. O índice da animação identifica
        # a posição na lista local, não o número absoluto da técnica.
        off = 0x8012CEB4 - base + i * 52
        afin = struct.unpack_from("3B", exe, off + 30)
        slots = struct.unpack_from("16B", exe, off + 35)
        assert all(v in (*range(7), 255) for v in afin)
        assert all(v == 255 or v < len(golpes) for v in slots)
        if not any(slots):  # entradas reservadas, sem lista de técnicas
            slots = (255,) * 16
            afin = (255,) * 3
        assert [v for v in slots if v != 255] == e["golpes"]
        especies.append(dict(nivel=e["nivel"], raio=e["raio"], tipo=e["tipo"],
                             afinidades=afin, golpes=slots))
    return golpes, fatores, especies


def candidatos():
    for n, (_, _, cam) in ILHA["mapas"].items():
        bloco = ILHA["get"](n)[-2]
        pos = 160 if n == 62 else 120
        total, = struct.unpack_from("<H", bloco, pos)
        pos += 2
        for _ in range(total):
            a = struct.unpack_from("<42h", bloco, pos)
            pos += 84 + a[33] * 6
            x, y, z = a[2:5]
            u, v = ILHA["uv"](ILHA["proj"](cam, y), 50 + x / 100, 50 - z / 100)
            chave = (n, a[0], round(float(u), 3), round(float(v), 3), a[11], a[19])
            yield chave, a[11:30]
        assert pos == len(bloco)


def encontros(especies, golpes):
    # Variantes diurnas e noturnas ocupam por vezes a mesma posição.
    # Só fundir quando os dados de batalha também coincidem.
    por_local = {}
    for chave, valores in candidatos():
        por_local.setdefault(chave, set()).add(valores)
    elenco = json.loads((PC / "recursos/ilha/npcs.json").read_text(encoding="utf8"))
    for area, turno, uid, x, y, _, luta, pv, bits in elenco:
        if not luta:
            continue
        ficha, = por_local[(area, uid, x, y, pv, bits)]
        assert ficha[:2] == ficha[2:4]
        anim, pesos = ficha[11:15], ficha[15:19]
        assert all(t == 255 or 46 <= t < 62 for t in anim)
        assert min(pesos) >= 0 and any(pesos)
        slots = especies[uid]["golpes"]
        ids = [255 if t == 255 else slots[t - 46] for t in anim]
        assert all(t == 255 or (k < len(golpes) and 0 <= golpes[k]["tipo"] < 7)
                   for t, k in zip(anim, ids))
        assert any(k != 255 and w for k, w in zip(ids, pesos))
        yield dict(area=area, id=uid, p=[x, y], turno=turno, bits=bits,
                   pv=pv, pm=ficha[1], atq=ficha[4], **{"def": ficha[5]},
                   vel=ficha[6], int=ficha[7], modo=ficha[9], grupo=ficha[10],
                   golpes=ids, pesos=pesos, anim=anim)


if __name__ == "__main__":
    golpes, fatores, especies = dados()
    npcs = list(encontros(especies, golpes))
    agumon, = [a for a in npcs if a["area"] == 109 and a["id"] == 3]
    assert agumon["golpes"] == [2, 43, 255, 255]
    assert agumon["pv"] == 400 and agumon["pm"] == 300
    dest = PC / "recursos/dados/combate.json"
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(json.dumps(dict(fatores=fatores, golpes=golpes, especies=especies,
                                     npcs=npcs), ensure_ascii=False, allow_nan=False,
                               separators=(",", ":")) + "\n", encoding="utf8")
    print(len(golpes), "golpes,", len(especies), "fichas,", len(npcs), "encontros em",
          len({a["area"] for a in npcs}), "cenários")
