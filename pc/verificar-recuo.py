"""Reconstitui cada passo de recuo do Agumon rival na abertura de MAYO00.

Usa a captura sem comandos da edição USA. Cada passo parte das posições
gravadas no ciclo anterior. Não é uma simulação livre do duelo inteiro.
Sem opções grava o TSV após as verificações. --verificar só lê arquivos.
"""

import argparse
import json
import struct
import zlib
from collections import Counter
from pathlib import Path

PC = Path(__file__).resolve().parent
REF = PC.parent / "local/pc/referencia-luta"
DADOS = PC / "recursos/dados"
SAIDA = PC / "testes/recuo-mayo00.tsv"
COLUNAS = "ciclo x z parceiro_x parceiro_z proximo_x proximo_z bloqueado".split()
# Campos de sementes.py. Contador, RNG, duas entidades, dois combatentes,
# quatro contatos de 28 bytes e oito bytes do fim da amostra.
TAM = 414
PARCEIRO, RIVAL, CONTATOS = 6, 90, 294


def conferir(condicao, mensagem):
    if not condicao:
        raise ValueError(mensagem)


def ler(fmt, dados, pos):
    return struct.unpack_from("<" + fmt, dados, pos)


def rumo(dx, dz, tabela):
    # SLUS 800A37FC. No clipe frontal o Agumon olha para o contato.
    x, z = abs(dx), abs(dz)
    indice = min(511, min(x, z) * 512 // max(x, z, 1))
    a, = ler("h", tabela, 2 * indice)
    if x > z:
        a = 1023 - a
    if dz < 0:
        a = 2048 - a
    if dx < 0:
        a = -a
    return (a + 2048) & 4095


def projetar(ponto, matriz, h, offset):
    # RTPS do GTE, com a recíproca UNR usada em referencia-luta/projecao.py.
    x, y, z = (matriz[9 + i] + (sum(matriz[3 * i + j] * ponto[j]
                                  for j in range(3)) >> 12) for i in range(3))
    conferir(0 < h < 2 * z < 131072, "Projeção fora do intervalo da captura")
    shift = 16 - z.bit_length()
    d = z << shift
    u = max(0x101, (0x40000 // (0x100 + ((d - 0x7fc0) >> 7)) + 1) // 2)
    w = (0x2000080 - d * u) >> 8
    v = (0x80 + w * u) >> 8
    q = min((v * (h << shift) + 0x8000) >> 16, 0x1ffff)
    return (q * x >> 16) + offset[0], (q * y >> 16) + offset[1]


def fora(antes, depois, raio, camera):
    # 800D3648 e 800D38D4. Na repetição interna, o índice dos sinais
    # de X e Z depende apenas da altura, gerando dois pontos distintos.
    for lateral, altura in ((-raio, 0), (raio, -200)):
        def tela(p):
            return projetar((p[0] + lateral, altura, p[1] + raio), *camera)

        for a, b, limite in zip(tela(antes), tela(depois), (300, 220)):
            if b < min(20, a) or b > max(limite, a):
                return True
    return False


def colisao(antes, depois, raio, obstaculo, outro):
    # SLUS 800D50DC, 800D5340 e 800D3858. Só as arestas que avançam
    # podem bater no quadrado da outra entidade. Os limites são inclusivos.
    x, z = depois
    lx, lz = x - obstaculo[0], z - obstaculo[1]
    if max(abs(lx), abs(lz)) > raio + outro:
        return False
    return ((x < antes[0] and abs(lx - raio) <= outro)
            or (x > antes[0] and abs(lx + raio) <= outro)
            or (z < antes[1] and abs(lz - raio) <= outro)
            or (z > antes[1] and abs(lz + raio) <= outro))


def reconstruir():
    ram = (REF / "29.ram").read_bytes()
    dados = zlib.decompress((REF / "semente-00-duelo.zlib").read_bytes())
    conferir(len(dados) == 1232 * TAM, "Captura de duelo incompleta")
    tabela = (DADOS / "angulos-reacao.bin").read_bytes()
    conferir(tabela == ram[0x11fa1c:0x11fe1c] + ram[0x117960:0x11b960],
             "Tabelas de ângulos diferentes da RAM")
    passos = json.loads((DADOS / "reacao-combate.json").read_bytes())["3"]["40"]
    conferir(len(passos) == 41, "Duração inesperada do clipe 40")
    cam = json.loads((DADOS / "cameras-combate.json").read_bytes())["109"]
    m = ler("9hxx3i", ram, 0x136f84)
    h, = ler("i", ram, 0x134ed4)
    offset = ler("2i", ram, 0x134ec0)
    conferir(cam["codigo"] == "MAYO00" and cam["r"] + cam["t"] == list(m)
             and cam["h"] == h and offset == (0, 294), "Câmera de MAYO00 divergente")
    # ENTITY_TABLE[0] e raio do modelo. Em batalha, o treinador só é
    # ignorado nos clipes 35 e 36 (800D47AC), nunca no clipe 40.
    ent, = ler("I", ram, 0x12f344)
    especie, pos = ler("2I", ram, ent & 0x1fffff)
    treinador = ler("i4xi", ram, (pos & 0x1fffff) + 120)
    rt, = ler("h", ram, 0x12cecc + 52 * especie)
    r, = ler("h", ram, 0x12cecc + 52 * 3)
    conferir((especie, treinador, rt, r) == (0, (1822, 1692), 100, 120),
             "Treinador ou medidas das entidades divergentes")

    inicios = []
    for base in range(0, len(dados), TAM):
        ciclo, = ler("H", dados, base)
        conferir(ciclo == 1 + base // TAM, "Captura com ciclos fora de ordem")
        if dados[base + RIVAL + 46] == 40 and dados[base + RIVAL + 28] == 1:
            inicios.append(ciclo)
    conferir(inicios == [12, 85, 617, 827, 1189], "Reações diferentes das cinco esperadas")
    linhas = ["\t".join(COLUNAS)]
    antigas, causas = [], Counter()
    for inicio in inicios:
        base = (inicio - 1) * TAM
        alvo, _, cx, _, cz = ler("ii3h", dados, base - TAM + CONTATOS)
        conferir(alvo == 4, f"Falta contato com o rival antes do ciclo {inicio}")
        px, pz = ler("i4xi", dados, base + RIVAL + 16)
        angulo = rumo(cx - (px >> 15), cz - (pz >> 15), tabela)
        sn, cs = ler("hh", tabela, 1024 + 4 * angulo)
        for i, (x, z) in enumerate(passos):
            ciclo = inicio + i + 1
            off = base + i * TAM
            rival = off + RIVAL
            conferir(dados[rival + 46] == 40 and dados[rival + 28] == i + 1
                     and ler("I", dados, rival)[0] == ler("I", dados, off + PARCEIRO)[0] == 3,
                     f"Entidade ou clipe inesperado no ciclo {ciclo}")
            sx, sz = ler("i4xi", dados, rival + 16)
            a, b = ler("i4xi", dados, off + PARCEIRO + 16)
            parceiro = (a >> 15, b >> 15)
            antes = (sx >> 15, sz >> 15)
            # 800C25C0. Conservar a fração Q15 até depois da rotação.
            nx = sx + 8 * (x * cs + z * sn)
            nz = sz + 8 * (z * cs - x * sn)
            depois = (nx >> 15, nz >> 15)
            registrado = (dados[rival + TAM + 48] >> 1) & 1
            real = ler("i4xi", dados, rival + TAM + 16)
            conferir(real == ((sx, sz) if registrado else (nx, nz)),
                     f"Passo ou fração incorretos no ciclo {ciclo}")
            tela = fora(antes, depois, r, (m, h, offset))
            radial = sum((p - q) ** 2 for p, q in zip(depois, parceiro)) < (2 * r) ** 2
            if (tela or radial) != registrado:
                antigas.append(ciclo)
            if tela:
                causa = "câmera"
            elif colisao(antes, depois, r, treinador, rt):
                causa = "treinador"
            elif colisao(antes, depois, r, parceiro, r):
                causa = "parceiro"
            else:
                causa = "livre"
            conferir((causa != "livre") == registrado, f"Bloqueio divergente no ciclo {ciclo}")
            causas[causa] += 1
            linha = (ciclo, *antes, *parceiro, *depois, registrado)
            linhas.append("\t".join(map(str, linha)))

    total = len(linhas) - 1
    conferir(total == 205 and antigas == [13, *range(35, 48), 87, 88],
             "A comparação radial mudou")
    print(f"MAYO00, 5 reações. Regra radial anterior {total - len(antigas)}/{total}.")
    print("Ciclos divergentes na regra anterior", *antigas)
    print(f"Regra do SLUS {total}/{total}.", ", ".join(f"{v} {k}" for k, v in causas.items()))
    return ("\n".join(linhas) + "\n").encode("ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verificar", action="store_true", help="Confere o TSV sem regravá-lo.")
    args = parser.parse_args()
    conteudo = reconstruir()
    if args.verificar:
        conferir(SAIDA.read_bytes() == conteudo, "O TSV não corresponde à captura")
        print("TSV conferido.", SAIDA.name)
    else:
        SAIDA.write_bytes(conteudo)
        print("TSV gravado.", SAIDA.name)
