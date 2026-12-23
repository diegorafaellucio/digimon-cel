"""Extrai do disco USA a medalha Ending e as estampas do álbum para o painel do jogador.
Execute python -B pc/medalha.py antes da compilação do PC.
"""
from pathlib import Path
import struct
import sys

PC = Path(__file__).resolve().parent
sys.path.insert(0, str(PC.parent / "src/maps"))
from referencias import Disc, DISC, unpack


def extrair(d, indice=10):
    exe = d["SLUS_010.32"]
    # No SLUS +0x6f840 e +0x6f85c, SetMedale / CheckMedale somam 364.
    base = unpack("H", exe, 0x6f840)[0]
    assert base == 364 == unpack("H", exe, 0x6f85c)[0]
    assert 0 <= indice < 15
    nome = unpack("I", exe, 0x94828 + 4 * indice)[0] - 0x80090000
    desc = unpack("I", exe, 0x948e0)[0] - 0x80090000
    if indice == 374 - base:
        assert exe[nome:].startswith(b"Ending\0")
    if indice == 372 - base:
        assert exe[nome:].startswith(b"Perfect Curling\0")
    assert exe[desc:].startswith(b"Finished the game\0")

    tmd = d["ETCNA/MEDAL.TMD"]
    assert unpack("3I", tmd) == (65, 0, 1)
    vert, nv, norm, nn, comandos, nf, escala = unpack("7I", tmd, 12)
    assert (nv, nn, nf, escala) == (24, 48, 22, 0)
    # Guarda posições e normais locais sem a quarta coordenada de alinhamento.
    out = bytearray(b"MDL1")
    for inicio, tamanho in [(vert, nv), (norm, nn)]:
        for i in range(tamanho):
            pos = 12 + inicio + 8 * i
            out.extend(tmd[pos:pos + 6])

    for i in range(nf):
        pos = 12 + comandos + 36 * i
        assert unpack("4B", tmd, pos) == (12, 8, 0, 0x3c)
        for j in range(4):
            u, v, reg = unpack("BBH", tmd, pos + 4 + 4 * j)
            normal, ponto = unpack("HH", tmd, pos + 20 + 4 * j)
            assert normal < nn and ponto < nv and u < 24 and 176 <= v < 208
            if j == 0:
                assert reg == 0x7c07
            if j == 1:
                assert reg == 24
            out.extend([ponto, normal, u, v - 176])

    # Cópia de VRAM da medalha selecionada, SLUS +0x524a4. A faixa
    # começa em X=518 palavras de 16 bits. Cada palavra contém 4 cores.
    tim = d["ETCDAT/SBOY.TIM"]
    magic, tipo, tamanho = unpack("3I", tim)
    assert (magic, tipo) == (16, 8)
    cx, cy, cw, ch = unpack("4H", tim, 12)
    tx, ty, tw, th = unpack("4H", tim, 12 + tamanho)
    assert (cx, cy, cw, ch) == (112, 488, 16, 16)
    assert (tx, ty, tw, th) == (512, 256, 64, 256)
    clut = 0x7c07
    paleta = unpack("16H", tim, 20 + ((clut >> 6) - cy) * cw * 2)
    u0 = (518 + 6 * (indice % 9) - tx) * 4
    v0 = 432 + 32 * (indice // 9) - ty
    for j in range(v0, v0 + 32):
        for i in range(u0, u0 + 24):
            par = tim[20 + tamanho + 2 * tw * j + i // 2]
            cor = paleta[(par >> (4 * (i & 1))) & 15]
            out.extend(struct.pack("<H", cor))
    assert len(out) == 2324
    return out


if __name__ == "__main__":
    with DISC.open("rb") as f:
        disco = Disc(f)
        medalha = extrair(disco)
        estampas = b"".join(extrair(disco, i)[-1536:] for i in range(15))
        assert estampas[15360:16896] == medalha[-1536:]
        (PC / "recursos/icones/estampas.dat").write_bytes(estampas)
    dest = PC / "recursos/icones/medalha.dat"
    dest.write_bytes(medalha)
    print(f"{dest.name}: {len(medalha)} bytes, 22 faces, 24 x 32 texels.")
