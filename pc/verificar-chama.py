"""Extrai os contatos de Spit Fire das leituras de RAM de MAYO00.

python -B verificar-chama.py              gera testes/chama-mayo00.tsv
python -B verificar-chama.py --verificar  confere a extração sem gravar

O relógio é BATTLE_FRAME_COUNT, em ciclos de combate. "inicio" vem da
operação da técnica, e "contato" do objeto na fila, antes de dano ou defesa.
x,z e alvo_x,alvo_z são os pés em inicio+9, última amostra antes da emissão.
angulo é a direção calculada desses pés, com a tabela do disco. angulo_fila
é a palavra lida após o XYZ, que vale zero nos contatos após a emissão.
impacto é medido. boca_est é a origem inferida recuando passos inteiros
de 35 unidades, e só coincide por construção com o impacto no voo zero.
"""

import argparse
import csv
import hashlib
import io
import struct
import zlib
from collections import Counter
from pathlib import Path

PC = Path(__file__).resolve().parent
RAM = PC.parent / "local/pc/referencia-luta"
TESTES = PC / "testes"
SAIDA = TESTES / "chama-mayo00.tsv"
ANG = (PC / "recursos/dados/angulos-reacao.bin").read_bytes()
N = 414  # CAMPOS de local/pc/referencia-luta/sementes.py
AUTORES = {1: "parceiro", 4: "rival"}


def tabela(nome, resumo):
    texto = (TESTES / nome).read_text(encoding="utf-8-sig")
    if hashlib.sha256(texto.encode()).hexdigest() != resumo:
        raise ValueError(f"Referência alterada em {nome}")
    return list(csv.DictReader(texto.splitlines(), delimiter="\t"))


def rumo(x, z, alvo_x, alvo_z):
    # SLUS 800A37FC, mesmo sistema de reacao.rs, volta de 4096.
    dx, dz = alvo_x - x, alvo_z - z
    a, b = abs(dx), abs(dz)
    i = min(511, min(a, b) * 512 // max(a, b, 1))
    r = struct.unpack_from("<h", ANG, 2 * i)[0]
    if a > b:
        r = 1023 - r
    if dz < 0:
        r = 2048 - r
    return (2048 + (-r if dx < 0 else r)) & 4095


def pes(dados, ciclo, entidade):
    # Entidades 801557A8 e 801558F8, coordenadas XZ da raiz em Q15.
    base = (ciclo - 1) * N + {1: 6, 4: 90}[entidade]
    x, z = struct.unpack_from("<i4xi", dados, base + 16)
    return x >> 15, z >> 15


def extrair(duelo, golpes):
    caso = int(duelo["caso"])
    dados = zlib.decompress((RAM / f"semente-{caso:02}-duelo.zlib").read_bytes())
    if hashlib.sha256(dados).hexdigest() != duelo["sha256"]:
        raise ValueError(f"Captura alterada no caso {caso}")
    assert len(dados) == N * int(duelo["duracao_ciclos"])
    ultimos = {}
    usados = set()
    for base in range(0, len(dados), N):
        t, = struct.unpack_from("<H", dados, base)
        assert t == base // N + 1
        for ator, nome in AUTORES.items():
            if g := golpes.get((caso, nome, t)):
                assert pes(dados, t, ator) == (int(g["x"]), int(g["z"]))
                ultimos[ator] = g
        # Quatro AttackObject em 80137A24, 28 bytes por registro.
        for p in range(base + 294, base + 406, 28):
            alvo, tipo, ix, iy, iz, campo, fx, modo, autor = struct.unpack_from(
                "<ii4hiii", dados, p)
            if alvo == -1:
                continue
            assert {autor, alvo} == {1, 4} and tipo == 1
            g = ultimos[autor]
            if g["tecnica"] != "2":
                assert (g["tecnica"], fx, modo) == ("43", 3, 0)
                continue
            assert (fx, modo) == (0 if autor == 1 else 2, 1)
            inicio = int(g["ciclo"])
            voo = t - inicio - 10
            assert voo >= 0 and (autor, inicio) not in usados
            usados.add((autor, inicio))
            x, z = pes(dados, inicio + 9, autor)
            ax, az = pes(dados, inicio + 9, alvo)
            cx, cz = pes(dados, t, autor)
            tx, tz = pes(dados, t, alvo)
            ang = rumo(x, z, ax, az)
            assert campo == (ang if voo == 0 else 0)
            sn, cs = struct.unpack_from("<hh", ANG, 1024 + 4 * ang)
            bx = ix - voo * ((-35 * sn) >> 12)
            bz = iz - voo * ((-35 * cs) >> 12)
            yield dict(caso=caso, autor=AUTORES[autor], inicio=inicio, contato=t,
                       x=x, z=z, alvo_x=ax, alvo_z=az, angulo=ang,
                       impacto_x=ix, impacto_y=iy, impacto_z=iz,
                       angulo_fila=campo, voo=voo, boca_est_x=bx, boca_est_z=bz,
                       contato_x=cx, contato_z=cz, alvo_contato_x=tx, alvo_contato_z=tz,
                       angulo_inicio=rumo(*(int(g[k]) for k in ("x", "z", "alvo_x", "alvo_z"))),
                       angulo_contato=rumo(cx, cz, tx, tz))


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--verificar", action="store_true", help="somente leitura")
    args = ap.parse_args()
    duelos = tabela("sementes-ps1-mayo00.tsv",
                    "76ac3b20ffed1e5a9ffd7047d018dd89d7a4219bd1857848ce8714650823f3e1")
    golpes = tabela("sementes-ps1-golpes.tsv",
                    "9ba9e63fa9eff276ae596895428548f60405b67ccd55d598b295eb9444df242b")
    por_ciclo = {(int(g["caso"]), g["autor"], int(g["ciclo"])): g for g in golpes}
    linhas = [r for d in duelos for r in extrair(d, por_ciclo)]
    curtos = [r for r in linhas if r["voo"] == 0]
    assert Counter(r["autor"] for r in linhas) == {"parceiro": 234, "rival": 120}
    assert Counter(r["autor"] for r in curtos) == {"parceiro": 49, "rival": 3}
    assert sum(r["caso"] == 0 for r in curtos) == 2
    assert all(r["impacto_y"] == -180 for r in linhas)
    for campo in ("angulo_inicio", "angulo", "angulo_contato"):
        iguais = sum(r[campo] == r["angulo_fila"] for r in curtos)
        print(f"{campo} na emissão imediata: {iguais}/{len(curtos)}")
    buf = io.StringIO()
    w = csv.DictWriter(buf, fieldnames=list(linhas[0]), delimiter="\t", lineterminator="\n")
    w.writeheader()
    w.writerows(linhas)
    if args.verificar:
        if SAIDA.read_text(encoding="utf-8-sig") != buf.getvalue():
            raise SystemExit(f"Extração divergente de {SAIDA}")
    else:
        SAIDA.write_bytes(buf.getvalue().encode())
    print(f"{SAIDA.name} OK, {len(linhas)} contatos em {len(duelos)} lutas incluindo o controle.")


if __name__ == "__main__":
    main()
