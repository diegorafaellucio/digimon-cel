"""Câmera estática de cada MAP da cópia USA. Não lê saves nem executa o jogo.

python -B pc/exportar-cameras-combate.py
python -B pc/exportar-cameras-combate.py --verificar

O centro é metade do tamanho do mapa, em pixels. O enquadramento efetivo
depende também da rolagem no instante da decisão. A projeção em combate
usa a translação do osso 1, segundo BTL_REL.BIN + 0x5CB0..0x5D38.
"""
import argparse
from collections import Counter
import json
from math import isqrt
from pathlib import Path
import struct
import sys

PC = Path(__file__).resolve().parent
LOCAL = PC.parent / "local"
ARQUIVO = PC / "recursos/dados/cameras-combate.json"
sys.dont_write_bytecode = True
sys.path.insert(0, str(PC.parent / "src/maps"))
from referencias import DISC, Disc, unpack


def exigir(ok, mensagem):
    if not ok:
        raise ValueError(mensagem)


def raiz_ps1(n):
    # SquareRoot0, SLUS 0x8009A810. A aproximação por tabela antes de
    # normalizar as direções afeta inclusive a translação da câmera.
    if not n:
        return 0
    zeros = (32 - n.bit_length()) & ~1
    indice = (n << zeros) >> 24
    valor = isqrt(indice << 18)
    return (valor << ((31 - zeros) >> 1)) >> 12


