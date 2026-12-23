"""Compila rotas estáticas a partir do próprio disco USA. Requer numpy e scipy.
python -B pc/exportar-ilha.py
O programa de PC usa apenas os arquivos em ilha/ e atlas/.
"""

import struct
import sys
import json
from pathlib import Path
from scipy.ndimage import label, distance_transform_edt
import numpy as np

BASE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(BASE.parent / "src/maps"))
from referencias import DISC, Disc, unpack

with DISC.open("rb") as s:
    d = Disc(s)
    exe = d["SLUS_010.32"]
    arqs = {Path(p).stem: d[p] for p in d.files if p.endswith(".MAP")}
    tfs = {Path(p).stem: d[p] for p in d.files if p.endswith(".TFS")}
    scn = d["SCN/DG.SCN"]
    head = d["SCN/MAPHEAD.SCN"]


def partes(b):
    t = unpack(f"{unpack('I',b)[0]//4}I", b) + (len(b),)
    return [b[i:j] for i, j in zip(t, t[1:])]


def header(n):
    i = 0x992D4 + n * 16
    return exe[i : i + 16]


names = {i: header(i).split(b"\0")[0].decode("ascii", "replace") for i in range(256)}
names = {i: n for i, n in names.items() if n in arqs}
# YAKA25 usa dois IDs. MGEN17 tem arquivo, sem ID no executável.
alias = names.pop(232)
assert alias == names[65] == "YAKA25"
names[256] = "MGEN17"
assert len(names) == len(arqs) == 242 and set(names.values()) == set(arqs)


def get(n):
    return partes(arqs[names[n]])


# O primeiro bloco descreve a câmera. Os dois últimos trazem as tabelas
# de entrada e saída e as células (100 unidades por lado, Z invertido).
def parse(n):
    m, *_, a, b = get(n)
    p = np.array(unpack("38i", m))
    g = np.frombuffer(b, "u1").reshape(100, 100)
    sp = np.frombuffer(a, "<i2", 60).reshape(6, 10).T.copy().astype(int)
    return sp, g, p


mapas = {n: parse(n) for n in names}


def eventos(n):
    if n == 256:
        return {}
    off = unpack("H", head, 4 * (n + 1))[0]
    code, id, q = unpack("3H", head, off)
    if code != 251 or q != n:
        return {}
    start, stop = unpack("2I", scn, id * 4)
    b = scn[start:stop]
    size = unpack("H", b)[0]
    ev = [unpack("2H", b, i) for i in range(2, size - 2, 4)]
    return {
        num: unpack(f"{(j-i)//2}H", b, i)
        for (num, i), (_, j) in zip(ev, ev[1:] + [(0, len(b))])
    }


def proj(p, y=0):
    eye = p[:3] * 2.0
    look = p[3:6] * 2.0
    F = (look - eye) / np.linalg.norm(look - eye)
    R = np.cross([0.0, 1.0, 0.0], F)
    R /= np.linalg.norm(R)
    D = np.cross(F, R)
    cam = np.array([R, D, F])
    lens = np.array([[p[27], 0, p[36] * 64], [0, p[27], p[37] * 64], [0, 0, 1.0]])
    grid = np.array([[100.0, 0, -5000.0], [0.0, 0.0, y], [0.0, -100.0, 5000.0]])
    grid[:, 2] -= eye
    return lens @ cam @ grid


def uv(H, x, y):
    z = H[2, 0] * x + H[2, 1] * y + H[2, 2]
    z = np.where(z == 0, np.nan, z)
    return (
        (H[0, 0] * x + H[0, 1] * y + H[0, 2]) / z,
        (H[1, 0] * x + H[1, 1] * y + H[1, 2]) / z,
    )


# 110..119 são índices diretos. Em áreas governadas por script, o comando
# 0x4b leva mapa e índice de chegada. Não executamos o script nem presumimos
# as condições obtidas nas missões. Só admitimos pares com ida e volta.
def liga(n):
    ret = {}
    sp, g, p = mapas[n]
    ev = eventos(n)
    for val in np.unique(g):
        v = int(val)
        if 110 <= v < 120:
            ret[v] = [tuple(sp[v - 110, 4:])]
        if not (51 <= v < 81):
            continue
        b = ev.get(v, [])
        if not b:
            continue
        opts = []
        for i in range(len(b) - 1):
            c, w = b[i], b[i + 1]
            if c & 255 != 75 or w >> 8 != 255:
                continue
            t = c >> 8
            j = w & 255
            if j < 10 and t != n and t in mapas and (t, j) not in opts:
                opts.append((t, j))
        if opts:
            ret[v] = opts
    return ret


