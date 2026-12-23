"""Giga Freeze, sons da API 1C. Rode com -B e --verificar para apenas conferir."""
from pathlib import Path
import argparse
import hashlib
import runpy
import struct

destino = Path(__file__).resolve().parent
projeto = next(p for p in destino.parents if (p / 'pc/efeito-estatua.py').exists())
audio = runpy.run_path(str(projeto / 'pc/efeito-estatua.py'))


def ler(b, p, formato='I'):
    return struct.unpack_from('<' + formato, b, p)


def gerar(verificar):
    with audio['DISC'].open('rb') as f:
        d = audio['Disc'](f)
        exe = d['SLUS_010.32']
        bt = d['BTL_REL.BIN']
        sb = d['SOUND/VHB/SB.VHB']
        efe = d['ETCHI/EFEDAT.EFE'][16*20480:17*20480]
    assert ler(efe, 0x30) == (272,)
    assert ler(efe, 0x8de, '4H') == (0xcd0a, 1, 0, 0x1c0e)
    assert ler(efe, 0x916, '3H') == (0xcd00, 27, 0)
    assert ler(efe, 0x926, '4H') == (0xcd0a, 38, 0, 0x1c0e)
    # Tabela do interpretador. Nenhum dos índices 1 e 38 passa pelo ramo de exceções.
    assert ler(bt, 0x2081c + 8*0x1c, 'II') == (0x1c, 0x8006bec0)
    assert 0x8006bec0 - 0x80052ae0 == 0x193e0
    assert [ler(bt, p)[0] for p in (0x19408, 0x19414, 0x19420, 0x1942c)] == [0x24010012, 0x24010020, 0x24010021, 0x24010022]
    assert ler(bt, 0x19438, 'II') == (0x0c0318dd, 0x24040008)
    # Despacho 800C6374 e carregador 800C65E4, da versão SLUS_010.32.
    for p, v in ((0xc6390, 0x24010008), (0xc639c, 0x04a10003),
                 (0xc63c8, 0x2042003c), (0xc63d8, 0x0c031875),
                 (0xc65f8, 0x24040008), (0xc65fc, 0x24a57ea0), (0xc6600, 0x0c0316b6)):
        assert ler(exe, p - 0x90000) == (v,)
    assert exe[0x97ea0:0x97ea9] == b'SOUND\\SB\0'
    h, dados, fim = ler(sb, 0, '3I')
    assert sb[h:h+4] == b'pBAV' and fim == len(sb)
    g = audio['canion']['gauss']()
    pasta = destino / 'recursos/som'
    if not verificar:
        pasta.mkdir(parents=True, exist_ok=True)
    for codigo, vag, inicio, comprimento, tamanho in [(1, 2, 8764, 4160, 42098), (38, 35, 139852, 4896, 49575)]:
        prog, tom = divmod(codigo, 16)
        nota = tom + 60
        vo = h + 0x820 + 512 * prog + 32 * tom
        assert sb[vo+4:vo+8] == bytes((nota+36, 0, nota, nota))
        assert ler(sb, vo+22, 'H') == (vag,)
        tab = ler(sb, dados - 512, '256H')
        assert dados + 8*sum(tab[1:vag]) == inicio and tab[vag]*8 == comprimento
        pcm = audio['converter'](exe, {8: sb}, g, (8, prog, nota))
        assert ler(pcm, 0, '4s2I') == (b'PCM1', 32000, 0) and len(pcm) == tamanho * 4 + 12
        arq = pasta / f'giga-efe-{codigo}.pcm'
        if verificar:
            assert arq.read_bytes() == pcm
        else:
            arq.write_bytes(pcm)
        print(arq.name, hashlib.sha256(pcm).hexdigest())


if __name__ == '__main__':
    arg = argparse.ArgumentParser()
    arg.add_argument('--verificar', action='store_true')
    gerar(arg.parse_args().verificar)
