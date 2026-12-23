"""Extrai os NPCs e as variantes de encontro a partir do material local.
python -B pc/exportar-elenco.py
A saída de execução tem uma linha JSON por [área, turno, ATC, x, y, ângulo,
combate, PV, Bits]. Turno 1 = dia, 2 = noite, 3 = ambos. O inventário de
pesquisa completo fica em local/pc/rotas, separado dos recursos de jogo.
"""

from pathlib import Path
import runpy, json, math
import numpy as np
from scipy.ndimage import label

BASE = Path(__file__).resolve().parent
ILHA = runpy.run_path(str(BASE / "exportar-ilha.py"))
mapas, terrenos, nomes, head, get, unpack, eventos, proj, uv = (
    ILHA[k]
    for k in (
        "mapas",
        "terrenos",
        "names",
        "head",
        "get",
        "unpack",
        "eventos",
        "proj",
        "uv",
    )
)
local = BASE.parent / "local/pc/rotas"
local.mkdir(parents=True, exist_ok=True)
if not (local / "rotas.json").is_file():
    ILHA["gravar"]()
rotas = json.loads((local / "rotas.json").read_text())
atores = BASE / "recursos/atores"
catalogo = {
    int(a): b
    for a, b in (
        s.split("|")
        for s in (atores / "lista.txt").read_text(encoding="utf8").splitlines()
    )
}
for k in catalogo:
    with (atores / f"{k}.atc").open("rb") as f:
        assert f.read(4) == b"ATC1" and int.from_bytes(f.read(4), "little") == k


def ler_npcs(n):
    # Após as dez entradas, quantos registros locais há no mapa?
    # YAKA22 tem 40 bytes adicionais nas tabelas de entrada e zero NPCs.
    bloco = get(n)[-2]
    offset = 160 if n == 62 else 120
    p = np.frombuffer(bloco, "<i2", offset=offset).astype(int)
    i = 1
    for k in range(p[0]):
        a = p[i : i + 42]
        assert len(a) == 42 and 0 <= a[33] <= 8
        j = i + 42 + a[33] * 3
        yield a.tolist(), p[i + 42 : j].reshape(-1, 3).tolist()
        i = j
    assert i == len(p)