ops = {n: liga(n) for n in mapas}


def pesos(mapas, ops):
    edges = []
    lugares = {}
    for n, ar in ops.items():
        sp, g, p = mapas[n]
        for k in ar:
            yy, xx = np.where(g == k)
            lugares[n, k] = np.array([xx + 0.5, yy + 0.5]).T

    def distancia(n, k, i):
        sp, g, p = mapas[n]
        x, y, z = sp[i, :3]
        q = np.array([50 + x / 100, 50 - z / 100])
        return float(np.linalg.norm(lugares[n, k] - q, axis=1).min())

    for n, ar in ops.items():
        for k, op in ar.items():
            for t, s in op:
                if t <= n:
                    continue
                for r, rev in ops[t].items():
                    for j, v in rev:
                        if j == n:
                            a = distancia(n, k, v)
                            b = distancia(t, r, s)
                            # Preferir o estado inicial da cidade e as ligações explícitas.
                            prioridade = sum(
                                1
                                for u in (n, t)
                                if u in (204, 180, 109, 112, 218, 0, 1, 2, 9, 111)
                            )
                            custo = (
                                a + b - prioridade * 30 - 3 * ((k >= 110) + (r >= 110))
                            )
                            edges.append((custo, n, k, t, r, s, v, a, b))
    return sorted(edges)


def sel(edges, distance=13):
    selected = {}
    for cost, n, k, t, r, s, v, a, b in edges:
        if (n, k) not in marcadores or (t, r) not in marcadores:
            continue
        if max(a, b) > distance or (n, k) in selected or (t, r) in selected:
            continue
        selected[n, k] = (t, s, r)
        selected[t, r] = (n, v, k)
    return selected


def componentes(selected):
    pend = set(mapas)
    comp = []
    while pend:
        pila = [pend.pop()]
        atual = set(pila)
        while pila:
            n = pila.pop()
            for (j, k), (dest, s, _) in selected.items():
                if j == n and dest not in atual:
                    atual.add(dest)
                    pend.remove(dest)
                    pila.append(dest)
        comp.append(sorted(atual))
    return sorted(comp, key=len, reverse=True)


# Recortar no plano visível antes de escolher a maior região contínua.
# Centros fora da arte são comuns nas bordas que acionam a troca de mapa.
class Terreno:
    def __init__(self, n):
        sp, g, p = mapas[n]
        self.n = n
        self.w, self.h = map(int, p[36:38] * 128)
        self.hom = proj(p, sp[0, 1])
        self.inv = np.linalg.inv(self.hom)
        r, c = np.indices((100, 100)) + 0.5
        x, y = uv(self.hom, c, r)
        diante = self.hom[2, 0] * c + self.hom[2, 1] * r + self.hom[2, 2] > 0
        vis = (x > 6) & (x < self.w - 6) & (y > 6) & (y < self.h - 6) & diante
        grupos, num = label(vis & (g != 128))
        assert num > 0, n
        piso = grupos == 1 + np.bincount(grupos.ravel())[1:].argmax()
        self.grade = np.where(piso, g, 128).astype("u1")
        self.xy = np.stack((x[piso], y[piso]), axis=1)
        self.cr = np.stack((c[piso], r[piso]), axis=1)
        self.valor = g[piso]
        self.folga = distance_transform_edt(piso)[piso]
        self.borda = np.minimum.reduce([x, self.w - x, y, self.h - y])[piso]
        self.spawn = [self.entrada(i) for i in sp]
        self.inicio = self.ponto([self.w / 2, self.h * 0.58], 20, 3)
        self.portas = {}
        # Se o plano ficar quase de perfil, um pixel pode ocupar várias
        # linhas da grade. Marcar no centro de pixels também caminháveis
        # pela consulta inversa, inclusive em KODA05.
        col, lin = uv(
            self.inv, np.floor(self.xy[:, 0]) + 0.5, np.floor(self.xy[:, 1]) + 0.5
        )
        inteiras = (col >= 0) & (lin >= 0) & (col < 100) & (lin < 100)
        inteiras[inteiras] = piso[lin[inteiras].astype(int), col[inteiras].astype(int)]
        for k in ops[n]:
            alvo = np.array([c[g == k].mean(), r[g == k].mean()])
            custo = np.linalg.norm(self.cr - alvo, axis=1)
            custo += np.maximum(0, 14 - self.borda) * 0.22
            custo[~inteiras] = 1e6
            u = custo.argmin()
            if custo[u] < 12:
                self.portas[k] = self.xy[u]

    def ponto(self, alvo, limite, folga, evitar=()):
        custo = np.linalg.norm(self.xy - alvo, axis=1)
        custo += np.maximum(0, limite - self.borda) * 2
        custo += np.maximum(0, folga - self.folga) * 10
        if evitar:
            custo += np.isin(self.valor, [k for k, *_ in saidas(self.n)]) * 1e4
        for q in evitar:
            custo += np.maximum(0, 42 - np.linalg.norm(self.xy - q, axis=1)) * 3
        return self.xy[custo.argmin()]

    def entrada(self, registro):
        x, _, z, *_ = registro
        if not any(registro[:4]):
            return (-1.0, -1.0)
        c, r = 50 + x / 100, 50 - z / 100
        u, v = uv(self.hom, c, r)
        if (
            0 <= c < 100
            and 0 <= r < 100
            and self.grade[int(r), int(c)] != 128
            and 6 < u < self.w - 6
            and 6 < v < self.h - 6
        ):
            return (u, v)
        return self.ponto((u, v), 15, 1.5)


