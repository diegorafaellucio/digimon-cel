"""Exporta as peças de Digimon Curling do disco USA do jogador.

Execute python -B pc/pedras.py. KARRING.TMD contém quatro trios com
empunhadura neutra, vermelha e azul. As paletas e a textura pertencem ao
mapa da pista, não ao arquivo do modelo.
"""
from pathlib import Path
from struct import pack, pack_into
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / "src/maps"))
from referencias import DISC, Disc, unpack


def gravar_modelo(out, tmd, modelo):
    vert, nv, norm, nn, comandos, nf, escala = unpack("7I", tmd, 12 + 28 * modelo)
    assert (nv, nn, nf, escala) == (
        (42, 42, 36, 0), (42, 42, 36, 0), (39, 39, 33, 0), (78, 78, 64, 0)
    )[modelo // 3]
    out.extend([nv, nn, nf])
    # A ordem de normais e vértices não é intercambiável entre todos os trios.
    for inicio, n in ((vert, nv), (norm, nn)):
        for i in range(n):
            off = 12 + inicio + 8 * i
            out.extend(tmd[off:off + 6])

    pos = 12 + comandos
    for _ in range(nf):
        _, palavras, flags, modo = unpack("4B", tmd, pos)
        assert flags == 0 and modo in (0x34, 0x38, 0x3c)
        n = 4 if modo & 8 else 3
        if modo == 0x38:
            # Uma face Gouraud cinza sem textura na pedra pesada.
            assert modelo // 3 == 2 and unpack("3B", tmd, pos + 4) == (200, 200, 200)
            pal = 7
            uv = [(0, 0, 0)] * 4
            ind = pos + 8
        else:
            uv = [unpack("BBH", tmd, pos + 4 + j * 4) for j in range(n)]
            pal = uv[0][2] - 0x7980
            assert 0 <= pal < 7 and uv[1][2] == 10
            ind = pos + 4 + 4 * n
        out.append(pal | (0x80 if n == 3 else 0))
        for j, (u, v, _) in enumerate(uv):
            normal, ponto = unpack("HH", tmd, ind + j * 4)
            assert normal < nn and ponto < nv and v < 24 and u < 240
            out.extend([ponto, normal, u, v])
        pos += 4 + 4 * palavras
        assert pos == ind + 4 * n


def extrair(disco):
    pista = disco["MAP/MAP10/FRZL17.MAP"]
    tim = unpack("I", pista, 8)[0]
    magic, tipo, bloco = unpack("3I", pista, tim)
    assert (magic, tipo, bloco) == (16, 8, 524)
    assert unpack("4H", pista, tim + 12) == (0, 486, 16, 16)
    assert unpack("4H", pista, tim + bloco + 12) == (640, 0, 64, 88)
    tmd = disco["ETCDAT/KARRING.TMD"]
    assert unpack("3I", tmd) == (65, 0, 12)
    out = bytearray(b"KAR1" + bytes(24))
    # Apenas as sete CLUTs e as 24 primeiras linhas de 4 bpp da pista.
    ini = tim + 20
    out.extend(pista[ini:ini + 7 * 32])
    ini += bloco
    out.extend(pista[ini:ini + 128 * 24])
    for modelo in range(12):
        pack_into("<H", out, 4 + 2 * modelo, len(out))
        gravar_modelo(out, tmd, modelo)
    return out


if __name__ == "__main__":
    with DISC.open("rb") as f:
        dados = extrair(Disc(f))
    arquivo = PC / "recursos/dados/pedras.dat"
    arquivo.write_bytes(dados)
    print(f"{arquivo.name} · 12 peças de curling, 507 faces · {len(dados)} bytes")