def ativacao(n, registros):
    if n == 256:
        return {}
    de, _, ate = unpack("3H", head, 4 * (n + 1))
    if not de < ate:
        return {}
    # Os mapas da praça usam salto para um único bloco comum.
    if 180 <= n <= 203:
        if unpack("H", head, de + 16)[0] != 22:
            return {}
        de = unpack("H", head, de + 18)[0]
        ate = unpack("H", head, 4 * 205)[0]
    seq = unpack(f"{(ate-de)//2}H", head, de)
    faixa = [3] * len(seq)
    # Seção de teste da hora em MAPHEAD. Para uma condição sem época
    # identificável conservamos a variante no relatório, sem forçar aparição.
    condicao = [False] * len(seq)
    for i, w in enumerate(seq):
        if w != 25:
            continue
        fim = next(
            (
                j
                for j in range(i + 2, min(i + 35, len(seq)))
                if seq[j] == 24 and j + 2 < len(seq) and seq[j + 2] == 25
            ),
            None,
        )
        if fim is None:
            continue
        salto = (seq[fim + 1] - de) // 2
        if not fim < salto <= len(seq):
            continue
        modo = 3
        if seq[i : i + 5] == (25, 10, 0x76B, 141, 0x136B):
            modo = 1
        if seq[i : i + 5] == (25, 13, 0x76B, 74, 0x136B):
            modo = 2
        if modo == 3:
            for k in range(fim + 3, salto):
                condicao[k] = True
        else:
            for k in range(fim + 3, salto):
                faixa[k] = modo
            if seq[salto - 2] == 22:
                depois = min(len(seq), (seq[salto - 1] - de) // 2)
                for k in range(salto, depois):
                    faixa[k] = 3 - modo
    aparicoes = {}
    for i, w in enumerate(seq[:-1]):
        if w & 255 != 0x47:
            continue
        indice = seq[i + 1] & 255
        flag = seq[i + 1] >> 8
        if (
            indice < len(registros)
            and registros[indice][0][0] == w >> 8
            and flag in (0, 1)
        ):
            aparicoes[indice] = (faixa[i], flag, condicao[i])
    return aparicoes


def caminho(n):
    # Percurso de quatro vizinhos no espaço real de movimento, com o mesmo
    # plano projetado e delimitadores laterais usados em Area::livre.
    m = terrenos[n]
    r, c = np.indices((m.h, m.w), dtype="f4") + 0.5
    col, lin = uv(m.inv.astype("f4"), c, r)
    mask = (
        (c > 4)
        & (c < m.w - 4)
        & (r > 4)
        & (r < m.h - 4)
        & (col >= 0)
        & (col < 100)
        & (lin >= 0)
        & (lin < 100)
    )
    mask[mask] = m.grade[lin[mask].astype(int), col[mask].astype(int)] != 128
    grupos, _ = label(mask)
    x, y = rotas[str(n)]["inicio"]
    idx = grupos[int(y), int(x)]
    assert idx > 0
    return grupos == idx


def registro(n, j, a, r, acoes, ev, livre):
    uid, modo, x, y, z, _, yaw, _, alcance, _, gatilho = a[:11]
    assert 1 <= uid <= 179
    fase, flag, cond = acoes.get(j, (0, -1, True))
    h = proj(mapas[n][2], y)
    u, v = uv(h, 50 + x / 100, 50 - z / 100)
    th = yaw * math.pi / 2048
    ux, vy = uv(h, 50 + x / 100 - math.sin(th), 50 - z / 100 + math.cos(th))
    angulo = math.atan2(ux - u, vy - v)
    m = terrenos[n]
    valido = (
        0 <= u < m.w
        and 0 <= v < m.h
        and livre[int(v), int(u)]
        and 0 <= 50 + x // 100 < 100
        and 0 <= 50 + (-z) // 100 < 100
        and m.grade[50 + (-z) // 100, 50 + x // 100] != 128
    )
    sc = ev.get(gatilho, [])
    # Batalha e a flag da espécie. O comando de batalha sozinho também
    # aparece nos encontros de recrutamento e em cenas opcionais.
    padrao = (39, 103, 1, 102, 28, 200 + uid)
    luta = any(sc[k : k + 6] == padrao for k in range(len(sc) - 5))
    evento = any(sc[k : k + 4] == padrao[:4] for k in range(len(sc) - 3))
    nome = catalogo.get(uid, {116: "Analogman", 118: "Market Manager"}.get(uid, ""))
    return dict(
        indice=j,
        id=uid,
        atc=uid if uid in catalogo else None,
        nome=nome,
        modo=modo,
        evento=gatilho,
        xyz=[x, y, z],
        x=round(float(u), 3),
        y=round(float(v), 3),
        ang=round(angulo, 5),
        alcancavel=bool(valido),
        turno=fase,
        marca=flag,
        condicional=cond,
        combate_comum=luta,
        evento_batalha=evento,
        pv=a[11],
        pm=a[12],
        atributos=a[15:19],
        bits=a[19],
        tecnicas=a[22:26],
        roteiro=[dict(tipo=a[34 + i], dados=item) for i, item in enumerate(r)],
    )


# Entidades verificadas nos estados da introdução, da cidade e da floresta.
FIXOS = {204: {4, 6}, 218: {0, 1, 2}, 180: {4}, 112: {0}}


def escolher(n, lista, turno):
    ref = rotas[str(n)]
    saidas = [t["em"] for t in ref["saidas"]]
    todos = []
    for npc in lista:
        if not npc["alcancavel"] or npc["atc"] is None or npc["encoberto"]:
            continue
        j = npc["indice"]
        padrao = npc["combate_comum"] and npc["marca"] == 1
        agumon = n == 109 and npc["id"] == 3 and npc["evento_batalha"]
        if n in FIXOS:
            if j not in FIXOS[n]:
                continue
        elif not agumon:
            if not npc["turno"] & turno:
                continue
            if not padrao and (
                npc["evento_batalha"] or npc["marca"] != 0 or npc["condicional"]
            ):
                continue
        if agumon and turno == 2:
            continue
        # O encontro inicial de Agumon e as aparições diurnas não ocorrem
        # ao mesmo tempo. A variação noturna usa os Dokunemon do mapa.
        if n == 109 and turno == 1 and not agumon:
            continue
        p = (npc["x"], npc["y"])
        if math.dist(p, ref["inicio"]) < 24 or any(
            math.dist(p, q) < 24 for q in saidas
        ):
            continue
        todos.append((not (padrao or agumon), j, npc))
    selecao = []
    for passivo, j, npc in sorted(todos):
        if len(selecao) >= 6:
            break
        u, v = npc["x"], npc["y"]
        if any(
            math.hypot(u - x, v - y) < 35 or (passivo and npc["id"] == atc)
            for atc, x, y, *_ in selecao
        ):
            continue
        selecao.append(
            (npc["id"], u, v, npc["ang"], not passivo, npc["pv"], npc["bits"])
        )
    return selecao


linhas = []
relatorio = {}
for n in mapas:
    raw = list(ler_npcs(n))
    ev = eventos(n)
    acoes = ativacao(n, raw)
    lista = []
    if raw:
        livre = caminho(n)
        lista = [registro(n, j, a, r, acoes, ev, livre) for j, (a, r) in enumerate(raw)]
    plano = ILHA["mascara"](n) if lista else None
    for npc in lista:
        x, y = int(npc["x"]), int(npc["y"])
        npc["encoberto"] = bool(npc["alcancavel"] and plano[max(0, y - 18), x] > 35)
    selecionados = {}
    for turno in (1, 2):
        for item in escolher(n, lista, turno):
            selecionados[item] = selecionados.get(item, 0) | turno
    for item, turno in selecionados.items():
        linhas.append([n, turno, *item])
    relatorio[n] = dict(codigo=nomes[n], registros=lista)
(local / "npcs.json").write_text(
    json.dumps(relatorio, ensure_ascii=False, indent=2, allow_nan=False),
    encoding="utf8",
)
dest = BASE / "recursos/ilha/npcs.json"
dest.write_text(
    "[\n" + ",\n".join(json.dumps(row, allow_nan=False) for row in linhas) + "\n]\n",
    encoding="ascii",
)
print(
    sum(len(d["registros"]) for d in relatorio.values()),
    "registros,",
    len(linhas),
    "ativos,",
    sum(q[6] for q in linhas),
    "encontros,",
    len({q[0] for q in linhas}),
    "áreas",
)