terrenos = {n: Terreno(n) for n in mapas}
marcadores = {(n, k): xy for n, m in terrenos.items() for k, xy in m.portas.items()}
edges = pesos(mapas, ops)
rotas = sel(edges)
# Excluir duas saídas quase coincidentes, sem arbitrar o destino no jogo.
for n, k in list(rotas):
    if (n, k) not in rotas:
        continue
    if any(
        np.linalg.norm(marcadores[n, k] - marcadores[n, j]) < 16
        for i, j in rotas
        if i == n and j > k
    ):
        t, _, r = rotas.pop((n, k))
        del rotas[t, r]


def saidas(n):
    return [(k, t, s, r) for (i, k), (t, s, r) in rotas.items() if i == n]


def chegada(t, s):
    m = terrenos[t]
    return m.ponto(m.spawn[s], 20, 1.7, [m.portas[k] for k, *_ in saidas(t)])


# A posição 3D registrada para cada sprite fixa seu plano de profundidade
# no espaço da câmera. A silhueta vem do TIM, e não da cor do relevo.
def recortes(n):
    blocos = get(n)
    if len(blocos) < 5:
        return
    b = blocos[-3]
    qtd = unpack("H", b)[0]
    off = 2 + qtd * 18
    if off + 2 > len(b):
        return
    objetos = unpack("H", b, off)[0]
    if len(b) != off + 2 + objetos * 38:
        return
    for i in range(objetos):
        q = unpack("19h", b, off + 2 + 38 * i)
        if not 0 <= q[0] < qtd or q[1] != -1:
            continue
        a = unpack("9h", b, 2 + 18 * q[0])
        if a[7] != -1:
            continue
        yield q, a