def dividir(x, y):
    # DIV do R3000 trunca em direção a zero.
    return -(abs(x) // y) if x < 0 else x // y


def matriz(vista):
    # GsSetRefView2, SLUS 0x80098E18, orientação de mapa sem rotação Z
    # ou pai. O helper 0x80098C48 reduz as coordenadas de trabalho.
    k = max(0, max(map(abs, vista)).bit_length() - 15)
    x, y, z = [(vista[i + 3] >> k) - (vista[i] >> k) for i in range(3)]
    total = raiz_ps1(x*x + y*y + z*z)
    plano = raiz_ps1(x*x + z*z)
    exigir(total, "Posição e alvo de câmera coincidem.")
    a, b = dividir(y << 12, total), dividir(plano << 12, total)
    c, d = (-dividir(x << 12, plano), dividir(z << 12, plano)) if plano else (0, 4096)
    # Rx × Ry em ponto fixo. Multiplicações do GTE usam deslocamento
    # aritmético, inclusive nos valores negativos.
    r = [d, 0, c, (a*c) >> 12, b, (-a*d) >> 12, (-b*c) >> 12, a, (b*d) >> 12]
    t = [(-sum(r[i+j] * vista[j] for j in range(3))) >> 12 for i in (0, 3, 6)]
    return r, t


def ler_disco():
    with DISC.open("rb") as stream:
        disco = Disc(stream)
        exe = disco["SLUS_010.32"]
        # Tabela original. Verifica a identidade aritmética nos 192 casos.
        tabela = unpack("192H", exe, 0x1174EC - 0x90000)
        exigir(tabela == tuple(isqrt(i << 18) for i in range(64, 256)),
               "Tabela de raiz quadrada diferente da revisão USA.")
        mapas = {}
        for caminho in disco.files:
            if caminho.endswith(".MAP"):
                nome = Path(caminho).stem
                exigir(nome not in mapas, f"MAP repetido {nome}.")
                dados = disco[caminho]
                mapas[nome] = unpack("38i", dados, unpack("I", dados)[0])
        # Mesmos IDs de exportar-ilha.py. Aqui mantemos também o segundo
        # índice de YAKA25 para consultas vindas diretamente do jogo.
        nomes = {}
        for i in range(256):
            pos = 0x992D4 + i*16
            nome = exe[pos:pos+16].split(b"\0", 1)[0].decode("ascii", "replace")
            if nome in mapas:
                nomes[i] = nome
        exigir(nomes.get(65) == nomes.get(232) == "YAKA25", "Alias de YAKA25 divergente.")
        exigir(set(mapas) - set(nomes.values()) == {"MGEN17"}, "Entradas sem ID inesperadas.")
        nomes[256] = "MGEN17"
        exigir(len(nomes) == 243 and len(mapas) == 242, "Quantidade de mapas inesperada.")
    saida, vistas = {}, {}
    for i, nome in nomes.items():
        m = mapas[nome]
        # SLUS 0x800D5F9C..0x800D6030 dobra as seis coordenadas.
        vista = tuple(v*2 for v in m[:6])
        r, t = matriz(vista)
        exigir(0 < m[27] <= 65535 and min(m[36:38]) > 0, f"Lente ou tamanho inválido em {nome}.")
        saida[str(i)] = dict(codigo=nome, r=r, t=t, h=m[27], centro=[m[36]*64, m[37]*64])
        vistas[str(i)] = vista
    return saida, vistas


def verificar_ram(cameras, vistas):
    # Leituras locais já capturadas. O ID do MAP pode mudar antes de a
    # câmera anterior ser substituída. Não usar o ID sozinho como prova.
    por_mapa, sem_mapa, outros, falhas = Counter(), 0, 0, []
    for pasta in (LOCAL / "test", LOCAL / "pc"):
        for arquivo in sorted(pasta.rglob("*.ram")):
            if arquivo.stat().st_size != 2**21:
                continue
            ram = arquivo.read_bytes()
            sx, sy, w, h = unpack("hhBB", ram, 0x150C38)
            if not w or not h:
                sem_mapa += 1
                continue
            id_mapa = str(ram[0x134DA8])
            vista = unpack("6i", ram, 0x185BA8)
            nome = arquivo.relative_to(LOCAL).as_posix()
            instalado = cameras.get(id_mapa)
            if instalado is None or vista != vistas[id_mapa] or instalado["centro"] != [64*w, 64*h]:
                outros += 1
                print(f"Captura {nome} com ID {id_mapa} e câmera ou dimensões de outro mapa.")
                continue
            rt = unpack("9hxx3i", ram, 0x136F84)
            lente = unpack("i", ram, 0x134ED4)[0]
            if tuple(instalado["r"] + instalado["t"]) != rt or instalado["h"] != lente:
                falhas.append(f"{nome} {instalado['codigo']} R/T {rt}, lente {lente}")
                continue
            por_mapa[instalado["codigo"]] += 1
            offset = unpack("ii", ram, 0x134EC0)
            if offset != (w*64 - sx, h*64 - sy):
                outros += 1
                print(f"Captura {nome} com matriz e lente corretas, deslocamento dinâmico "
                      f"{offset} diferente de centro menos rolagem {(w*64 - sx, h*64 - sy)}.")
    print(f"RAM com matriz e lente confirmadas em {sum(por_mapa.values())} capturas "
          f"de {len(por_mapa)} mapas, {sem_mapa} sem dimensões e {outros} avisos.")
    if por_mapa:
        print("  " + ", ".join(f"{k} ({v})" for k, v in sorted(por_mapa.items())))
    exigir(not falhas, "Divergências na câmera estática em " + "\n".join(falhas))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verificar", action="store_true",
                        help="Confere os bytes do JSON e as capturas RAM disponíveis sem gravar.")
    args = parser.parse_args()
    cameras, vistas = ler_disco()
    dados = (json.dumps(cameras, separators=(",", ":")) + "\n").encode("utf-8")
    if args.verificar:
        exigir(ARQUIVO.read_bytes() == dados, "O JSON difere da exportação do disco local.")
        verificar_ram(cameras, vistas)
    else:
        ARQUIVO.write_bytes(dados)
    status = "confirmados" if args.verificar else "gravados"
    print(f"{len(cameras)} IDs {status}, 242 mapas, incluindo MGEN17 (256) "
          f"e YAKA25 (65 e 232). {len(dados)} bytes.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, KeyError, struct.error, ValueError) as erro:
        sys.exit(f"Falha ao processar as câmeras. {erro}")
