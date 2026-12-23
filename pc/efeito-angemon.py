"""python -B local/pc/angemon-sons/efeito-angemon.py [--verificar]

Evento 5 da seção 93 do disco americano. PCM1 estéreo a 32 kHz, sem loop.
Ao instalar o script em pc/, os arquivos saem em pc/recursos/som/.
Usa a tabela de interpolação local da SPU apenas durante a exportação.
"""
import argparse
from pathlib import Path
import re
import runpy
import struct
import sys

import numpy as np
from scipy.signal import resample_poly

AQUI = Path(__file__).resolve().parent
INSTALADO = (AQUI / 'exportar-som.py').is_file()
RAIZ = AQUI.parent if INSTALADO else AQUI.parents[2]
DESTINO = AQUI / 'recursos/som' if INSTALADO else AQUI
sys.path.insert(0, str(RAIZ / 'src/maps'))
from referencias import Disc, DISC, unpack


def gauss():
    tabela = (RAIZ / 'local/engine/crates/dwrc-psx/src/spu_gauss.rs').read_text(encoding='utf-8')
    trecho = tabela.split('pub const GAUSS:', 1)[1].split('= [', 1)[1].split('];', 1)[0]
    g = np.array([int(x, 16) for x in re.findall(r'-?0x[0-9a-fA-F]+', trecho)], dtype=np.int64)
    assert len(g) == 512 and list(g[[255,511,256,0]]) == [4807,22963,4871,-1]
    return g


def converter(g, pcm, passo, ganho):
    # Passo Q12 real, inclusive a afinação de 272 (-40 semitons).
    fase = np.arange(0, len(pcm) * 4096, passo, dtype=np.int64)
    i, j = fase >> 12, (fase >> 4) & 255
    sinal = np.pad((pcm*32768).astype(np.int64), (3, 0))
    voz = sum((sinal[i+k]*g[t]) >> 15 for k,t in enumerate((255-j,511-j,256+j,j)))
    mono = np.rint(resample_poly(voz.astype(float)*ganho, 320, 441))
    pico, rms = np.max(np.abs(mono)), np.sqrt(np.mean(mono**2))
    assert 0 < rms < pico < 32768
    print(f'passo {passo}, {len(mono)} quadros, {len(mono)/32000:.4f} s, '
          f'pico {pico/32768:.4f}, RMS {rms/32768:.4f}')
    return struct.pack('<4sII',b'PCM1',32000,0) + mono.astype('<i2').repeat(2).tobytes()


def verificar_fontes(exe, mmd, scn):
    assert exe[0xa3b44+142*8:0xa3b44+143*8].rstrip(b'\0') == b'EANG'
    ossos, = unpack('I', exe, 0x9ceb4+52*142+20)
    efeitos = runpy.run_path(str(RAIZ / 'pc/efeito-bakemon.py'))['efeitos']
    assert efeitos(mmd, ossos, 28) == [(9,271),(25,271),(43,271),(56,272)]
    assert efeitos(mmd, ossos, 4) == [(4,272),(12,272)]
    assert efeitos(mmd, ossos, 0) == []
    assert unpack('11H', scn, 268890) == (36422,36423,0,90,0x0a08,86,0x1c05,103,60,86,5)
    assert unpack('5H', scn, 269866) == (1352,30,101,90,0x0b08)
    # MMD e comando 90 usam playSound. Índice / 16 e nota 60 + resto.
    # O mapa escolhe o banco 8 de ambiente no lugar do banco de combate.
    for endereco, palavra in (
        (0xc1f20, 0x0c0318dd), (0x103db8, 0x0c0318dd),
        (0xc6390, 0x24010008), (0xc63a0, 0x0005c903), (0xc63b8, 0x30a2000f),
        (0xc63c8, 0x2042003c), (0xc63d8, 0x0c031875),
        (0xc6224, 0x24570820), (0xc6228, 0x00051240), (0xc6250, 0x90420007),
        (0xd5da8, 0x0c0358bb), (0xd5db0, 0x0c03198b), (0xd62f4, 0x244292e0),
        (0xd6304, 0x3042001f), (0xc6650, 0x24427ff4), (0xc669c, 0x24040008),
        (0xc66a8, 0x0c03171b), (0xd0c40, 0x94638864), (0xd0c70, 0x00431807),
    ):
        assert unpack('I', exe, endereco-0x90000)[0] == palavra
    entrada = 0x992d4 + 16*97
    assert exe[entrada:entrada+6] == b'ICSA01'
    ambiente = exe[entrada+12] & 31
    pos, n = unpack('2H', exe, 0x127ff4-0x90000+4*ambiente)
    assert (ambiente, pos, n) == (11,1828,248)
    return pos*1024, n*1024


