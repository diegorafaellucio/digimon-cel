"""python -B local/pc/efeito-patamon.py [--verificar]

Dois efeitos PCM1 de EPAT, 32 kHz estéreo, sem loop. Quando instalado
em pc/, escreve patamon-258.pcm e patamon-267.pcm em recursos/som/.
Marcas para o renderer com quadro a partir de zero:
  canal 4, ciclo de 14 ticks: 267 ao cruzar q=12 em cada ciclo
  canal 28: 258 em q=9 e 267 em q=14,18,22,26,30,34,38,42,46,50
  canal 0: nenhum som.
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
DESTINO = AQUI / 'recursos/som' if INSTALADO else AQUI
sys.path.insert(0, str(RAIZ / 'src/maps'))
from referencias import Disc, DISC, unpack


def obter():
    with DISC.open('rb') as f:
        d = Disc(f)
        exe = d['SLUS_010.32']
        epat = d['CHDAT/MMD5/EPAT.MMD']
        sl = d['SOUND/VHB/SL.VHB']
    assert exe[0xa3b44+151*8:0xa3b44+152*8].rstrip(b'\0') == b'EPAT'
    ossos, = unpack('I', exe, 0x9ceb4+52*151+20)
    efeitos = runpy.run_path(str(RAIZ / 'pc/efeito-bakemon.py'))['efeitos']
    eventos = {c: efeitos(epat, ossos, c) for c in (4, 28, 0)}
    assert eventos == {4: [(13,267)], 28: [(10,258)] + [(i,267) for i in range(15,52,4)], 0: []}
    # SLUS 800C1ECC, 800C6374 e 800C61D4. Verificar a seleção do banco,
    # divisão em programa e nota, base da tabela de tons e comparação.
    for endereco, instrucao in (
        (0xc1f20, 0x0c0318dd), (0xc1f24, 0x30a500ff),
        (0xc63a0, 0x0005c903), (0xc63b8, 0x30a2000f),
        (0xc63c8, 0x2042003c), (0xc63d8, 0x0c031875),
        (0xc6224, 0x24570820), (0xc6228, 0x00051240),
        (0xc6250, 0x90420007), (0xc62a0, 0x0c033a81),
    ):
        assert unpack('I', exe, endereco - 0x90000)[0] == instrucao
    h, dados, fim = unpack('3I', sl)
    assert sl[h:h+4] == b'pBAV' and fim == len(sl)
    # Como em EBAK, a captura de referência confirma que o banco 1 foi
    # carregado de SL.VHB. Só é usada na validação local, quando presente.
    captura = RAIZ / 'local/pc/referencia-luta/29.ram'
    if captura.is_file():
        ram = captura.read_bytes()
        p = unpack('I', ram, 0x127eac + 4)[0] & 0x1fffff
        assert ram[p:p+32] == sl[h:h+32]
        assert ram[p+0x820:p+0xc20] == sl[h+0x820:h+0xc20]
    amostra = runpy.run_path(str(RAIZ / 'pc/exportar-som.py'))['amostra']
    tabela = unpack('256H', sl, dados-512)
    for efeito in sorted({e for lista in eventos.values() for _, e in lista}):
        banco, indice = divmod(efeito, 256)
        programa, resto = divmod(indice, 16)
        nota = 60 + resto
        assert (banco, programa) == (1, 0)
        tom = h + 0x820 + 512*programa
        assert [i for i in range(16) if sl[tom+32*i+7] == nota] == [resto]
        v = sl[tom+32*resto:tom+32*(resto+1)]
        vag, = unpack('H', v, 22)
        inicio = dados + 8*sum(tabela[1:vag])
        tamanho = 8*tabela[vag]
        assert (nota, vag, inicio, tamanho) == {
            258: (62, 3, 0x16ac, 784), 267: (71, 10, 0x49ec, 288),
        }[efeito]
        # Nos dois casos a afinação é exatamente três oitavas abaixo,
        # com programa e tom em volume integral, panorama central.
        assert (v[4]-nota, v[5], v[6]) == (36, 0, nota)
        assert unpack('H', exe, 0x128864 - 0x90000)[0] >> 3 == 512
        assert (sl[h+33], sl[h+36], v[2], v[3]) == (127, 64, 127, 64)
        pcm, loop = amostra(sl[inicio:inicio+tamanho])
        assert loop is None and len(pcm)-1 == (tamanho//16-1)*28
        yield efeito, vag, pcm[:-1]


def converter(efeito, vag, pcm):
    # Interpolação gaussiana de quatro amostras da SPU. Com passo Q12
    # 512, são oito fases, de 0 a 224. Voz seca sem a mistura geral.
    pesos = np.array([
        [4807, 22963, 4871, -1], [3032, 22435, 7170, 3],
        [1756, 20944, 9901, 39], [914, 18665, 12905, 156],
        [412, 15855, 15948, 424], [150, 12809, 18746, 935],
        [37, 9811, 21004, 1789], [3, 7091, 22467, 3079],
    ], dtype=np.int64)
    sinal = np.pad((pcm*32768).astype(np.int64), (3, 0))
    i = np.arange(len(pcm)*8)
    voz = sum((sinal[i//8+j]*pesos[i%8, j]) >> 15 for j in range(4))
    mono = np.rint(resample_poly(voz.astype(float), 320, 441))
    pico, rms = np.max(np.abs(mono)), np.sqrt(np.mean(mono**2))
    assert 0 < rms < pico < 32768
    print(f'EPAT {efeito}, SL.VHB VAG {vag}, {len(mono)} quadros, '
          f'{len(mono)/32000:.4f} s, pico {pico/32768:.4f}, RMS {rms/32768:.4f}')
    return struct.pack('<4sII', b'PCM1', 32000, 0) + mono.astype('<i2').repeat(2).tobytes()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verificar', action='store_true')
    args = parser.parse_args()
    sons = {e: converter(e, vag, pcm) for e, vag, pcm in obter()}
    for efeito, dados in sons.items():
        destino = DESTINO / f'patamon-{efeito}.pcm'
        if args.verificar:
            if destino.read_bytes() != dados:
                raise SystemExit(f'O PCM diverge do efeito {efeito} do disco.')
        else:
            destino.write_bytes(dados)
        print('OK', destino, len(dados), 'bytes')
