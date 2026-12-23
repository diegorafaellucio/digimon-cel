"""python -B local/pc/greymon-sons/efeito-greymon.py [--verificar]

Desafio de Greymon na seção 162, evento 57 do disco americano. PCM1 estéreo a 32 kHz, sem loop.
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
    # Passo Q12 real, com a afinação do disco.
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


def verificar_fontes(exe, mmd, boys, scn):
    assert exe[0xa3b44+129*8:0xa3b44+130*8].rstrip(b'\0') == b'EGRE'
    assert exe[0xa3b44:0xa3b44+8].rstrip(b'\0') == b'BOYS'
    ossos, = unpack('I', exe, 0x9ceb4+52*129+20)
    humano, = unpack('I', exe, 0x9ceb4+20)
    efeitos = runpy.run_path(str(RAIZ / 'pc/efeito-bakemon.py'))['efeitos']
    assert efeitos(mmd, ossos, 0) == []
    assert efeitos(mmd, ossos, 2) == [(2,269),(12,269)]
    assert efeitos(mmd, ossos, 4) == [(3,269),(12,269)]
    assert efeitos(boys, humano, 1) == []
    assert efeitos(boys, humano, 15) == [(10,283),(15,283),(20,283)]
    assert efeitos(boys, humano, 16) == [(33,283),(41,283)]
    assert unpack('4H',scn,478078) == (86,0x0ffd,103,5)
    assert unpack('4H',scn,478538) == (86,0x10fd,103,30)
    assert unpack('6H',scn,479048) == (0x094a,0x0948,30,101,90,0x0c08)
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
    for area in range(168,180):
        entrada = 0x992d4 + 16*area
        assert exe[entrada:entrada+6] == f'TWNA{area-166:02d}'.encode()
        ambiente = exe[entrada+12] & 31
        assert ambiente == 12
    pos, n = unpack('2H', exe, 0x127ff4-0x90000+4*ambiente)
    assert (pos, n) == (2076,238)
    return pos*1024, n*1024


def obter():
    with DISC.open('rb') as arquivo:
        d = Disc(arquivo)
        exe = d['SLUS_010.32']
        pos, n = verificar_fontes(exe, d['CHDAT/MMD4/EGRE.MMD'], d['CHDAT/MMD0/BOYS.MMD'], d['SCN/DG.SCN'])
        bancos = {1:d['SOUND/VHB/SL.VHB'], 8:d['SOUND/VHB/ESALL.VHB'][pos:pos+n]}
    decodificar = runpy.run_path(str(RAIZ / 'pc/exportar-som.py'))['amostra']
    g = gauss()
    # Programa, nota, VAG, posição no VHB original, tamanho, ganho e passo.
    esperados = {
        (1,13): (0,73,12,0x4cfc,2176,127,512),
        (1,27): (1,71,11,0x4b0c,496,110,1290),
        (8,12): (0,72,13,0x239ffc,21296,110,1024),
    }
    for (banco, indice), esperado in esperados.items():
        b = bancos[banco]
        h, dados, fim = unpack('3I', b)
        assert b[h:h+4] == b'pBAV' and fim <= len(b)
        programa, resto = divmod(indice, 16)
        nota = 60 + resto
        base = h + 0x820 + 512*programa
        # Buscar pela nota, sem assumir um tom por índice em ESALL.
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
        print(f'Greymon {nome}, VAG {vag}, ',end='')
        yield nome, converter(g,pcm[:-1],passo,v[2]/127)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--verificar', action='store_true')
    args = parser.parse_args()
    arquivos = dict(obter())
    for nome, dados in arquivos.items():
        reaproveitado = {'269': 'drimogemon-269', '8-12': 'angemon-8-11'}.get(nome)
        if reaproveitado:
            original = RAIZ / 'pc/recursos/som' / (reaproveitado + '.pcm')
            if dados != original.read_bytes():
                raise SystemExit(f'O som {nome} diverge de {original}.')
            print('OK', nome, 'idêntico a', original.name)
            continue
        destino = DESTINO / f'greymon-{nome}.pcm'
        if args.verificar:
            if destino.read_bytes() != dados:
                raise SystemExit(f'O PCM de {nome} diverge da extração.')
        else:
            destino.write_bytes(dados)
        print('OK', destino, len(dados), 'bytes')