def obter():
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        exe = d['SLUS_010.32']
        pos, n = verificar_fontes(exe, d['CHDAT/MMD4/EANG.MMD'], d['SCN/DG.SCN'])
        bancos = {1:d['SOUND/VHB/SL.VHB'], 8:d['SOUND/VHB/ESALL.VHB'][pos:pos+n]}
    # Captura auxiliar de campo, apenas para confirmar os cabeçalhos dos bancos.
    captura = RAIZ / 'local/pc/referencia-luta/g.ram'
    ram = captura.read_bytes() if captura.is_file() else None
    decodificar = runpy.run_path(str(RAIZ / 'pc/exportar-som.py'))['amostra']
    g = gauss()
    # Programa, nota, VAG, posição no VHB original, tamanho, ganho e passo.
    esperados = {
        (1,15): (0,75,14,0x61ec,1424,127,512),
        (1,16): (1,60,15,0x677c,704,127,406),
        (8,10): (0,70,11,0x1f630c,32416,127,1024),
        (8,11): (0,71,12,0x1fe1ac,21296,110,1024),
    }
    for (banco, indice), esperado in esperados.items():
        b = bancos[banco]
        h, dados, fim = unpack('3I', b)
        assert b[h:h+4] == b'pBAV' and fim <= len(b)
        if ram is not None:
            p = unpack('I', ram, 0x127eac+4*banco)[0] & 0x1fffff
            # Os oito bytes reservados no fim de cada programa recebem
            # posições e índices da SPU na carga. Conferir o restante.
            assert ram[p:p+32] == b[h:h+32]
            for j in range(32,0x820,16):
                assert ram[p+j:p+j+8] == b[h+j:h+j+8]
            assert ram[p+0x820:p+dados-h] == b[h+0x820:dados]
        programa, resto = divmod(indice, 16)
        nota = 60 + resto
        base = h + 0x820 + 512*programa
        # Em ESALL os dois canais da nota 69 ocupam dois tons. Sempre
        # buscar pela nota, pois índice do som e índice do tom divergem.
        tom, = [i for i in range(16) if b[base+32*i+7] == nota]
        v = b[base+32*tom:base+32*(tom+1)]
        vag, = unpack('H', v, 22)
        tabela = unpack('256H', b, dados-512)
        inicio = dados + 8*sum(tabela[1:vag])
        tamanho = 8*tabela[vag]
        assert (b[h+33+16*programa],b[h+36+16*programa],v[3],v[5],v[6]) == (127,64,64,0,nota)
        oitava, semitom = divmod(nota-v[4], 12)
        passo = unpack('H', exe, 0x128864-0x90000+32*semitom)[0] >> -oitava
        endereco = inicio + (pos if banco == 8 else 0)
        assert (programa,nota,vag,endereco,tamanho,v[2],passo) == esperado
        pcm, loop = decodificar(b[inicio:inicio+tamanho])
        assert loop is None and len(pcm)-1 == (tamanho//16-1)*28
        nome = str(256+indice) if banco == 1 else f'8-{indice}'
        print(f'Angemon {nome}, VAG {vag}, ',end='')
        yield nome, converter(g,pcm[:-1],passo,v[2]/127)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verificar', action='store_true')
    args = parser.parse_args()
    arquivos = dict(obter())
    for nome, dados in arquivos.items():
        destino = DESTINO / f'angemon-{nome}.pcm'
        if args.verificar:
            if destino.read_bytes() != dados:
                raise SystemExit(f'O PCM de {nome} diverge da extração.')
        else:
            destino.write_bytes(dados)
        print('OK', destino, len(dados), 'bytes')
