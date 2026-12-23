"""Dados dos encontros de campo do disco USA, após exportar-dados.py e
exportar-elenco.py e exportar-pantano.py. Execute python -B pc/exportar-grupos.py.

O bloco MAP fornece a ordem dos atores e a projeção original da câmera.
A seleção de campo só inclui os eventos comuns, sem adicionar aos grupos
personagens de roteiro que também aparecem na lista de NPCs de combate.
"""
import json
from pathlib import Path
import runpy
from struct import unpack_from
import sys

sys.dont_write_bytecode = True
PC = Path(__file__).resolve().parent
BASE = PC / "recursos"
ilha = runpy.run_path(str(PC / "exportar-ilha.py"))
exe = ilha["exe"]
assert exe[:8] == b"PS-X EXE" and unpack_from("<I", exe, 0x18)[0] == 0x80090800
especies = json.loads((BASE / "dados/compendio.json").read_text(encoding="utf8"))["especies"]
npcs = json.loads((BASE / "ilha/npcs.json").read_text(encoding="utf8"))
ativos = {(a, uid, x, y, pv, bits): turno
          for a, turno, uid, x, y, _, luta, pv, bits in npcs if luta}

# MAPHEAD alterna grupos com a névoa e reserva Gekomon para a noite.
# No Atlas comum há indivíduos ausentes e posições reutilizadas em outro turno.
extras = {(117, 1): 3, (121, 3): 1, (121, 4): 1, (121, 6): 2, (121, 7): 2,
          (138, 3): 2, (138, 4): 2, (138, 5): 2, (139, 2): 2, (139, 3): 2}
for ator in json.loads((BASE / "dados/pantano.json").read_text(encoding="utf8")):
    pos, ficha = ator["pos"], ator["ficha"]
    if turno := extras.get((pos["area"], pos["indice"])):
        ativos[pos["area"], pos["id"], *pos["p"], ficha["pv"], ficha["bits"]] = turno

# FLEE_CHANCES e CONCAVE_SCREENS, SLUS_010.32, 0x8012BB14 e 0x8012BB20.
tabela = [list(exe[i:i+3]) for i in (0x9BB14, 0x9BB17, 0x9BB1A)]
concavos = list(exe[0x9BB20:0x9BB32])
assert tabela == [[60, 70, 100], [80, 60, 100], [90, 100, 30]]
assert len(set(concavos)) == 18


def encontrar():
    for area, (_, _, cam) in ilha["mapas"].items():
        bloco = ilha["get"](area)[-2]
        inicio = 160 if area == 62 else 120
        q, = unpack_from("<H", bloco, inicio)
        inicio += 2
        eventos = ilha["eventos"](area)
        for ordem in range(q):
            r = unpack_from("<42h", bloco, inicio)
            inicio += 84 + r[33] * 6
            uid = r[0]
            seq = eventos.get(r[10], ())
            # Mesmo teste do exportador de elenco. Em particular, o Agumon
            # do primeiro encontro tem combate, mas não é uma luta de campo.
            padrao = (39, 103, 1, 102, 28, 200 + uid)
            # Os cinco Gekomon noturnos lutam sem ativar a flag da arena.
            sem_arena = area in (138,139) and uid == 110 and (area, ordem) in extras
            if sem_arena:
                assert any(seq[i:i+5] == (39,103,1,102,254) for i in range(len(seq)-4))
            elif not any(seq[i:i+6] == padrao for i in range(len(seq)-5)):
                continue
            # Em KODA06 o evento usa a sequência de combate comum e,
            # depois da vitória, marca a pista 97. É um duelo do roteiro.
            if (area, uid) == (85, 106):
                assert any(seq[i:i+10] == padrao+(29, 1, 28, 97) for i in range(len(seq)-9))
                continue
            x, y, z = r[2:5]
            c, l = 50 + x/100, 50 - z/100
            u, v = ilha["uv"](ilha["proj"](cam, y), c, l)
            pos = round(float(u), 3), round(float(v), 3)
            chave = (area, uid, *pos, r[11], r[19])
            if chave not in ativos:
                continue
            esp = especies[uid]
            assert esp["id"] == uid and 1 <= esp["tipo"] <= 3
            raio = esp["raio"] / 100
            # entityIsOffScreen usa os oito cantos, inclusive a altura.
            cantos = []
            for h in (y, y - esp["altura"]):
                mat = ilha["proj"](cam, h)
                for dx, dy in ((-1,-1), (1,-1), (-1,1), (1,1)):
                    a, b = ilha["uv"](mat, c + dx*raio, l + dy*raio)
                    cantos.append((round(float(a)), round(float(b))))
            yield chave, dict(area=area, ordem=ordem, id=uid, turno=ativos[chave],
                              p=pos, celula=(int(c), int(l)), cantos=cantos,
                              **({"sem_arena": True} if sem_arena else {}))
        assert inicio == len(bloco)


if __name__ == "__main__":
    registros = dict(encontrar())
    assert {(a, uid) for a, uid, *_ in ativos.keys() - registros.keys()} == {(109, 3), (85, 106)}
    lista = sorted(registros.values(), key=lambda r: (r["area"], r["ordem"]))
    dados = dict(chance=tabela, concavos=concavos,
                 tipos=[e["tipo"] for e in especies], registros=lista)
    dest = BASE / "dados/grupos.json"
    dest.write_text(json.dumps(dados, separators=(",", ":"), allow_nan=False)+"\n", encoding="utf8")
    print(len(lista), "participantes em", len({r["area"] for r in lista}), "áreas")
