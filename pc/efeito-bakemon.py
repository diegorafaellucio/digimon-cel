"""python -B local/pc/efeito-bakemon.py [--verificar]

Efeito 279 dos clipes de EBAK no disco USA. Se instalado em pc/ ao lado
de exportar-som.py, grava diretamente em recursos/som/bakemon.pcm.
"""
import argparse
from pathlib import Path
import runpy
import struct
import sys

import numpy as np
from scipy.signal import resample_poly

AQUI = Path(__file__).resolve().parent
INSTALADO = (AQUI / 'exportar-som.py').is_file()
RAIZ = AQUI.parent if INSTALADO else AQUI.parents[1]
DESTINO = AQUI / ('recursos/som/bakemon.pcm' if INSTALADO else 'efeito-bakemon.pcm')
sys.path.insert(0, str(RAIZ / 'src/maps'))
from referencias import Disc, DISC, unpack


def efeitos(mmd, ossos, clipe):
    """Comandos 4 do fluxo de animação, numerados a partir de 1."""
    tabela, = unpack('I', mmd, 4)
    p = tabela + unpack('I', mmd, tabela + 4 * clipe)[0]
    cab, = unpack('H', mmd, p)
    p += 2 + (ossos - 1) * (18 if cab & 0x8000 else 12)
    eventos = []
    for quadro in range(1, cab & 0x7fff):
        if unpack('H', mmd, p)[0] >> 12 == 1:
            p += 2
        while unpack('H', mmd, p)[0] & 4095 == quadro:
            op = unpack('H', mmd, p)[0] >> 12
            p += 2
            if op == 0:
                while (mascara := unpack('H', mmd, p)[0]) & 0x8000:
                    p += 4 + 2 * (mascara & 0x7fc0).bit_count()
            elif op == 4:
                eventos.append((quadro, unpack('H', mmd, p)[0]))
                p += 2
            else:
                p += {1: 0, 2: 2, 3: 6}[op]
    return eventos


def selecionar(exe, mmd, sl):
    assert exe[0xa3b44+8*157:0xa3b44+8*158].rstrip(b'\0') == b'EBAK'
    ossos, = unpack('I', exe, 0x9ceb4 + 52*157 + 20)
    eventos = {c: efeitos(mmd, ossos, c) for c in (4, 29, 13)}
    assert eventos == {4: [], 29: [(15, 279)], 13: [(18, 279)]}, eventos
    # SLUS 800C1ECC separa os bytes. O banco 1 segue 800C639C:
    # programa = índice / 16, nota = 60 + resto. 800C61D4 seleciona
    # os tons em VAB + 0x820 + 512*programa pelo byte de nota superior.
    for endereco, instrucao in (
        (0xc1f20, 0x0c0318dd), (0xc1f24, 0x30a500ff),
        (0xc63a0, 0x0005c903), (0xc63b8, 0x30a2000f),
        (0xc63c8, 0x2042003c), (0xc63d8, 0x0c031875),
        (0xc6224, 0x24570820), (0xc6228, 0x00051240),
        (0xc6250, 0x90420007), (0xc62a0, 0x0c033a81),
    ):
        assert unpack('I', exe, endereco - 0x90000)[0] == instrucao
    banco, indice = divmod(eventos[29][0][1], 256)
    programa, resto = divmod(indice, 16)
    nota = 60 + resto
    assert (banco, programa, nota) == (1, 1, 67)
    h, dados, fim = unpack('3I', sl)
    assert sl[h:h+4] == b'pBAV' and fim == len(sl)
    assert unpack('H', sl, h+18)[0] == 2
    # A captura local não é necessária para regenerar o áudio. Quando
    # disponível, confronte o banco ativo com o cabeçalho e os 32 tons.
    captura = RAIZ / 'local/pc/referencia-luta/29.ram'
    if captura.is_file():
        ram = captura.read_bytes()
        p = unpack('I', ram, 0x127eac + 4*banco)[0] & 0x1fffff
        assert ram[p:p+32] == sl[h:h+32]
        assert ram[p+0x820:p+0xc20] == sl[h+0x820:h+0xc20]
    tom = h + 0x820 + 512*programa
    assert [i for i in range(16) if sl[tom+32*i+7] == nota] == [7]
    v = sl[tom+32*7:tom+32*8]
    vag, = unpack('H', v, 22)
    assert (vag, v[4], v[5], v[6]) == (22, 103, 0, nota)
    passo = unpack('H', exe, 0x128864 - 0x90000)[0] >> ((v[4]-nota)//12)
    assert passo == 512 and (v[4]-nota)%12 == 0
    # Tamanhos VAG em unidades de 8 bytes, entrada 0 reservada.
    tabela = unpack('256H', sl, dados-512)
    inicio = dados + 8 * sum(tabela[1:vag])
    tamanho = 8 * tabela[vag]
    assert (inicio, tamanho) == (0x9afc, 4128)
    volume, pan = sl[h+33+16*programa], sl[h+36+16*programa]
    assert (volume, pan, v[2], v[3]) == (127, 64, 80, 64)
    return sl[inicio:inicio+tamanho], volume*v[2]/127**2


def gerar():
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        raw, ganho = selecionar(d['SLUS_010.32'], d['CHDAT/MMD5/EBAK.MMD'],
                                d['SOUND/VHB/SL.VHB'])
    amostra = runpy.run_path(str(RAIZ / 'pc/exportar-som.py'))['amostra']
    pcm, loop = amostra(raw)
    assert loop is None and len(pcm)-1 == 257*28
    # Passo Q12 de 512. A interpolação gaussiana da SPU usa apenas oito
    # fases (0, 32, ..., 224). Pesos Q15 na ordem das quatro amostras.
    pesos = np.array([
        [4807, 22963, 4871, -1], [3032, 22435, 7170, 3],
        [1756, 20944, 9901, 39], [914, 18665, 12905, 156],
        [412, 15855, 15948, 424], [150, 12809, 18746, 935],
        [37, 9811, 21004, 1789], [3, 7091, 22467, 3079],
    ], dtype=np.int64)
    sinal = np.pad((pcm[:-1]*32768).astype(np.int64), (3, 0))
    i = np.arange((len(pcm)-1)*8)
    voz = sum((sinal[i//8+j]*pesos[i%8, j]) >> 15 for j in range(4))
    # Voz seca e central, com ganho do programa e do tom. O mixer do PC
    # controla o volume geral. O arquivo não inclui música ou reverberação.
    mono = np.rint(resample_poly(voz.astype(float)*ganho, 320, 441))
    pico = np.max(np.abs(mono))
    rms = np.sqrt(np.mean(mono**2))
    assert 0 < rms < pico < 32768
    print(f'EBAK 29/15 e 13/18, SL.VHB VAG 22, {len(mono)} quadros, '
          f'{len(mono)/32000:.4f} s, pico {pico/32768:.4f}, RMS {rms/32768:.4f}')
    return struct.pack('<4sII', b'PCM1', 32000, 0) + mono.astype('<i2').repeat(2).tobytes()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verificar', action='store_true')
    args = parser.parse_args()
    dados = gerar()
    if args.verificar:
        if DESTINO.read_bytes() != dados:
            raise SystemExit('O PCM diverge do efeito 279 do disco.')
    else:
        DESTINO.write_bytes(dados)
    print('OK', DESTINO, len(dados), 'bytes')