def fundo(nome):
    t = tfs[nome]
    cols, rows, pal = unpack("HHI", t)
    cols, rows = unpack("38i", partes(arqs[nome])[0])[36:]
    out = np.zeros((rows * 128, cols * 128), "u1")
    placas = range(8 + 512 * pal, len(t), 16388)
    pos = [unpack("HH", t, a) for a in placas]
    if len(set(pos)) == 1:
        pos = [((i % cols) * 64, (i // cols) * 128) for i in range(len(pos))]
    for a, (x, y) in zip(placas, pos):
        out[y : y + 128, x * 2 : x * 2 + 128] = np.frombuffer(
            t, "u1", 16384, a + 4
        ).reshape(128, 128)
    return out


def mascara(n):
    sp, g, p = mapas[n]
    rgb = fundo(names[n])
    h, w = rgb.shape
    atlas = np.zeros((256, 1024), "u1")
    valido = np.zeros_like(atlas)
    for t in get(n)[1:-3]:
        if len(t) < 20 or unpack("I", t, 4)[0] != 9:
            continue
        pos = 12 + unpack("I", t, 8)[0]
        x, y, a, b = unpack("4H", t, pos)
        x = (x - 384) * 2
        if x < 0 or x + 2 * a > 1024 or y + b > 256:
            continue
        atlas[y : y + b, x : x + 2 * a] = np.frombuffer(
            t, "u1", 2 * a * b, pos + 8
        ).reshape(b, -1)
        valido[y : y + b, x : x + 2 * a] = 1
    eye = p[:3] * 2.0
    frente = p[3:6] * 2.0 - eye
    frente /= np.linalg.norm(frente)
    vertical = np.hypot(frente[0], frente[2])
    zbuf = np.zeros_like(rgb)
    for q, i in recortes(n):
        x, y = q[-3:-1]
        u, v, a, b, X, Y, Z, _, _ = i
        if (
            min(a, b) <= 0
            or min(x, y, u, v) < 0
            or x + a > w
            or y + b > h
            or u + a > 1024
            or v + b > 256
        ):
            continue
        if not valido[v : v + b, u : u + a].all():
            continue
        src = atlas[v : v + b, u : u + a]
        dst = rgb[y : y + b, x : x + a]
        # Somente a própria faixa do fundo. Ignora sprites ativados por script
        # e folhas externas que não reproduzem essa área pixel por pixel.
        mask = src != 255
        if not mask.any() or not np.array_equal(src[mask], dst[mask]):
            continue
        depth = np.dot(np.array((X, Y, Z)) - eye, frente)
        if depth <= 0:
            continue
        # Para cada raio que cruza o plano, converter a distância acima do
        # chão para a unidade de altura que o rasterizador dos atores usa.
        faixa = (sp[0, 1] - eye[1]) * p[27] / depth - frente[1] * p[27]
        alturas = faixa - vertical * (y + np.arange(b) + 0.5 - h / 2)
        info = np.clip(np.rint(alturas), 0, 255).astype("u1")
        alvo = zbuf[y : y + b, x : x + a]
        np.maximum(alvo, info[:, None] * mask, out=alvo)
    return zbuf


def png_mascara(path, p):
    import zlib

    def bloco(tag, t):
        return (
            struct.pack(">I", len(t)) + tag + t + struct.pack(">I", zlib.crc32(tag + t))
        )

    h, w = p.shape
    header = struct.pack(">IIBBBBB", w, h, 8, 0, 0, 0, 0)
    corpo = zlib.compress(b"".join(b"\0" + r.tobytes() for r in p), 6)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + bloco(b"IHDR", header)
        + bloco(b"IDAT", corpo)
        + bloco(b"IEND", b"")
    )


def gravar():
    dados = bytearray()
    mascaras = {n: mascara(n) for n in terrenos}

    def put(fmt, *vals):
        dados.extend(struct.pack("<" + fmt, *vals))

    put("4sH", b"DWI1", len(terrenos))
    relatorio = {}
    for n, m in terrenos.items():
        arcos = saidas(n)
        pontos = [m.portas[k] for k, *_ in arcos]
        inicio = m.ponto(m.inicio, 22, 2.7, pontos)
        # O corredor de YAKA26 tem piso atrás de uma parede. Escolher um
        # ponto inicial visível a partir do recorte original, sem mover a parede.
        z = mascaras[n]
        x, y = map(int, inicio)
        if z[max(0, y - 18), x] > 35:
            i, j = m.xy.astype(int).T
            custo = np.linalg.norm(m.xy - inicio, axis=1)
            for dy in (0, 6, 12, 18, 24, 30):
                custo += np.where(z[np.maximum(j - dy, 0), i] > 5, 1e4, 0)
            inicio = m.xy[custo.argmin()]
        # No passeio livre o centro de OMOC05 e OMOC07 coincide com um
        # guarda. Entrar pelo sul como na campanha deixa espaço para a dupla.
        if n in (148, 150):
            inicio = m.spawn[0]
        put("3H12s", n, m.w, m.h, names[n].encode("ascii"))
        put("18f", *m.hom.flat, *m.inv.flat)
        put("22f", *inicio, *np.array(m.spawn).flat)
        dados.extend(m.grade.tobytes())
        put("B", len(arcos))
        rot = []
        for k, t, s, r in arcos:
            orig = tuple(m.portas[k])
            dest = tuple(chegada(t, s))
            put("2fH2fB", *orig, t, *dest, k)
            rot.append(
                dict(
                    gatilho=k,
                    em=orig,
                    destino=int(t),
                    entrada=int(s),
                    chegada=dest,
                    volta=r,
                )
            )
        relatorio[n] = dict(
            nome=names[n], largura=m.w, altura=m.h, inicio=tuple(inicio), saidas=rot
        )
    pasta = BASE / "recursos/ilha"
    pasta.mkdir(parents=True, exist_ok=True)
    (pasta / "rotas.bin").write_bytes(dados)
    qtd = 0
    for n, z in mascaras.items():
        relatorio[n]["oclusao"] = int((z > 0).sum())
        if z.any():
            png_mascara(pasta / (names[n] + ".png"), z)
            qtd += 1
    print(qtd, "máscaras de profundidade")
    debug = BASE.parent / "local/pc/rotas"
    debug.mkdir(parents=True, exist_ok=True)
    (debug / "rotas.json").write_text(json.dumps(relatorio, indent=2))
    print(
        len(terrenos),
        "áreas;",
        len(rotas),
        "saídas;",
        len(set(n for n, _ in rotas)),
        "áreas com saída; componentes:",
        [len(c) for c in componentes(rotas)][:8],
    )


if __name__ == "__main__":
    gravar()
